# Copyright (c) 2026 Kevin J. Rice
"""Exceptions retain the complete details of their own native call."""

from enum import IntEnum

from ._native import LIB, Detail

ErrorKind = IntEnum(
    "ErrorKind",
    dict(
        zip(
            ["OK", "INVALID_INPUT", "NO_VALUE", "NOT_CONVERGED", "NULL_POINTER", "PANIC", "UNKNOWN_ERROR"],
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


InvalidInputError = type("InvalidInputError", (ActivityError, ValueError), {})
NoValueError = type("NoValueError", (ActivityError, ArithmeticError), {})
NotConvergedError = type("NotConvergedError", (ActivityError, ArithmeticError), {})
NullPointerError = type("NullPointerError", (ActivityError, ValueError), {})
PanicError = type("PanicError", (ActivityError,), {})
UnknownError = type("UnknownError", (ActivityError,), {})
ERRORS = (
    ActivityError,
    InvalidInputError,
    NoValueError,
    NotConvergedError,
    NullPointerError,
    PanicError,
    UnknownError,
)


def check(code: int, detail: Detail) -> None:
    """Raise the native kind's exception, leaving success untouched.

    Raises:
        ActivityError: The C call returned a nonzero status.

    """
    if code:
        raise ERRORS[code & 255](code, detail)
