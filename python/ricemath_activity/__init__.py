# Copyright (c) 2026 Kevin J. Rice
"""Activity models backed by the repository C library (Python 3.10+)."""

from . import _errors, _functions, _native
from ._functions import Interaction as Interaction
from ._native import LibraryNotFoundError as LibraryNotFoundError

__version__ = _native.LIB.rm_activity_version().decode()
__all__ = [
    "ActivityError",
    "ErrorKind",
    "Interaction",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoValueError",
    "NotConvergedError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
    "__version__",
    "margules_gibbs_excess",
    "margules_gibbs_excess_f32",
    "margules_ln_gamma",
    "margules_ln_gamma_dx",
    "margules_ln_gamma_dx_f32",
    "margules_ln_gamma_f32",
    "margules_stability",
    "margules_stability_f32",
    "nrtl_gibbs_excess",
    "nrtl_gibbs_excess_f32",
    "nrtl_ln_gamma",
    "nrtl_ln_gamma_dn",
    "nrtl_ln_gamma_dn_f32",
    "nrtl_ln_gamma_f32",
    "regular_flory_huggins_gibbs_excess",
    "regular_flory_huggins_gibbs_excess_f32",
    "regular_flory_huggins_ln_gamma",
    "regular_flory_huggins_ln_gamma_dn",
    "regular_flory_huggins_ln_gamma_dn_f32",
    "regular_flory_huggins_ln_gamma_f32",
    "regular_gibbs_excess",
    "regular_gibbs_excess_f32",
    "regular_ln_gamma",
    "regular_ln_gamma_dn",
    "regular_ln_gamma_dn_f32",
    "regular_ln_gamma_f32",
    "van_laar_gibbs_excess",
    "van_laar_gibbs_excess_f32",
    "van_laar_ln_gamma",
    "van_laar_ln_gamma_dx",
    "van_laar_ln_gamma_dx_f32",
    "van_laar_ln_gamma_f32",
    "van_laar_stability",
    "van_laar_stability_f32",
]
for _module, _exports in (
    (_errors, ["ActivityError", "ErrorKind", *[kind.__name__ for kind in _errors.ERRORS[1:]]]),
    (_functions, [name + suffix for name, _ in _functions.FUNCTIONS for suffix in ("", "_f32")]),
):
    for _name in _exports:
        globals()[_name] = getattr(_module, _name)
