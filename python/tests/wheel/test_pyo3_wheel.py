# Copyright (c) 2026 Kevin J. Rice
"""Check the installed maturin wheel: compiled pyo3 module in use, ctypes layer inside.

The gate wheel step runs this file in a fresh virtual environment with the wheel installed,
next to python/tests/test_replay.py, which then replays the fixtures through the pyo3 module.
"""

import importlib
import importlib.machinery
import importlib.resources
import os
import zipfile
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
    native = 0
    for name, _ in _functions.ALL_FUNCTIONS:
        for suffix in ("", "_f32"):
            wrapper = getattr(activity, name + suffix)
            function = getattr(wrapper, "__wrapped__", wrapper)
            assert function is getattr(pyo3, name + suffix), f"{name}{suffix} is not from pyo3"
            native += function is not getattr(_functions, name + suffix)
    assert native >= 28, f"only {native} public functions are compiled into the pyo3 module"


def test_pyo3_module_exports_every_public_name_of_the_ctypes_layer() -> None:
    """Given the head, when the public names are listed, then the pyo3 module has each one."""
    pyo3 = importlib.import_module("pyrmathactivity._native_pyo3")
    functions = {n + s for n, _ in _functions.ALL_FUNCTIONS for s in ("", "_f32")}
    public = set(activity.__all__) - {"NearLimitWarning", "UncertainResult"}
    assert functions | {"Groups", "Interaction", "LibraryNotFoundError", "__version__"} <= public
    missing = sorted(name for name in public if not hasattr(pyo3, name))
    assert not missing, f"the pyo3 module lacks {missing}"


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


def test_installed_wheel_has_assistant_catalogue() -> None:
    """Given the installed wheel, when opened as a resource, then the catalogue matches docs."""
    root = Path(__file__).resolve().parents[3]
    resource = importlib.resources.files("pyrmathactivity").joinpath("assistant.json")
    assert resource.read_bytes() == (root / "docs/assistant/functions.json").read_bytes()
    assert "pyrmathactivity/assistant.json" in wheel_names()
