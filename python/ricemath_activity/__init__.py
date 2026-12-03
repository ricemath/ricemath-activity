"""Activity models backed by the repository C library (Python 3.10+)."""

from ._errors import ActivityError as ActivityError
from ._errors import ErrorKind as ErrorKind
from ._errors import InvalidInputError as InvalidInputError
from ._errors import NotConvergedError as NotConvergedError
from ._errors import NoValueError as NoValueError
from ._errors import NullPointerError as NullPointerError
from ._errors import PanicError as PanicError
from ._errors import UnknownError as UnknownError
from ._functions import Interaction as Interaction
from ._functions import margules_gibbs_excess as margules_gibbs_excess
from ._functions import margules_gibbs_excess_f32 as margules_gibbs_excess_f32
from ._functions import margules_ln_gamma as margules_ln_gamma
from ._functions import margules_ln_gamma_dx as margules_ln_gamma_dx
from ._functions import margules_ln_gamma_dx_f32 as margules_ln_gamma_dx_f32
from ._functions import margules_ln_gamma_f32 as margules_ln_gamma_f32
from ._functions import margules_stability as margules_stability
from ._functions import margules_stability_f32 as margules_stability_f32
from ._functions import nrtl_gibbs_excess as nrtl_gibbs_excess
from ._functions import nrtl_gibbs_excess_f32 as nrtl_gibbs_excess_f32
from ._functions import nrtl_ln_gamma as nrtl_ln_gamma
from ._functions import nrtl_ln_gamma_dn as nrtl_ln_gamma_dn
from ._functions import nrtl_ln_gamma_dn_f32 as nrtl_ln_gamma_dn_f32
from ._functions import nrtl_ln_gamma_f32 as nrtl_ln_gamma_f32
from ._functions import regular_flory_huggins_gibbs_excess as regular_flory_huggins_gibbs_excess
from ._functions import (
    regular_flory_huggins_gibbs_excess_f32 as regular_flory_huggins_gibbs_excess_f32,
)
from ._functions import regular_flory_huggins_ln_gamma as regular_flory_huggins_ln_gamma
from ._functions import regular_flory_huggins_ln_gamma_dn as regular_flory_huggins_ln_gamma_dn
from ._functions import (
    regular_flory_huggins_ln_gamma_dn_f32 as regular_flory_huggins_ln_gamma_dn_f32,
)
from ._functions import regular_flory_huggins_ln_gamma_f32 as regular_flory_huggins_ln_gamma_f32
from ._functions import regular_gibbs_excess as regular_gibbs_excess
from ._functions import regular_gibbs_excess_f32 as regular_gibbs_excess_f32
from ._functions import regular_ln_gamma as regular_ln_gamma
from ._functions import regular_ln_gamma_dn as regular_ln_gamma_dn
from ._functions import regular_ln_gamma_dn_f32 as regular_ln_gamma_dn_f32
from ._functions import regular_ln_gamma_f32 as regular_ln_gamma_f32
from ._functions import van_laar_gibbs_excess as van_laar_gibbs_excess
from ._functions import van_laar_gibbs_excess_f32 as van_laar_gibbs_excess_f32
from ._functions import van_laar_ln_gamma as van_laar_ln_gamma
from ._functions import van_laar_ln_gamma_dx as van_laar_ln_gamma_dx
from ._functions import van_laar_ln_gamma_dx_f32 as van_laar_ln_gamma_dx_f32
from ._functions import van_laar_ln_gamma_f32 as van_laar_ln_gamma_f32
from ._functions import van_laar_stability as van_laar_stability
from ._functions import van_laar_stability_f32 as van_laar_stability_f32
from ._native import LIB
from ._native import LibraryNotFoundError as LibraryNotFoundError

__version__ = LIB.rm_activity_version().decode()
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
