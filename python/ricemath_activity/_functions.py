# Copyright (c) 2026 Kevin J. Rice
"""Named functions share one marshaling factory and retain Rust argument order."""

import ast
import ctypes as c
from collections.abc import Callable, Sequence
from dataclasses import dataclass
from inspect import Parameter, Signature
from pathlib import Path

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


# The shipped signatures are the single table of public names and Rust parameter order.
FUNCTIONS = [
    (node.name, " ".join(arg.arg for arg in node.args.args))
    for node in ast.parse(Path(__file__).with_name("__init__.pyi").read_text()).body
    if isinstance(node, ast.FunctionDef) and not node.name.endswith("_f32")
]


def factory(name: str, parameters: str, suffix: str) -> Callable:
    """Build one signature-checked function with per-call native storage."""
    params = parameters.split()
    signature = Signature([Parameter(p, Parameter.POSITIONAL_OR_KEYWORD) for p in params])
    scalar = c.c_float if suffix else c.c_double

    def invoke(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs).arguments
        detail = Detail()
        # Every buffer and model lives until C returns, with checked lengths.
        arrays = {
            p: ((c.c_double if p == "work" else scalar) * len(v))(*v)
            for p, v in bound.items()
            if p not in {"tau", "t", "a12", "a21", "x1"}
        }
        out = arrays.get("out", (scalar * (2 if "ln_gamma" in name else 1))())
        if "x1" in bound:
            arguments = [*bound.values(), out]
        else:
            model_fields = [
                item for p in ("v", "delta") if p in arrays for item in (arrays[p], len(arrays[p]))
            ]
            if "tau" in bound:
                tau = bound["tau"]
                coefficients = [(scalar * len(v))(*v) for v in (tau.a, tau.b, tau.e, tau.f)]
                table = STRUCTS["interaction" + suffix](
                    tau.n, *[item for v in coefficients for item in (v, len(v))]
                )
                model_fields = [table, arrays["alpha"], len(arrays["alpha"])]
            model = STRUCTS[("nrtl" if "tau" in bound else "regular") + suffix](*model_fields)
            arguments = [c.byref(model), bound["t"], arrays["x"], len(arrays["x"])]
            if "work" in arrays:
                arguments.extend((arrays["work"], len(arrays["work"])))
            arguments.append(out)
            if "out" in arrays:
                arguments.append(len(out))
        check(getattr(LIB, "rm_activity_" + name + suffix)(*arguments, c.byref(detail)), detail)
        for p in ("out", "work"):
            if p in arrays:
                bound[p][:] = arrays[p]
        return tuple(out) if "ln_gamma" in name else out[0]

    invoke.__dict__.update(__signature__=signature)
    invoke.__name__, invoke.__doc__ = name + suffix, f"Compute {name}; errors raise ActivityError."
    return invoke


for _name, _parameters in FUNCTIONS:
    for _suffix in ("", "_f32"):
        globals()[_name + _suffix] = factory(_name, _parameters, _suffix)
