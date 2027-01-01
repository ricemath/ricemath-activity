# Copyright (c) 2026 Kevin J. Rice
"""Shared number-form dispatch without importing optional numeric packages."""

import ctypes as c
import sys
from collections.abc import Callable, Sequence
from fractions import Fraction
from functools import wraps
from inspect import Parameter, Signature

from ._errors import check
from ._native import LIB, TYPES, Detail
from ._number_forms import FORMS


def leaves(value: object) -> list:
    """Read real inputs, including the fields of existing model structures."""
    if hasattr(value, "__dataclass_fields__"):
        return [
            v
            for p in getattr(value, "__dataclass_fields__")
            if p not in {"n", "m", "main"}
            for v in leaves(getattr(value, p))
        ]
    if isinstance(value, Sequence) and not isinstance(value, str | bytes):
        return [v for item in value for v in leaves(item)]
    return [value]


def checked(value: object, *, single: bool) -> None:
    """Reject booleans, inexact integers and finite values outside the f32 range."""
    if isinstance(value, bool):
        message = "bool is not a real-number input"
        raise TypeError(message)
    if isinstance(value, int) or (isinstance(value, Fraction) and value.denominator == 1):
        result = float(value)
        if result != value:
            message = "integer cannot be represented exactly as float"
            raise ValueError(message)
    if single and isinstance(value, int | float | Fraction) and abs(value) > 3.4028234663852886e38:
        message = "input exceeds the finite f32 range"
        raise OverflowError(message)


def ratio_call(name: str, values: list, mode: str) -> object:
    """Call the checked C ratio ABI with independent storage for each call."""
    kind = TYPES["rm_ratio"]
    inputs = []
    for value in values:
        fraction = Fraction(value)
        if not -(2**63) <= fraction.numerator < 2**63 or fraction.denominator >= 2**63:
            message = "ratio numerator and denominator must fit signed 64 bits"
            raise OverflowError(message)
        inputs.append(kind(fraction.numerator, fraction.denominator))
    pair = "ln_gamma" in name and name.startswith(("margules", "van_laar"))
    output = ((kind if mode == "exact" else c.c_double) * (2 if pair else 1))()
    detail = Detail()
    check(getattr(LIB, "rm_activity_" + name + "_ratio")(*inputs, output, c.byref(detail)), detail)
    if mode == "exact":
        return Fraction(output[0].num, output[0].den)
    return tuple(output) if pair else output[0]


def wrap(name: str, plain: Callable, single: Callable, parameters: str, suffix: str) -> Callable:
    """Keep the public signature while dispatching real arguments by their types."""
    signature = Signature(
        [Parameter(p, Parameter.POSITIONAL_OR_KEYWORD) for p in parameters.split()]
    )
    mode, available = FORMS.get(name, ("-", False))

    @wraps(plain)
    def invoke(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs).arguments
        real = [
            v
            for p, value in bound.items()
            if p not in {"work", "out", "ln_gamma"} and not p.startswith(("z_", "nu_"))
            for v in leaves(value)
        ]
        if any(isinstance(v, bool) for value in bound.values() for v in leaves(value)):
            message = "bool is not a numeric input"
            raise TypeError(message)
        numpy = sys.modules.get("numpy")
        f32 = getattr(numpy, "float32", ())
        use_single = bool(suffix) or bool(real and all(isinstance(v, f32) for v in real))
        if not suffix and mode != "-" and real and all(isinstance(v, int | Fraction) for v in real):
            return ratio_call(name, list(bound.values()), mode)
        for value in real:
            checked(value, single=use_single)
        values = {p: float(v) if isinstance(v, Fraction) else v for p, v in bound.items()}
        return (single if use_single and available else plain)(**values)

    invoke.__dict__.update(
        __signature__=signature, __wrapped__=getattr(plain, "__wrapped__", plain),
    )
    return invoke
