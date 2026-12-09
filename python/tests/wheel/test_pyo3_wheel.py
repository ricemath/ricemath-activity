# Copyright (c) 2026 Kevin J. Rice
"""Check the installed maturin wheel: compiled pyo3 module in use, ctypes layer inside.

The gate wheel step runs this file in a fresh virtual environment with the wheel installed,
next to python/tests/test_replay.py, which then replays the fixtures through the pyo3 module.
"""

import copy
import ctypes
import importlib
import importlib.machinery
import inspect
import os
import zipfile
from collections.abc import Callable
from pathlib import Path

import pyrmathactivity as activity
import pytest
from pyrmathactivity import _errors, _functions, _native

CTYPES_LAYER = (
    "__init__.py",
    "__init__.pyi",
    "_errors.py",
    "_functions.py",
    "_native.py",
    "py.typed",
)


def wheel_names() -> list[str]:
    """Return the file list of the wheel that PYRMATHACTIVITY_WHEEL names."""
    path = os.environ.get("PYRMATHACTIVITY_WHEEL")
    assert path, "PYRMATHACTIVITY_WHEEL must name the built wheel"
    with zipfile.ZipFile(path) as wheel:
        return wheel.namelist()


def test_installed_wheel_uses_the_pyo3_module() -> None:
    """Given the installed wheel, when imported, then the compiled _native_pyo3 is in use."""
    pyo3 = importlib.import_module("pyrmathactivity._native_pyo3")
    location = pyo3.__file__
    spec = pyo3.__spec__
    assert location is not None
    assert spec is not None
    assert "/wheel-venv/" in Path(location).as_posix()
    assert isinstance(spec.loader, importlib.machinery.ExtensionFileLoader)
    assert Path(location).name.startswith("_native_pyo3.abi3.")
    for name, _ in _functions.ALL_FUNCTIONS:
        for suffix in ("", "_f32"):
            function = getattr(activity, name + suffix)
            assert function is getattr(pyo3, name + suffix), f"{name}{suffix} is not from pyo3"


def test_pyo3_module_exports_every_public_name_of_the_ctypes_layer() -> None:
    """Given the head, when the public names are listed, then the pyo3 module has each one."""
    pyo3 = importlib.import_module("pyrmathactivity._native_pyo3")
    functions = {n + s for n, _ in _functions.ALL_FUNCTIONS for s in ("", "_f32")}
    public = set(activity.__all__)
    assert functions | {"Groups", "Interaction", "LibraryNotFoundError", "__version__"} <= public
    missing = sorted(name for name in public if not hasattr(pyo3, name))
    assert not missing, f"the pyo3 module lacks {missing}"
    for name in sorted(public - functions):
        assert getattr(pyo3, name) == getattr(activity, name), name
    for name in sorted(functions):
        pyo3_signature = inspect.signature(getattr(pyo3, name))
        ctypes_signature = inspect.signature(getattr(_functions, name))
        assert str(pyo3_signature) == str(ctypes_signature).replace(" -> object", ""), name


# Invented test inputs, not published data. Each entry is one call; lists are fresh per call.
TABLE = activity.Interaction(2, a=[0.0, 0.3, -0.2, 0.0], b=[0.0, 40.0, 25.0, 0.0])
GROUPS = activity.Groups(2, 2, [0.9, 1.0], [0.8, 1.2], [0, 1], [1.0, 1.0, 0.0, 2.0])
X, PSAT, T = [0.4, 0.6], [30.0, 70.0], 330.0


def ideal(x: list, out: list) -> None:
    """Write activity logarithms that depend on the composition."""
    out[:] = [0.3 * x[1] ** 2, 0.3 * x[0] ** 2]


def failing(x: list, out: list) -> None:
    """Raise, as a faulty caller callback does."""
    raise KeyError((len(x), len(out)))


def not_finite(x: list, out: list) -> None:
    """Write values that are not finite."""
    out[:] = [float("nan")] * len(x)


def calls() -> dict[str, list]:
    """Return fresh arguments of each model and pressure function."""
    work, out, matrix = [0.0] * 8, [0.0] * 2, [0.0] * 4
    wilson = [TABLE, T, X]
    nrtl = [TABLE, [0.0, 0.3, 0.3, 0.0], T, X]
    uniquac = [[0.9, 2.1], [1.4, 1.9], TABLE, T, X]
    unifac = [GROUPS, TABLE, T, X]
    found = {
        "wilson_ln_gamma": [*wilson, work, out],
        "wilson_gibbs_excess": wilson,
        "nrtl_ln_gamma": [*nrtl, work, out],
        "nrtl_ln_gamma_dn": [*nrtl, work, matrix],
        "nrtl_gibbs_excess": nrtl,
        "uniquac_ln_gamma": [*uniquac, work, out],
        "uniquac_ln_gamma_dn": [*uniquac, work, matrix],
        "uniquac_gibbs_excess": uniquac,
        "unifac_ln_gamma": [*unifac, work, out],
        "unifac_gibbs_excess": [*unifac, work],
        "unifac_dortmund_ln_gamma": [*unifac, work, out],
        "unifac_dortmund_gibbs_excess": [*unifac, work],
        "unifac_work_len": [2, 3],
        "bubble_pressure": [PSAT, X, ideal, out],
        "dew_pressure": [PSAT, X, ideal, work[:2], out],
    }
    return copy.deepcopy(found)


def outcome(function: Callable, args: list) -> tuple:
    """Return the result or the error of a call, and the caller's lists after it."""
    try:
        result = repr(function(*args))
    except (
        ArithmeticError,
        AttributeError,
        LookupError,
        TypeError,
        ValueError,
        activity.ActivityError,
        ctypes.ArgumentError,
    ) as error:
        result = repr((type(error), vars(error), str(error)))
    return result, repr([a for a in args if isinstance(a, list)])


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("name", sorted(calls()))
def test_pyo3_results_equal_ctypes_results(name: str, suffix: str) -> None:
    """Given valid inputs, both layers give equal results and equal written lists."""
    pyo3 = importlib.import_module("pyrmathactivity._native_pyo3")
    expected = outcome(getattr(_functions, name + suffix), calls()[name])
    assert "Error" not in expected[0], expected
    assert outcome(getattr(pyo3, name + suffix), calls()[name]) == expected


BAD = [
    float("nan"),
    -1.0,
    [],
    [0.5],
    [-1.0, 2.0],
    activity.Interaction(0),
    activity.Interaction(2, a=[1.0]),
    activity.Groups(2, 2, [0.9, 1.0], [0.8, 1.2], [0, -1], [1.0, 1.0, 0.0, 2.0]),
    activity.Groups(0, 2, [], [], [], []),
    failing,
    not_finite,
    None,
]


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("name", sorted(calls()))
def test_pyo3_errors_equal_ctypes_errors(name: str, suffix: str) -> None:
    """Given each argument replaced by a bad value, both layers have the same outcome."""
    pyo3 = importlib.import_module("pyrmathactivity._native_pyo3")
    errors = 0
    for position in range(len(calls()[name])):
        for bad in BAD:
            ctypes_args, pyo3_args = calls()[name], calls()[name]
            ctypes_args[position] = copy.deepcopy(bad)
            pyo3_args[position] = copy.deepcopy(bad)
            expected = outcome(getattr(_functions, name + suffix), ctypes_args)
            found = outcome(getattr(pyo3, name + suffix), pyo3_args)
            where = f"argument {position} = {bad!r}"
            if "TypeError" in expected[0]:  # also inside ctypes.ArgumentError
                assert "TypeError" in found[0], where
            else:
                assert found == expected, where
            errors += "Error" in expected[0]
    assert errors


def test_pyo3_errors_are_the_ctypes_error_classes() -> None:
    """Given the installed wheel, when a pyo3 call fails, then one except clause catches it."""
    pyo3 = importlib.import_module("pyrmathactivity._native_pyo3")
    assert pyo3.ERRORS is _errors.ERRORS
    assert pyo3.ActivityError is activity.ActivityError
    with pytest.raises(activity.ActivityError) as caught:
        pyo3.margules_ln_gamma(1.0, 1.0, float("nan"))
    error = caught.value
    assert type(error) is _errors.ERRORS[error.status & 255]
    assert error.name == "x1"
    assert error.position == 2


def test_wheel_holds_pyo3_module_and_ctypes_layer() -> None:
    """Given the built wheel, when its file list is read, then it holds both bindings."""
    names = wheel_names()
    assert any(n.startswith("pyrmathactivity/_native_pyo3.abi3.") for n in names), names
    for file in CTYPES_LAYER:
        assert f"pyrmathactivity/{file}" in names, f"wheel has no pyrmathactivity/{file}"
    lib_names = [n for n in names if n.startswith("pyrmathactivity/_lib/")]
    assert any("ricemath_activity_capi" in n for n in lib_names), lib_names
    assert "pyrmathactivity/_lib/ricemath_activity.h" in names


def test_ctypes_layer_loads_the_bundled_library() -> None:
    """Given the installed wheel, when the ctypes layer loads, then it uses the bundled library."""
    assert "/wheel-venv/" in Path(_native.__file__).as_posix()
    assert (_native.PACKAGE / "_lib").is_dir()
    assert activity.__version__
