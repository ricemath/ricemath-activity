# Copyright (c) 2026 Kevin J. Rice
"""Named functions share one marshaling factory and retain Rust argument order."""

import ast
import ctypes as c
from collections.abc import Callable, Sequence
from dataclasses import field, make_dataclass
from inspect import Parameter, Signature
from pathlib import Path

from ._errors import check
from ._native import LIB, PARAMETERS, STRUCTS, TYPES, Detail

Interaction = make_dataclass(
    "Interaction",
    [
        ("n", int),
        *((p, Sequence[float], field(default=())) for p in ("a", "b", "e", "f")),
    ],
    frozen=True,
)

Groups = make_dataclass(
    "Groups", [("n", int), ("m", int), ("r", Sequence[float]), ("q", Sequence[float]),
               ("main", Sequence[int]), ("nu", Sequence[float])], frozen=True,
)

# The shipped signatures are the single table of public names and Rust parameter order.
ALL_FUNCTIONS = [
    (node.name, " ".join(arg.arg for arg in node.args.args))
    for node in ast.parse(Path(__file__).with_name("__init__.pyi").read_text()).body
    if isinstance(node, ast.FunctionDef) and not node.name.endswith("_f32")
]

# Keep the original model family table available to its reference replay.
FUNCTIONS = [(n, p) for n, p in ALL_FUNCTIONS if n.startswith(("margules", "van_laar", "nrtl", "regular"))]


def factory(name: str, parameters: str, suffix: str) -> Callable:
    """Build one signature-checked function with per-call native storage."""
    params = parameters.split()
    signature = Signature([Parameter(p, Parameter.POSITIONAL_OR_KEYWORD) for p in params])
    scalar = c.c_float if suffix else c.c_double

    def invoke(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs).arguments
        detail = Detail()
        pressure = name.endswith("pressure")
        arrays = {
            p: ((c.c_double if p == "work" and not pressure else scalar) * len(v))(*v)
            for p, v in bound.items() if isinstance(v, Sequence)
        }
        out = arrays.get("out", (c.c_size_t if name == "unifac_work_len" else scalar)
                         * (2 if "ln_gamma" in name else 1))
        if isinstance(out, type):
            out = out()
        values = bound | arrays | {"out": out, "detail": c.byref(detail)}
        storage = []

        def interaction(model: Interaction) -> c.Structure:
            coefficients = [(scalar * len(v))(*v) for v in (model.a, model.b, model.e, model.f)]
            storage.extend(coefficients)
            return STRUCTS["interaction" + suffix](
                model.n, *[item for v in coefficients for item in (v, len(v))],
            )

        if "lambda_" in bound:
            model = interaction(bound["lambda_"])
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
                STRUCTS["groups" + suffix](groups.n, groups.m, *fields), interaction(bound["psi"]),
            )
            values["model"] = c.byref(model)
        elif "tau" in bound:
            fields = [interaction(bound["tau"])]
            for p in (("r", "q") if name.startswith("uniquac") else ("alpha",)):
                fields.extend((arrays[p], len(arrays[p])))
            model = STRUCTS[("uniquac" if name.startswith("uniquac") else "nrtl") + suffix](*fields)
            values["model"] = c.byref(model)
        elif "v" in bound:
            model = STRUCTS["regular" + suffix](
                arrays["v"], len(arrays["v"]), arrays["delta"], len(arrays["delta"]),
            )
            values["model"] = c.byref(model)
        failures = []
        if pressure:
            def callback(x: object, n: int, target: object) -> float:
                try:
                    result = [target[i] for i in range(n)]
                    bound["ln_gamma"]([x[i] for i in range(n)], result)
                    if len(result) != n:
                        message = "activity callback changed output length"
                        raise ValueError(message)
                    for i, value in enumerate(result):
                        target[i] = value
                except BaseException as error:
                    failures.append(error)
                    return float("nan")
                return 0.0
            values["ln_gamma"] = TYPES["rm_activity_callback" + suffix](callback)
        export = "rm_activity_" + name + (suffix if name != "unifac_work_len" else "")
        arguments = [
            len(values[p.removesuffix("_len")]) if p.endswith("_len") else values[p]
            for p in PARAMETERS[export]
        ]
        status = getattr(LIB, export)(*arguments)
        if failures:
            raise failures[0]
        check(status, detail)
        for p in (("y", "x", "work") if pressure else ("out", "work")):
            if p in arrays and (p == "work" or p == ("x" if name == "dew_pressure" else "y") or not pressure):
                bound[p][:] = arrays[p]
        return tuple(out) if "ln_gamma" in name else out[0]

    invoke.__dict__.update(__signature__=signature)
    invoke.__name__, invoke.__doc__ = name + suffix, f"Compute {name}; errors raise ActivityError."
    return invoke


for _name, _parameters in ALL_FUNCTIONS:
    for _suffix in ("", "_f32"):
        globals()[_name + _suffix] = factory(_name, _parameters, _suffix)
