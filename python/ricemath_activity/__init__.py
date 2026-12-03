# Copyright (c) 2026 Kevin J. Rice
"""Activity models backed by the repository C library (Python 3.10+)."""

from . import _errors, _functions, _native
from ._functions import Groups as Groups
from ._functions import Interaction as Interaction
from ._native import LibraryNotFoundError as LibraryNotFoundError

__version__ = _native.LIB.rm_activity_version().decode()
for _module, _exports in (
    (_errors, ["ActivityError", "ErrorKind", *[kind.__name__ for kind in _errors.ERRORS[1:]]]),
    (
        _functions,
        [name + suffix for name, _ in _functions.ALL_FUNCTIONS for suffix in ("", "_f32")],
    ),
):
    for _name in _exports:
        globals()[_name] = getattr(_module, _name)
globals().update(
    __all__=[name for name in globals() if not name.startswith("_") or name == "__version__"],
)
