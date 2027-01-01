"""Check number dispatch, exact results and rejected lossy inputs."""

import csv
import inspect
import sys
from collections.abc import Callable
from dataclasses import replace
from fractions import Fraction
from pathlib import Path

import pyrmathactivity as activity
import pytest
from pyrmathactivity import _functions, _number_forms

from .number_examples import cases

ROOT = Path(__file__).resolve().parents[2]
ROWS = {
    r["function"]: r
    for r in csv.DictReader(
        (ROOT / "docs/number-forms.tsv").read_text().splitlines(), delimiter="\t"
    )
}


def convert(value: object, form: Callable) -> object:
    """Change real values while preserving counts, callbacks and model structure shapes."""
    if isinstance(value, activity.Interaction | activity.Groups):
        return replace(
            value,
            **{
                p: convert(getattr(value, p), form)
                for p in value.__dataclass_fields__
                if p not in {"n", "m", "main"}
            },
        )
    if isinstance(value, list):
        return [convert(v, form) for v in value]
    return form(value) if isinstance(value, int | float) else value


@pytest.mark.parametrize("name", list(cases()))
def test_registry_plain_and_f32(name: str) -> None:
    """Given each registry example, Python plain and f32 calls keep the original bits."""
    row = ROWS[name]
    for suffix in ("", "_f32") if row["f32"] != "-" else ("",):
        actual = getattr(activity, name + suffix)(*cases()[name])
        expected = getattr(_functions, name + suffix)(*cases()[name])
        assert actual == expected
    if row["f32"] != "-":
        np = pytest.importorskip("numpy")
        args = tuple(convert(v, np.float32) for v in cases()[name])
        assert getattr(activity, name)(*args) == getattr(_functions, name + "_f32")(*args)


@pytest.mark.parametrize("name", [n for n in cases() if _number_forms.FORMS[n][0] != "-"])
def test_registry_ratios_and_integers(name: str) -> None:
    """Given scalar registry forms, rational and integer calls match plain or exact results."""
    args = cases()[name]
    rational = tuple(Fraction(str(v)) for v in args)
    result = getattr(activity, name)(*rational)
    expected = getattr(_functions, name)(*args)
    assert result == expected or float(result) == pytest.approx(expected)
    if ROWS[name]["ratio"] == "exact":
        assert isinstance(result, Fraction)
    params = inspect.signature(getattr(activity, name)).parameters
    whole = tuple(0 if p in {"x1", "molality", "ionic_strength"} else 1 for p in params)
    assert getattr(activity, name)(*whole) == getattr(_functions, name)(*whole)


def test_registry_coverage() -> None:
    """Given the registry, every form has a binding or a technical reason on the page."""
    page = (ROOT / "python/README.md").read_text()
    for name, row in ROWS.items():
        if row["f64"] == "-":
            continue
        if name not in _number_forms.FORMS:
            assert f"| `{name}` |" in page
            continue
        assert name in cases()
        mode, single = _number_forms.FORMS[name]
        if row["ratio"] != "-" and mode == "-":
            assert f"| `{name}` | ratio/integer:" in page
        elif row["ratio"] != "-":
            assert mode == row["ratio"]
        assert single == (row["f32"] != "-")


def test_exact_and_mixed() -> None:
    """Given rational inputs, return exact fractions; mixed floats keep plain bits."""
    assert activity.margules_gibbs_excess(1, 1, Fraction(1, 2)) == Fraction(1, 4)
    assert isinstance(activity.margules_gibbs_excess(1, 1, Fraction(1, 2)), Fraction)
    assert activity.margules_gibbs_excess(1, 1, 0.5) == 0.25
    with pytest.raises((ValueError, OverflowError)):
        activity.van_laar_gibbs_excess(2**53 + 1, 1, Fraction(1, 2))
    with pytest.raises((ValueError, OverflowError)):
        activity.margules_gibbs_excess(2**53 + 1, 1, 0.5)
    with pytest.raises(ZeroDivisionError):
        activity.margules_gibbs_excess(1, 1, Fraction(1, 0))


def test_boolean_and_signature() -> None:
    """Given boolean real arguments, reject them and preserve public signatures."""
    with pytest.raises(TypeError):
        activity.margules_ln_gamma(a12=True, a21=1.0, x1=0.5)
    assert list(inspect.signature(activity.margules_ln_gamma).parameters) == ["a12", "a21", "x1"]


def test_numpy_dispatch() -> None:
    """Given float32 inputs, select the existing single-precision form."""
    np = pytest.importorskip("numpy")
    args = tuple(np.float32(v) for v in (1.3, 0.7, 0.35))
    assert activity.margules_ln_gamma(*args) == activity.margules_ln_gamma_f32(*args)
    with pytest.raises((ValueError, OverflowError, activity.ActivityError)):
        activity.margules_ln_gamma_f32(1e40, 1.0, 0.5)


def test_no_numpy_import() -> None:
    """Given no numpy import, the dispatcher does not load it."""
    before = "numpy" in sys.modules
    activity.margules_ln_gamma(1.0, 1.0, 0.5)
    assert ("numpy" in sys.modules) == before
