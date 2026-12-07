# Copyright (c) 2026 Kevin J. Rice
"""Check the installed maturin wheel: compiled pyo3 module in use, ctypes layer inside.

The gate wheel step runs this file in a fresh virtual environment with the wheel installed,
next to python/tests/test_replay.py, which then replays the fixtures through the pyo3 module.
"""

import importlib
import importlib.machinery
import os
import zipfile
from pathlib import Path

import pyrmactivity as activity
from pyrmactivity import _errors, _functions, _native

CTYPES_LAYER = (
    "__init__.py",
    "__init__.pyi",
    "_errors.py",
    "_functions.py",
    "_native.py",
    "py.typed",
)


def wheel_names() -> list[str]:
    """Return the file list of the wheel that PYRMACTIVITY_WHEEL names."""
    path = os.environ.get("PYRMACTIVITY_WHEEL")
    assert path, "PYRMACTIVITY_WHEEL must name the built wheel"
    with zipfile.ZipFile(path) as wheel:
        return wheel.namelist()


def test_installed_wheel_uses_the_pyo3_module() -> None:
    """Given the installed wheel, when imported, then the compiled _native_pyo3 is in use."""
    pyo3 = importlib.import_module("pyrmactivity._native_pyo3")
    location = pyo3.__file__
    spec = pyo3.__spec__
    assert location is not None
    assert spec is not None
    assert "/wheel-venv/" in Path(location).as_posix()
    assert isinstance(spec.loader, importlib.machinery.ExtensionFileLoader)
    assert Path(location).name.startswith("_native_pyo3.abi3.")
    bound = 0
    for name, _ in _functions.ALL_FUNCTIONS:
        for suffix in ("", "_f32"):
            function = getattr(activity, name + suffix)
            expected = getattr(pyo3, name + suffix, None) or getattr(
                _functions, name + suffix
            )
            assert function is expected, (
                f"{name}{suffix} is not bound to its expected layer"
            )
            bound += hasattr(pyo3, name + suffix)
    assert bound >= 28, f"only {bound} public functions come from the pyo3 module"


def test_pyo3_errors_are_the_ctypes_error_classes() -> None:
    """Given the installed wheel, when a pyo3 call fails, then one except clause catches it."""
    pyo3 = importlib.import_module("pyrmactivity._native_pyo3")
    assert pyo3.ERRORS is _errors.ERRORS
    assert pyo3.ActivityError is activity.ActivityError
    try:
        pyo3.margules_ln_gamma(1.0, 1.0, float("nan"))
    except activity.ActivityError as error:
        assert type(error) is _errors.ERRORS[error.status & 255]
        assert error.name == "x1"
        assert error.position == 2
    else:
        raise AssertionError("a NaN x1 did not raise")


def test_wheel_holds_pyo3_module_and_ctypes_layer() -> None:
    """Given the built wheel, when its file list is read, then it holds both bindings."""
    names = wheel_names()
    assert any(n.startswith("pyrmactivity/_native_pyo3.abi3.") for n in names), names
    for file in CTYPES_LAYER:
        assert f"pyrmactivity/{file}" in names, f"wheel has no pyrmactivity/{file}"
    assert any(
        n.startswith("pyrmactivity/_lib/") and "ricemath_activity_capi" in n
        for n in names
    )
    assert "pyrmactivity/_lib/ricemath_activity.h" in names


def test_ctypes_layer_loads_the_bundled_library() -> None:
    """Given the installed wheel, when the ctypes layer loads, then it uses the bundled library."""
    assert "/wheel-venv/" in Path(_native.__file__).as_posix()
    assert (_native.PACKAGE / "_lib").is_dir()
    assert activity.__version__
