"""Check number dispatch, exact results and rejected lossy inputs."""

import inspect
import sys
from fractions import Fraction

import pyrmathactivity as activity
import pytest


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
