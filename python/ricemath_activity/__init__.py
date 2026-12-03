# Copyright (c) 2026 Kevin J. Rice
"""Activity models backed by the repository C library (Python 3.10+)."""

from . import _errors, _functions, _native
from ._functions import Interaction as Interaction
from ._native import LibraryNotFoundError as LibraryNotFoundError

__version__ = _native.LIB.rm_activity_version().decode()
__all__ = ["Interaction", "LibraryNotFoundError", "__version__"]
for _module, _exports in (
    (_errors, ["ActivityError", "ErrorKind", *[kind.__name__ for kind in _errors.ERRORS[1:]]]),
    (_functions, [name + suffix for name, _ in _functions.FUNCTIONS for suffix in ("", "_f32")]),
):
    for _name in _exports:
        globals()[_name] = getattr(_module, _name)
    __all__ += [*_exports]
