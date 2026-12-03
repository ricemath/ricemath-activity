# Copyright (c) 2026 Kevin J. Rice
"""Named functions share one marshaling factory and retain Rust argument order."""

import ctypes as c
from collections.abc import Callable, Sequence
from dataclasses import dataclass
from inspect import Parameter, Signature

from ._errors import check
from ._native import LIB, STRUCTS, Detail


@dataclass(frozen=True)
class Interaction:
    """Caller-provided row-major coefficients; omitted arrays are empty."""

    n: int
    a: Sequence[float] = ()
    b: Sequence[float] = ()
    e: Sequence[float] = ()
    f: Sequence[float] = ()


FUNCTIONS = []
for _prefix, _names, _params in (
    ("margules", "ln_gamma gibbs_excess ln_gamma_dx stability", "a12 a21 x1"),
    ("van_laar", "ln_gamma gibbs_excess ln_gamma_dx stability", "a12 a21 x1"),
    ("nrtl", "ln_gamma_dn ln_gamma gibbs_excess", "tau alpha t x"),
    (
        "regular",
        (
            "ln_gamma gibbs_excess flory_huggins_ln_gamma "
            "flory_huggins_gibbs_excess ln_gamma_dn flory_huggins_ln_gamma_dn"
        ),
        "v delta t x",
    ),
):
    for _method in _names.split():
        _tail = " work" if _prefix == "nrtl" and "ln_gamma" in _method else ""
        _tail += " out" if _prefix in {"nrtl", "regular"} and "ln_gamma" in _method else ""
        FUNCTIONS.append((_prefix + "_" + _method, _params + _tail))


def factory(name: str, parameters: str, suffix: str) -> Callable:
    """Build one signature-checked function with per-call native storage."""
    signature = Signature(
        [Parameter(p, Parameter.POSITIONAL_OR_KEYWORD) for p in parameters.split()],
    )
    scalar = c.c_float if suffix else c.c_double

    def invoke(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs).arguments
        detail = Detail()
        arrays = {}
        if "x1" in bound:
            out = (scalar * (2 if "ln_gamma" in name else 1))()
            arguments = [bound[p] for p in parameters.split()] + [out]
        else:
            # Keep every buffer live until C returns; never expose an undersized pointer.
            arrays = {
                p: ((c.c_double if p == "work" else scalar) * len(bound[p]))(*bound[p])
                for p in parameters.split()
                if p not in {"tau", "t"}
            }
            if "tau" in bound:
                tau = bound["tau"]
                coefficients = [
                    (scalar * len(getattr(tau, p)))(*getattr(tau, p)) for p in ("a", "b", "e", "f")
                ]
                table = STRUCTS["interaction" + suffix](
                    tau.n,
                    *[item for values in coefficients for item in (values, len(values))],
                )
                model = STRUCTS["nrtl" + suffix](table, arrays["alpha"], len(arrays["alpha"]))
            else:
                model = STRUCTS["regular" + suffix](
                    *[item for p in ("v", "delta") for item in (arrays[p], len(arrays[p]))],
                )
            arguments = [c.byref(model), bound["t"], arrays["x"], len(arrays["x"])]
            if "work" in bound:
                arguments.extend((arrays["work"], len(arrays["work"])))
            out = arrays.get("out", (scalar * 1)())
            arguments.append(out)
            if "out" in bound:
                arguments.append(len(out))
        check(getattr(LIB, "rm_activity_" + name + suffix)(*arguments, c.byref(detail)), detail)
        if "out" in bound:
            bound["out"][:] = out
        if "work" in bound:
            bound["work"][:] = arrays["work"]
        return tuple(out) if "ln_gamma" in name else out[0]

    invoke.__dict__.update(__signature__=signature)
    invoke.__name__, invoke.__doc__ = name + suffix, f"Compute {name}; errors raise ActivityError."
    return invoke


for _name, _parameters in FUNCTIONS:
    for _suffix in ("", "_f32"):
        globals()[_name + _suffix] = factory(_name, _parameters, _suffix)
