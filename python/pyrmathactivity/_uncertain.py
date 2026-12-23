# Copyright (c) 2026 Kevin J. Rice
"""Numbers with an uncertainty for the scalar functions, through duck typing.

The plain call is tried first and is not changed. Only when an argument is not a plain number
does the wrapper look for the attributes ``nominal`` and ``std_dev``; no uncertainty package
is imported. The result is made with the operators of the caller's objects, so the
correlations of the inputs are kept.
"""

import ctypes as c
import warnings
from collections.abc import Callable, Iterator, Sequence
from inspect import Parameter, Signature
from typing import Any, cast, overload

from ._errors import check
from ._native import LIB, Detail


def _declare(name: str, result: object, arguments: list) -> Callable:
    """Return the C function of the name with its result and argument types set."""
    return c.CFUNCTYPE(result, *arguments)((name, LIB))


_note_text = _declare("rm_activity_note_text", c.c_char_p, [c.c_int32])
_EXACT = ("z_", "nu_")
_NEAR_LIMIT, _UNAVAILABLE = 1, 2


class NearLimitWarning(UserWarning):
    """An input is within 2 standard deviations of its limit; the result is valid."""


class UncertainResult(Sequence):
    """The fields of a result with more than one field; an unavailable field is None."""

    __slots__ = ("fields", "unavailable", "values")

    def __init__(
        self, values: Sequence, fields: Sequence[str], unavailable: dict
    ) -> None:
        """Keep the values, their names and the reasons of the unavailable fields."""
        self.values, self.fields, self.unavailable = (
            tuple(values),
            tuple(fields),
            dict(unavailable),
        )

    @overload
    def __getitem__(self, index: int) -> Any: ...
    @overload
    def __getitem__(self, index: slice) -> Sequence: ...
    def __getitem__(self, index: int | slice) -> Any:
        """Return one field by position."""
        return self.values[index]

    def __len__(self) -> int:
        """Return the number of fields."""
        return len(self.values)

    def __iter__(self) -> Iterator:
        """Iterate over the fields, so that the result unpacks like the plain tuple."""
        return iter(self.values)

    def __repr__(self) -> str:
        """Show each field and, when there is one, the reason it is unavailable."""
        parts = [f"{n}={v!r}" for n, v in zip(self.fields, self.values, strict=True)]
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
        value = float(cast("Any", cov(b)))
    except (TypeError, ValueError, AttributeError):
        return 0.0
    return max(-1.0, min(1.0, value / (sa * sb)))


class _Binding:
    """One public function: its parameters, its C function and its result fields."""

    def __init__(self, name: str, parameters: str, suffix: str) -> None:
        """Declare the C function of the name with its _propagate argument types."""
        self.name, self.params = name, parameters.split()
        self.exact = [p for p in self.params if p.startswith(_EXACT)]
        self.measured = [p for p in self.params if p not in self.exact]
        self.scalar = c.c_float if suffix else c.c_double
        names = ("dhll", "edh", "davies", "pitzer")
        self.rows = 2 if "ln_gamma" in name and not name.startswith(names) else 1
        stem = (
            name.removesuffix(suffix)
            .removeprefix("margules_")
            .removeprefix("van_laar_")
        )
        self.fields = (
            [f"{stem}_{i + 1}" for i in range(2)] if self.rows == 2 else [stem]
        )
        pointer = c.POINTER(self.scalar)
        self.native = _declare(
            "rm_activity_" + name + "_propagate",
            c.c_int32,
            [
                pointer,
                pointer,
                *[self.scalar] * len(self.exact),
                pointer,
                pointer,
                pointer,
                c.POINTER(c.c_int32),
                pointer,
                c.POINTER(Detail),
            ],
        )

    def matrix(self, objects: dict, spread: dict) -> object:
        """Return the correlation matrix of the inputs, or None when they are independent."""
        n, live = (
            len(self.measured),
            [p for p in self.measured if p in objects and spread[p] > 0],
        )
        cells = [0.0] * (n * n)
        for i, p in enumerate(self.measured):
            cells[i * n + i] = 1.0
            for j, q in enumerate(self.measured[:i]):
                if p in live and q in live:
                    r = _correlation(objects[q], objects[p], spread[q], spread[p])
                    cells[i * n + j] = cells[j * n + i] = r
        if not any(cells[i] for i in range(len(cells)) if i % (n + 1)):
            return None
        return (self.scalar * len(cells))(*cells)

    def call(self, bound: dict, objects: dict) -> tuple:
        """Call the C function; return the outputs, the notes and the gradient."""
        n, rows, kind = len(self.measured), self.rows, self.scalar
        nominal = [
            float(objects[p].nominal if p in objects else bound[p])
            for p in self.measured
        ]
        spread = {
            p: float(objects[p].std_dev) if p in objects else 0.0 for p in self.measured
        }
        out = (
            (kind * rows)(),
            (kind * rows)(),
            (c.c_int32 * rows)(),
            (kind * (rows * n))(),
        )
        detail = Detail()
        status = self.native(
            (kind * n)(*nominal),
            (kind * n)(*[spread[p] for p in self.measured]),
            *[float(bound[p]) for p in self.exact],
            self.matrix(objects, spread),
            *out,
            c.byref(detail),
        )
        check(status, detail)
        return out

    def warn_and_gather(self, notes: Sequence[int]) -> dict:
        """Warn for each near_limit input; return the reasons of unavailable fields."""
        near, gone = [], {}
        for k, note in enumerate(notes):
            kind, position = note & 255, (note >> 8) - 1
            if kind == _NEAR_LIMIT and 0 <= position < len(self.params):
                near.append(self.params[position]) if self.params[
                    position
                ] not in near else None
            elif kind == _UNAVAILABLE:
                gone[self.fields[k]] = _note_text(note).decode()
        for p in near:
            text = f"near_limit: input {p} is within 2 standard deviations of its limit"
            warnings.warn(NearLimitWarning(text), stacklevel=4)
        return gone

    def uncertain(self, bound: dict, objects: dict) -> object:
        """Return value + sum of gradient * (input - nominal), made with the caller's operators."""
        for p in self.exact:
            if p in objects:
                message = f"{self.name}: {p} is an exact input and takes no uncertainty"
                raise TypeError(message)
        out_value, _, out_note, out_grad = self.call(bound, objects)
        gone = self.warn_and_gather(list(out_note))
        n, values = len(self.measured), []
        for k in range(self.rows):
            total = None if self.fields[k] in gone else out_value[k]
            for i, p in enumerate(self.measured):
                if total is not None and p in objects and out_grad[k * n + i] != 0.0:
                    total = total + out_grad[k * n + i] * (
                        objects[p] - objects[p].nominal
                    )
            values.append(total)
        return (
            UncertainResult(values, self.fields, gone) if self.rows == 2 else values[0]
        )


def wrap(name: str, plain: Callable, parameters: str, suffix: str) -> Callable:
    """Return the function that takes the plain call first and measured numbers after."""
    signature = Signature(
        [Parameter(p, Parameter.POSITIONAL_OR_KEYWORD) for p in parameters.split()]
    )
    binding = _Binding(name, parameters, suffix)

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
        return binding.uncertain(bound, objects)

    invoke.__dict__.update(__signature__=signature, __wrapped__=plain)
    invoke.__name__, invoke.__doc__ = plain.__name__, plain.__doc__
    return invoke
