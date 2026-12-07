# Copyright (c) 2026 Kevin J. Rice
"""Given the pyo3 package python/pyo3, prove its manifest, module and exception classes."""

import asyncio
import json
import re
import shutil
import tomllib
from pathlib import Path

import pytest
from pyrmactivity import _errors, _native, _native_pyo3

ROOT = Path(__file__).resolve().parents[3]
PACKAGE = ROOT / "python" / "pyo3"
FIELDS = ("status", "kind", "kind_name", "name", "reason", "position")
TIMEOUT_SECONDS = 50


async def _run(*args: str) -> bytes:
    """Run a command in the repository root with a bounded wait and return its stdout."""
    process = await asyncio.create_subprocess_exec(
        *args,
        cwd=ROOT,
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.PIPE,
    )
    stdout, stderr = await asyncio.wait_for(process.communicate(), TIMEOUT_SECONDS)
    assert process.returncode == 0, stderr.decode()
    return stdout


def _signature(cls: type) -> tuple[str, tuple[str, ...]]:
    """Return the class name and the names of its direct base classes."""
    return cls.__name__, tuple(base.__name__ for base in cls.__bases__)


def _fields(error: BaseException) -> dict[str, object]:
    """Return the instance fields that the ctypes layer sets on an exception."""
    return {key: value for key, value in vars(error).items() if not key.startswith("_")}


def _ctypes_error(status: int, field: str, reason: str, found: int | None) -> BaseException:
    """Return the exception that the ctypes layer raises for a C status and its details."""
    detail = _native.Detail()
    detail.field, detail.reason = field.encode(), reason.encode()
    if found is not None:
        detail.set, detail.found = 2, found
    with pytest.raises(_errors.ActivityError) as caught:
        _errors.check(status, detail)
    return caught.value


def _pyo3_error(status: int, field: str, reason: str, found: int | None) -> BaseException:
    """Return the exception that the pyo3 module raises for a C status and its details."""
    with pytest.raises(_native_pyo3.ActivityError) as caught:
        _native_pyo3.raise_status(status, field, reason, found)
    return caught.value


def test_pyo3_package_is_outside_the_root_workspace() -> None:
    """Given the root Cargo.toml, cargo metadata lists no python/pyo3 member."""
    cargo = shutil.which("cargo")
    assert cargo is not None
    out = asyncio.run(_run(cargo, "metadata", "--offline", "--no-deps", "--format-version", "1"))
    metadata = json.loads(out)
    manifests = {Path(p["manifest_path"]).resolve() for p in metadata["packages"]}
    assert (PACKAGE / "Cargo.toml").resolve() not in manifests
    assert all(PACKAGE not in Path(m).parents for m in manifests)
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    assert root["workspace"]["exclude"] == ["python/pyo3"]


def test_pyo3_manifest_is_pinned_and_linted() -> None:
    """Given python/pyo3/Cargo.toml, check crate type, pin, features, path and lint tables."""
    manifest = tomllib.loads((PACKAGE / "Cargo.toml").read_text(encoding="utf-8"))
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    assert manifest["lib"]["crate-type"] == ["cdylib"]
    pyo3 = manifest["dependencies"]["pyo3"]
    assert re.fullmatch(r"=\d+\.\d+\.\d+", pyo3["version"])
    assert sorted(pyo3["features"]) == ["abi3-py311", "extension-module"]
    crate = manifest["dependencies"]["ricemath-activity"]
    assert set(crate) == {"path"}
    assert (PACKAGE / crate["path"] / "Cargo.toml").resolve() == (ROOT / "Cargo.toml").resolve()
    assert manifest["workspace"]["lints"] == root["workspace"]["lints"]
    assert manifest["lints"] == {"workspace": True}
    lock = (PACKAGE / "Cargo.lock").read_text(encoding="utf-8")
    assert f'name = "pyo3"\nversion = "{pyo3["version"].removeprefix("=")}"' in lock


def test_pyo3_module_imports() -> None:
    """Given the built module, the import works and __name__ is the package path."""
    assert _native_pyo3.__name__ == "pyrmactivity._native_pyo3"


def test_pyo3_error_classes_equal_ctypes_error_classes() -> None:
    """Given both layers, each class has the same name, bases and status number."""
    assert [_signature(cls) for cls in _native_pyo3.ERRORS] == [
        _signature(cls) for cls in _errors.ERRORS
    ]
    for status, cls in enumerate(_errors.ERRORS):
        assert getattr(_native_pyo3, cls.__name__) is _native_pyo3.ERRORS[status]
    assert {k.name: k.value for k in _native_pyo3.ErrorKind} == {
        k.name: k.value for k in _errors.ErrorKind
    }


@pytest.mark.parametrize("found", [None, 7])
@pytest.mark.parametrize("position", [0, 1, 3])
@pytest.mark.parametrize("kind", range(1, 7))
def test_each_status_maps_to_the_same_error_class(
    kind: int,
    position: int,
    found: int | None,
) -> None:
    """Given a C status, both layers raise the same class with the same fields."""
    status = kind + 256 * position
    ctypes_error = _ctypes_error(status, "x", "must be finite", found)
    pyo3_error = _pyo3_error(status, "x", "must be finite", found)
    assert _signature(type(pyo3_error)) == _signature(type(ctypes_error))
    assert _native_pyo3.ERRORS.index(type(pyo3_error)) == _errors.ERRORS.index(type(ctypes_error))
    assert _fields(pyo3_error) == _fields(ctypes_error)
    assert set(FIELDS) <= set(_fields(pyo3_error))
    assert str(pyo3_error) == str(ctypes_error)


@pytest.mark.parametrize(
    ("variant", "cls", "found"),
    [
        ("invalid_input", "InvalidInputError", None),
        ("no_value", "NoValueError", None),
        ("not_converged", "NotConvergedError", 3),
    ],
)
def test_crate_errors_raise_the_ctypes_class(variant: str, cls: str, found: int | None) -> None:
    """Given a crate error, the pyo3 class is the ctypes class of the same C status."""
    with pytest.raises(_native_pyo3.ActivityError) as caught:
        _native_pyo3.raise_core_error(variant)
    assert type(caught.value).__name__ == cls
    assert caught.value.status == _errors.ERRORS.index(getattr(_errors, cls))
    assert getattr(caught.value, "found", None) == found
    with pytest.raises(ValueError, match="unknown variant"):
        _native_pyo3.raise_core_error("other")


def test_pyo3_source_has_no_unsafe_and_no_numpy() -> None:
    """Given the pyo3 source and manifest, there is no unsafe block and no numpy."""
    for path in sorted((PACKAGE / "src").rglob("*.rs")):
        assert not re.search(r"\bunsafe\b", path.read_text(encoding="utf-8")), path
    manifest = tomllib.loads((PACKAGE / "Cargo.toml").read_text(encoding="utf-8"))
    assert not [name for name in manifest["dependencies"] if "numpy" in name]
    lock = tomllib.loads((PACKAGE / "Cargo.lock").read_text(encoding="utf-8"))
    assert not [p["name"] for p in lock["package"] if "numpy" in p["name"]]
