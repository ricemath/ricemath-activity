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


FUNCTIONS = (
    [
        (name, "a12 a21 x1")
        for name in [
            "margules_ln_gamma",
            "margules_gibbs_excess",
            "van_laar_ln_gamma",
            "van_laar_gibbs_excess",
            "margules_ln_gamma_dx",
            "margules_stability",
            "van_laar_ln_gamma_dx",
            "van_laar_stability",
        ]
    ]
    + [
        ("nrtl_" + name, "tau alpha t x" + tail)
        for name, tail in (
            ("ln_gamma_dn", " work out"),
            ("ln_gamma", " work out"),
            ("gibbs_excess", ""),
        )
    ]
    + [
        ("regular_" + name, "v delta t x" + (" out" if "ln_gamma" in name else ""))
        for name in [
            "ln_gamma",
            "gibbs_excess",
            "flory_huggins_ln_gamma",
            "flory_huggins_gibbs_excess",
            "ln_gamma_dn",
            "flory_huggins_ln_gamma_dn",
        ]
    ]
)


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
                    arrays["v"],
                    len(arrays["v"]),
                    arrays["delta"],
                    len(arrays["delta"]),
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
