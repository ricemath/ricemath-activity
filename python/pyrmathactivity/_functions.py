# Copyright (c) 2026 Kevin J. Rice
"""Named functions share one marshaling factory and retain Rust argument order."""

import ast
import ctypes as c
import logging
from collections.abc import Callable, MutableSequence, Sequence
from dataclasses import dataclass
from inspect import Parameter, Signature
from pathlib import Path
from typing import Any

from ._errors import check
from ._native import LIB, PARAMETERS, STRUCTS, TYPES, Detail


@dataclass(frozen=True)
class Interaction:
    """Interaction parameters: count n and four coefficient sequences."""

    n: int
    a: Sequence[float] = ()
    b: Sequence[float] = ()
    e: Sequence[float] = ()
    f: Sequence[float] = ()


@dataclass(frozen=True)
class Groups:
    """Caller-owned UNIFAC subgroup definitions and counts."""

    n: int
    m: int
    r: Sequence[float]
    q: Sequence[float]
    main: Sequence[int]
    nu: Sequence[float]


# The shipped signatures are the single table of public names and Rust parameter order.
ALL_FUNCTIONS = list(
    {
        node.name: (node.name, " ".join(arg.arg for arg in node.args.args))
        for node in ast.parse(Path(__file__).with_name("__init__.pyi").read_text()).body
        if isinstance(node, ast.FunctionDef) and not node.name.endswith("_f32")
    }.values(),
)

__all__ = ["FUNCTIONS", "Groups", "Interaction"]

# Keep the original model family table available to its reference replay.
FUNCTIONS = [
    (n, p)
    for n, p in ALL_FUNCTIONS
    if n.startswith(("margules", "van_laar", "nrtl", "regular"))
    and not n.endswith(("_dt", "excess_enthalpy"))
]


def marshal_model(name: str, suffix: str, bound: dict, arrays: dict, values: dict) -> list:
    """Retain native model structs and coefficient buffers for one call."""
    scalar = c.c_float if suffix else c.c_double
    storage, model = [], None
    table: Any = None

    interaction = next((bound[p] for p in ("lambda_", "psi", "tau") if p in bound), None)
    if interaction is not None:
        coefficients = [
            (scalar * len(v))(*v)
            for v in (interaction.a, interaction.b, interaction.e, interaction.f)
        ]
        storage.extend(coefficients)
        table = STRUCTS["interaction" + suffix](
            interaction.n,
            *[item for v in coefficients for item in (v, len(v))],
        )

    if "lambda_" in bound:
        model = table
        values["lambda"] = c.byref(model)
    elif "groups" in bound:
        groups = bound["groups"]
        fields = []
        for p in ("r", "q", "main", "nu"):
            v = getattr(groups, p)
            array = ((c.c_size_t if p == "main" else scalar) * len(v))(*v)
            storage.append(array)
            fields.extend((array, len(v)))
        model = STRUCTS["unifac" + suffix](
            STRUCTS["groups" + suffix](groups.n, groups.m, *fields),
            table,
        )
        values["model"] = c.byref(model)
    elif "tau" in bound:
        fields: list = [table]
        for p in ("r", "q") if name.startswith("uniquac") else ("alpha",):
            fields.extend((arrays[p], len(arrays[p])))
        model = STRUCTS[("uniquac" if name.startswith("uniquac") else "nrtl") + suffix](*fields)
        values["model"] = c.byref(model)
    elif "v" in bound:
        model = STRUCTS["regular" + suffix](
            *[item for p in ("v", "delta") for item in (arrays[p], len(arrays[p]))],
        )
        values["model"] = c.byref(model)
    return [*storage, model]


def factory(name: str, parameters: str, suffix: str) -> Callable:
    """Build one signature-checked function with per-call native storage."""
    params = parameters.split()
    signature = Signature([Parameter(p, Parameter.POSITIONAL_OR_KEYWORD) for p in params])
    scalar = c.c_float if suffix else c.c_double
    vector = "ln_gamma" in name and not name.startswith(("dhll", "edh", "davies", "pitzer"))

    def invoke(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs).arguments
        detail = Detail()
        pressure = name.endswith("pressure")
        arrays = {
            p: ((c.c_double if p == "work" and not pressure else scalar) * len(v))(*v)
            for p, v in bound.items()
            if isinstance(v, Sequence)
        }
        output_type = c.c_size_t if name.endswith("work_len") else scalar
        out = arrays.get("out", (output_type * (2 if vector else 1))())
        values = bound | arrays | {"out": out, "detail": c.byref(detail)}
        storage = marshal_model(name, suffix, bound, arrays, values)
        failures = []
        if pressure:

            def callback(x: Sequence[float], n: int, target: MutableSequence[float]) -> float:
                try:
                    result = [target[i] for i in range(n)]
                    bound["ln_gamma"]([x[i] for i in range(n)], result)
                    for i in range(n):
                        target[i] = result[i]
                except BaseException as error:
                    failures.append(error)
                    logging.getLogger(__name__).debug("Activity callback failed", exc_info=True)
                    return float("nan")
                return 0.0

            storage.append(TYPES["rm_activity_callback" + suffix](callback))
            values["ln_gamma"] = storage[-1]
        export = "rm_activity_" + name + (suffix if not name.endswith("work_len") else "")
        arguments = [
            len(values[p.removesuffix("_len")]) if p.endswith("_len") else values[p]
            for p in PARAMETERS[export]
        ]
        status = getattr(LIB, export)(*arguments)
        if failures:
            raise failures[0]
        check(status, detail)
        for p in ("x" if name == "dew_pressure" else "y", "work") if pressure else ("out", "work"):
            if p in arrays:
                bound[p][:] = arrays[p]
        return tuple(out) if vector else out[0]

    invoke.__dict__.update(__signature__=signature)
    invoke.__name__, invoke.__doc__ = name + suffix, f"Compute {name}; errors raise ActivityError."
    return invoke


for _name, _parameters in ALL_FUNCTIONS:
    for _suffix in ("", "_f32"):
        globals()[_name + _suffix] = factory(_name, _parameters, _suffix)
