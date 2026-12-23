# Copyright (c) 2026 Kevin J. Rice
"""Numbers with an uncertainty for the scalar functions, through duck typing.

The plain call is tried first and is not changed. Only when an argument is not a plain number
does the wrapper look for the attributes ``nominal`` and ``std_dev``; no uncertainty package
is imported. The result is made with the operators of the caller's objects, so the
correlations of the inputs are kept.
"""

import ctypes as c
import warnings
from collections.abc import Callable, Sequence
from inspect import Parameter, Signature
from typing import Any

from ._errors import check
from ._native import LIB, Detail

LIB.rm_activity_note_text.restype = c.c_char_p
LIB.rm_activity_note_text.argtypes = [c.c_int32]
_EXACT = ("z_", "nu_")
_NEAR_LIMIT, _UNAVAILABLE = 1, 2


class NearLimitWarning(UserWarning):
    """An input is within 2 standard deviations of its limit; the result is valid."""


class UncertainResult(tuple):
    """The fields of a result with more than one field; an unavailable field is None."""

    unavailable: dict
    fields: tuple

    def __new__(
        cls, values: Sequence, fields: Sequence[str], unavailable: dict
    ) -> "UncertainResult":
        """Keep the values as a tuple and the reasons in ``unavailable``."""
        self = super().__new__(cls, values)
        self.fields, self.unavailable = tuple(fields), dict(unavailable)
        return self

    def __repr__(self) -> str:
        """Show each field and, when there is one, the reason it is unavailable."""
        parts = [f"{n}={v!r}" for n, v in zip(self.fields, self, strict=True)]
        if self.unavailable:
            parts.append(f"unavailable={self.unavailable!r}")
        return "UncertainResult(" + ", ".join(parts) + ")"


def _number(x: object) -> bool:
    return isinstance(x, int | float)


def _correlation(a: object, b: object, sa: float, sb: float) -> float:
    """Correlation of two inputs when the type of the first has a covariance function."""
    if a is b:
        return 1.0
    cov = getattr(a, "covariance", None)
    if not callable(cov):
        return 0.0
    try:
        value = float(cov(b))
    except (TypeError, ValueError, AttributeError):
        return 0.0
    return max(-1.0, min(1.0, value / (sa * sb)))


def wrap(name: str, plain: Callable, parameters: str, suffix: str) -> Callable:
    """Return the function that takes the plain call first and measured numbers after."""
    params = parameters.split()
    signature = Signature([Parameter(p, Parameter.POSITIONAL_OR_KEYWORD) for p in params])
    exact = [p for p in params if p.startswith(_EXACT)]
    measured = [p for p in params if p not in exact]
    scalar = c.c_float if suffix else c.c_double
    count = len(measured)
    vector = "ln_gamma" in name and not name.startswith(("dhll", "edh", "davies", "pitzer"))
    stem = name.removesuffix(suffix).removeprefix("margules_").removeprefix("van_laar_")
    fields = [f"{stem}_{i + 1}" for i in range(2)] if vector else [stem]
    native: Any = getattr(LIB, "rm_activity_" + name + "_propagate")
    native.restype = c.c_int32
    native.argtypes = [
        c.POINTER(scalar),
        c.POINTER(scalar),
        *[scalar] * len(exact),
        c.POINTER(scalar),
        c.POINTER(scalar),
        c.POINTER(scalar),
        c.POINTER(c.c_int32),
        c.POINTER(scalar),
        c.POINTER(Detail),
    ]

    def correlation_matrix(objects: dict, spread: dict) -> Any:
        live = [p for p in measured if p in objects and spread[p] > 0.0]
        matrix = [0.0] * (count * count)
        for i, p in enumerate(measured):
            matrix[i * count + i] = 1.0
            for j, q in enumerate(measured[:i]):
                if p in live and q in live:
                    r = _correlation(objects[q], objects[p], spread[q], spread[p])
                    matrix[i * count + j] = matrix[j * count + i] = r
        if len(live) < 2 or not any(matrix[i] for i in range(len(matrix)) if i % (count + 1)):
            return None
        return (scalar * len(matrix))(*matrix)

    def uncertain(bound: dict, objects: dict) -> object:
        for p in exact:
            if p in objects:
                message = f"{name}: {p} is an exact input and takes no uncertainty"
                raise TypeError(message)
        nominal = {p: float(objects[p].nominal if p in objects else bound[p]) for p in measured}
        spread = {p: float(objects[p].std_dev) if p in objects else 0.0 for p in measured}
        rows = 2 if vector else 1
        out_value, out_std = (scalar * rows)(), (scalar * rows)()
        out_note, out_grad = (c.c_int32 * rows)(), (scalar * (rows * count))()
        detail = Detail()
        status = native(
            (scalar * count)(*[nominal[p] for p in measured]),
            (scalar * count)(*[spread[p] for p in measured]),
            *[float(bound[p]) for p in exact],
            correlation_matrix(objects, spread),
            out_value,
            out_std,
            out_note,
            out_grad,
            c.byref(detail),
        )
        check(status, detail)
        near, gone = [], {}
        for k in range(rows):
            kind, position = out_note[k] & 255, (out_note[k] >> 8) - 1
            if kind == _NEAR_LIMIT and 0 <= position < len(params) and params[position] not in near:
                near.append(params[position])
            elif kind == _UNAVAILABLE:
                gone[fields[k]] = LIB.rm_activity_note_text(out_note[k]).decode()
        for p in near:
            text = f"near_limit: input {p} is within 2 standard deviations of its limit"
            warnings.warn(NearLimitWarning(text), stacklevel=3)
        values = []
        for k in range(rows):
            total = None if fields[k] in gone else out_value[k]
            for i, p in enumerate(measured):
                g = out_grad[k * count + i]
                if total is not None and p in objects and g != 0.0:
                    total = total + g * (objects[p] - objects[p].nominal)
            values.append(total)
        return UncertainResult(values, fields, gone) if vector else values[0]

    def invoke(*args: object, **kwargs: object) -> object:
        if not kwargs and all(_number(a) for a in args):
            return plain(*args)
        try:
            bound = signature.bind(*args, **kwargs).arguments
        except TypeError:
            return plain(*args, **kwargs)
        objects = {
            p: x
            for p, x in bound.items()
            if not _number(x) and hasattr(x, "nominal") and hasattr(x, "std_dev")
        }
        if not objects:
            return plain(*args, **kwargs)
        return uncertain(bound, objects)

    invoke.__dict__.update(__signature__=signature, __wrapped__=plain)
    invoke.__name__, invoke.__doc__ = plain.__name__, plain.__doc__
    return invoke
