# Copyright (c) 2026 Kevin J. Rice
"""Exceptions retain the complete details of their own native call."""

from ctypes import Structure
from enum import IntEnum
from typing import Any

from ._native import LIB

ErrorKind: Any = IntEnum(
    "ErrorKind",
    {
        **{LIB.rm_activity_error_kind_name(code).decode().upper(): code for code in range(7)},
        "BAD_STD_DEV": 7,
        "BAD_CORRELATION": 8,
        "UNAVAILABLE": 9,
    },
)


class ActivityError(Exception):
    """Native status, kind, core name, reason, position and present numeric details."""

    status: int
    kind: IntEnum
    kind_name: str
    name: str
    reason: str
    position: int | None

    def __init__(self, status: int, detail: Structure) -> None:
        """Copy details before the caller's temporary storage is released."""
        self.status, self.kind = status, ErrorKind(status & 255)
        self.kind_name = self.kind.name.lower()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >> 8 else None
        for bit, name in enumerate(("expected", "found", "index", "expected_value", "found_value")):
            if detail.set & (1 << bit):
                setattr(self, name, getattr(detail, name))
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


ERRORS = [ActivityError]
for _kind in list(ErrorKind)[1:]:
    _base = {
        1: ValueError,
        2: ArithmeticError,
        3: ArithmeticError,
        4: ValueError,
        7: ValueError,
        8: ValueError,
        9: ArithmeticError,
    }.get(
        _kind,
        Exception,
    )
    _name = _kind.name.title().replace("_", "").removesuffix("Error") + "Error"
    ERRORS.append(type(_name, (ActivityError, _base), {}))
globals().update((kind.__name__, kind) for kind in ERRORS[1:])


def check(code: int, detail: Structure) -> None:
    """Raise ActivityError for a nonzero C status, leaving success untouched."""
    if code:
        raise ERRORS[code & 255](code, detail)
