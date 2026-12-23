# Copyright (c) 2026 Kevin J. Rice
"""Uncertain numbers: duck-typed inputs with a small first-order test class (no network)."""

import itertools
import math
import struct
import sys
import warnings
from pathlib import Path
from typing import Any

import pytest

import pyrmathactivity as _activity
from pyrmathactivity import _functions

TABLE = Path(__file__).resolve().parents[2] / "tests/data/uncertain_reference.tsv"
SD = 0.01
_ids = itertools.count()
_sources: dict = {}
activity: Any = _activity


class Lin:
    """A number with a first-order dependence on independent sources."""

    def __init__(self, nominal: float, terms: dict) -> None:
        """Keep the nominal value and the derivative with respect to each source."""
        self.nominal, self.terms = nominal, terms

    @classmethod
    def source(cls, nominal: float, std_dev: float) -> "Lin":
        """Make a new independent input."""
        key = next(_ids)
        _sources[key] = std_dev
        return cls(nominal, {key: 1.0})

    @property
    def std_dev(self) -> float:
        """Return the standard deviation of independent sources."""
        return math.sqrt(sum((g * _sources[k]) ** 2 for k, g in self.terms.items()))

    def __add__(self, other: "Lin | float") -> "Lin":
        """Add a number or another Lin."""
        if not isinstance(other, Lin):
            return Lin(self.nominal + other, self.terms)
        keys = self.terms.keys() | other.terms.keys()
        terms = {k: self.terms.get(k, 0.0) + other.terms.get(k, 0.0) for k in keys}
        return Lin(self.nominal + other.nominal, terms)

    __radd__ = __add__

    def __neg__(self) -> "Lin":
        """Negate."""
        return Lin(-self.nominal, {k: -g for k, g in self.terms.items()})

    def __sub__(self, other: "Lin | float") -> "Lin":
        """Subtract a number or another Lin."""
        return self + (-other)

    def __mul__(self, other: float) -> "Lin":
        """Multiply by a plain number."""
        return Lin(self.nominal * other, {k: g * other for k, g in self.terms.items()})

    __rmul__ = __mul__


class Fixed:
    """An input with fixed attributes and no operators (the call fails before it needs them)."""

    def __init__(self, nominal: float, std_dev: float) -> None:
        """Keep the two attributes."""
        self.nominal, self.std_dev = nominal, std_dev


def bits(x: float) -> bytes:
    """Return the bytes of a float."""
    return struct.pack("<d", x)


def rows() -> list[tuple[str, int, list[float], float, list[float]]]:
    """Read the reference rows that have no integer inputs."""
    result = []
    for line in TABLE.read_text().splitlines():
        if line.startswith("#"):
            continue
        name, output, ints, point, value, gradient = line.split("\t")
        if not ints:
            numbers = [float(v) for v in point.split(",")]
            result.append(
                (
                    name,
                    int(output),
                    numbers,
                    float(value),
                    [float(g) for g in gradient.split(",")],
                )
            )
    return result


def test_plain_calls_keep_type_and_bits_and_import_nothing() -> None:
    """Given plain numbers, when a function runs, then type and bits equal the plain layer."""
    for name, _, point, _, _ in rows():
        wrapped, plain = getattr(activity, name), getattr(_functions, name)
        a, b = wrapped(*point), plain(*point)
        assert type(a) is type(b)
        pairs = zip(a, b, strict=True) if isinstance(a, tuple) else [(a, b)]
        assert all(bits(x) == bits(y) for x, y in pairs)
    assert "pyrmathuncertain" not in sys.modules


def test_reference_values_and_std_dev() -> None:
    """Given the reference rows, when each input has std_dev 0.01, then value and std_dev agree."""
    for name, output, point, value, gradient in rows():
        inputs = [Lin.source(v, SD) for v in point]
        result = getattr(activity, name)(*inputs)
        field = (
            result[output] if isinstance(result, activity.UncertainResult) else result
        )
        assert field.nominal == pytest.approx(value, rel=1e-9)
        expected = math.sqrt(sum((g * SD) ** 2 for g in gradient))
        assert field.std_dev == pytest.approx(expected, rel=1e-9)


def test_mixed_exact_and_uncertain_inputs() -> None:
    """Given one uncertain input and plain numbers, then only that input adds variance."""
    gradient = next(
        g for n, o, p, _, g in rows() if n == "margules_ln_gamma" and o == 0
    )
    result = activity.margules_ln_gamma(Lin.source(1.3, SD), 0.7, 0.35)
    assert result[0].std_dev == pytest.approx(abs(gradient[0]) * SD, rel=1e-9)


def test_same_input_in_two_calls_keeps_correlation() -> None:
    """Given one input in two calls, when subtracted, then std_dev is that of g1 - g2."""
    g1 = next(g for n, o, _, _, g in rows() if n == "margules_ln_gamma" and o == 0)[0]
    g2 = next(g for n, o, _, _, g in rows() if n == "margules_gibbs_excess" and o == 0)[
        0
    ]
    x = Lin.source(1.3, SD)
    first = activity.margules_ln_gamma(x, 0.7, 0.35)[0]
    second = activity.margules_gibbs_excess(x, 0.7, 0.35)
    assert (first - second).std_dev == pytest.approx(abs(g1 - g2) * SD, rel=1e-9)
    assert (first - second).std_dev < math.hypot(g1, g2) * SD
    assert (first - first).std_dev == 0.0


def test_errors_name_the_input() -> None:
    """Given bad std_dev or a nominal outside the range, then the binding error names it."""
    bad = Fixed(1.3, -1.0)
    with pytest.raises(activity.ActivityError) as caught:
        activity.margules_ln_gamma(bad, 0.7, 0.35)
    assert "std_dev" in str(caught.value)
    assert caught.value.name == "a12"
    with pytest.raises(activity.InvalidInputError) as caught:
        activity.margules_ln_gamma(Lin.source(1.3, SD), 0.7, Lin.source(1.5, SD))
    assert caught.value.name == "x1"


def test_near_limit_warns_and_gives_the_result() -> None:
    """Given x1 within 2 std_dev of 1, then the full result comes with a NearLimitWarning."""
    x = Lin.source(0.99, SD)
    with pytest.warns(activity.NearLimitWarning, match="x1"):
        result = activity.margules_gibbs_excess(1.3, 0.7, x)
    with warnings.catch_warnings():
        warnings.simplefilter("error")
        plain = activity.margules_gibbs_excess(1.3, 0.7, 0.99)
    assert bits(result.nominal) == bits(plain)


def test_exact_integer_inputs_take_no_uncertainty() -> None:
    """Given an uncertain charge, then a TypeError names it; plain errors are unchanged."""
    with pytest.raises(TypeError, match="z_plus"):
        activity.dhll_ln_gamma(Lin.source(1.0, SD), Lin.source(1.0, SD), 1.0, 0.1)
    with pytest.raises(TypeError):
        activity.margules_ln_gamma("a", 0.7, 0.35)
