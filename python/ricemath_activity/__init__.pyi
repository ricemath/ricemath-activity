"""Public ctypes binding signatures."""

from collections.abc import MutableSequence, Sequence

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

__version__: str

def margules_ln_gamma(a12: float, a21: float, x1: float) -> float | tuple[float, ...]: ...
def margules_ln_gamma_f32(a12: float, a21: float, x1: float) -> float | tuple[float, ...]: ...
def margules_gibbs_excess(a12: float, a21: float, x1: float) -> float | tuple[float, ...]: ...
def margules_gibbs_excess_f32(a12: float, a21: float, x1: float) -> float | tuple[float, ...]: ...
def van_laar_ln_gamma(a12: float, a21: float, x1: float) -> float | tuple[float, ...]: ...
def van_laar_ln_gamma_f32(a12: float, a21: float, x1: float) -> float | tuple[float, ...]: ...
def van_laar_gibbs_excess(a12: float, a21: float, x1: float) -> float | tuple[float, ...]: ...
def van_laar_gibbs_excess_f32(a12: float, a21: float, x1: float) -> float | tuple[float, ...]: ...
def margules_ln_gamma_dx(a12: float, a21: float, x1: float) -> float | tuple[float, ...]: ...
def margules_ln_gamma_dx_f32(a12: float, a21: float, x1: float) -> float | tuple[float, ...]: ...
def margules_stability(a12: float, a21: float, x1: float) -> float | tuple[float, ...]: ...
def margules_stability_f32(a12: float, a21: float, x1: float) -> float | tuple[float, ...]: ...
def van_laar_ln_gamma_dx(a12: float, a21: float, x1: float) -> float | tuple[float, ...]: ...
def van_laar_ln_gamma_dx_f32(a12: float, a21: float, x1: float) -> float | tuple[float, ...]: ...
def van_laar_stability(a12: float, a21: float, x1: float) -> float | tuple[float, ...]: ...
def van_laar_stability_f32(a12: float, a21: float, x1: float) -> float | tuple[float, ...]: ...
def nrtl_ln_gamma_dn(
    tau: Interaction,
    alpha: Sequence[float],
    t: float,
    x: Sequence[float],
    work: MutableSequence[float],
    out: MutableSequence[float],
) -> float | tuple[float, ...]: ...
def nrtl_ln_gamma_dn_f32(
    tau: Interaction,
    alpha: Sequence[float],
    t: float,
    x: Sequence[float],
    work: MutableSequence[float],
    out: MutableSequence[float],
) -> float | tuple[float, ...]: ...
def nrtl_ln_gamma(
    tau: Interaction,
    alpha: Sequence[float],
    t: float,
    x: Sequence[float],
    work: MutableSequence[float],
    out: MutableSequence[float],
) -> float | tuple[float, ...]: ...
def nrtl_ln_gamma_f32(
    tau: Interaction,
    alpha: Sequence[float],
    t: float,
    x: Sequence[float],
    work: MutableSequence[float],
    out: MutableSequence[float],
) -> float | tuple[float, ...]: ...
def nrtl_gibbs_excess(
    tau: Interaction, alpha: Sequence[float], t: float, x: Sequence[float]
) -> float | tuple[float, ...]: ...
def nrtl_gibbs_excess_f32(
    tau: Interaction, alpha: Sequence[float], t: float, x: Sequence[float]
) -> float | tuple[float, ...]: ...
def regular_ln_gamma(
    v: Sequence[float],
    delta: Sequence[float],
    t: float,
    x: Sequence[float],
    out: MutableSequence[float],
) -> float | tuple[float, ...]: ...
def regular_ln_gamma_f32(
    v: Sequence[float],
    delta: Sequence[float],
    t: float,
    x: Sequence[float],
    out: MutableSequence[float],
) -> float | tuple[float, ...]: ...
def regular_gibbs_excess(
    v: Sequence[float], delta: Sequence[float], t: float, x: Sequence[float]
) -> float | tuple[float, ...]: ...
def regular_gibbs_excess_f32(
    v: Sequence[float], delta: Sequence[float], t: float, x: Sequence[float]
) -> float | tuple[float, ...]: ...
def regular_flory_huggins_ln_gamma(
    v: Sequence[float],
    delta: Sequence[float],
    t: float,
    x: Sequence[float],
    out: MutableSequence[float],
) -> float | tuple[float, ...]: ...
def regular_flory_huggins_ln_gamma_f32(
    v: Sequence[float],
    delta: Sequence[float],
    t: float,
    x: Sequence[float],
    out: MutableSequence[float],
) -> float | tuple[float, ...]: ...
def regular_flory_huggins_gibbs_excess(
    v: Sequence[float], delta: Sequence[float], t: float, x: Sequence[float]
) -> float | tuple[float, ...]: ...
def regular_flory_huggins_gibbs_excess_f32(
    v: Sequence[float], delta: Sequence[float], t: float, x: Sequence[float]
) -> float | tuple[float, ...]: ...
def regular_ln_gamma_dn(
    v: Sequence[float],
    delta: Sequence[float],
    t: float,
    x: Sequence[float],
    out: MutableSequence[float],
) -> float | tuple[float, ...]: ...
def regular_ln_gamma_dn_f32(
    v: Sequence[float],
    delta: Sequence[float],
    t: float,
    x: Sequence[float],
    out: MutableSequence[float],
) -> float | tuple[float, ...]: ...
def regular_flory_huggins_ln_gamma_dn(
    v: Sequence[float],
    delta: Sequence[float],
    t: float,
    x: Sequence[float],
    out: MutableSequence[float],
) -> float | tuple[float, ...]: ...
def regular_flory_huggins_ln_gamma_dn_f32(
    v: Sequence[float],
    delta: Sequence[float],
    t: float,
    x: Sequence[float],
    out: MutableSequence[float],
) -> float | tuple[float, ...]: ...
