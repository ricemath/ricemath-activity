# Copyright (c) 2026 Kevin J. Rice
"""Exceptions retain the complete details of their own native call."""

from enum import IntEnum

from ._native import LIB, Detail

ErrorKind = IntEnum(
    "ErrorKind",
    dict(
        zip(
            [
                "OK",
                "INVALID_INPUT",
                "NO_VALUE",
                "NOT_CONVERGED",
                "NULL_POINTER",
                "PANIC",
                "UNKNOWN_ERROR",
            ],
            range(7),
            strict=True,
        )
    ),
)


class ActivityError(Exception):
    """Native status, kind, core name, reason, position and present numeric details."""

    def __init__(self, status: int, detail: Detail) -> None:
        """Copy details before the caller's temporary storage is released."""
        self.status, self.kind = status, ErrorKind(status & 255)
        self.kind_name = LIB.rm_activity_error_kind_name(self.kind).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >> 8 else None
        for bit, name in enumerate(("expected", "found", "index", "expected_value", "found_value")):
            if detail.set & (1 << bit):
                setattr(self, name, getattr(detail, name))
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


ERRORS = (ActivityError,) + tuple(
    type(name, (ActivityError, base), {})
    for name, base in zip(
        [
            "InvalidInputError",
            "NoValueError",
            "NotConvergedError",
            "NullPointerError",
            "PanicError",
            "UnknownError",
        ],
        (ValueError, ArithmeticError, ArithmeticError, ValueError, RuntimeError, RuntimeError),
        strict=True,
    )
)
globals().update((kind.__name__, kind) for kind in ERRORS[1:])


def check(code: int, detail: Detail) -> None:
    """Raise ActivityError for a nonzero C status, leaving success untouched."""
    if code:
        raise ERRORS[code & 255](code, detail)
