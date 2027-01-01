# Copyright (c) 2026 Kevin J. Rice
"""Activity models backed by the pyo3 module when present, else the C library (Python 3.10+)."""

import importlib as _importlib
from types import ModuleType as _ModuleType

from . import _errors, _functions, _native, _numbers, _uncertain
from ._functions import Groups as Groups
from ._functions import Interaction as Interaction
from ._native import LibraryNotFoundError as LibraryNotFoundError
from ._uncertain import NearLimitWarning as NearLimitWarning
from ._uncertain import UncertainResult as UncertainResult

__version__ = _native.LIB.rm_activity_version().decode()
_SCOPE = ("margules_", "van_laar_", "dhll_", "edh_", "davies_", "pitzer_")
for _name in ("ActivityError", "ErrorKind", *[kind.__name__ for kind in _errors.ERRORS[1:]]):
    globals()[_name] = getattr(_errors, _name)
_FUNCTION_NAMES = [name + suffix for name, _ in _functions.ALL_FUNCTIONS for suffix in ("", "_f32")]


def _select() -> _ModuleType | None:
    """Bind each public function to the pyo3 module when it has it, else to the ctypes layer."""
    try:
        pyo3: _ModuleType | None = _importlib.import_module(__name__ + "._native_pyo3")
    except ImportError:
        pyo3 = None
    for name in _FUNCTION_NAMES:
        globals()[name] = getattr(pyo3, name, None) or getattr(_functions, name)
    for name, parameters in _functions.ALL_FUNCTIONS:
        if name.startswith(_SCOPE):
            for suffix in ("", "_f32"):
                globals()[name + suffix] = _uncertain.wrap(
                    name + suffix,
                    globals()[name + suffix],
                    parameters,
                    suffix,
                )
    for name, parameters in _functions.ALL_FUNCTIONS:
        single = globals()[name + "_f32"]
        for suffix in ("", "_f32"):
            globals()[name + suffix] = _numbers.wrap(
                name,
                globals()[name + suffix],
                single,
                parameters,
                suffix,
            )
    return pyo3


_select()
globals().update(
    __all__=[name for name in globals() if not name.startswith("_") or name == "__version__"],
)
