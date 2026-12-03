# Copyright (c) 2026 Kevin J. Rice
"""Activity models backed by the repository C library (Python 3.10+)."""

from . import _functions, _native
from ._errors import ActivityError as ActivityError
from ._errors import ErrorKind as ErrorKind
from ._errors import InvalidInputError as InvalidInputError
from ._errors import NotConvergedError as NotConvergedError
from ._errors import NoValueError as NoValueError
from ._errors import NullPointerError as NullPointerError
from ._errors import PanicError as PanicError
from ._errors import UnknownError as UnknownError
from ._functions import Interaction as Interaction
from ._native import LibraryNotFoundError as LibraryNotFoundError

for _name, _parameters in _functions.FUNCTIONS:
    for _suffix in ("", "_f32"):
        globals()[_name + _suffix] = getattr(_functions, _name + _suffix)
__version__ = _native.LIB.rm_activity_version().decode()
_exports = [
    "ActivityError",
    "ErrorKind",
    "InvalidInputError",
    "NoValueError",
    "NotConvergedError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
    "LibraryNotFoundError",
    "Interaction",
    "__version__",
]
__all__ = _exports
for _name, _parameters in _functions.FUNCTIONS:
    for _suffix in ("", "_f32"):
        __all__.append(_name + _suffix)
