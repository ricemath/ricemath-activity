# Copyright (c) 2026 Kevin J. Rice
"""Check the maturin build settings, the wheels workflow and the Python documentation."""

import re
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PLATFORMS = {
    ("ubuntu-24.04", "x86_64", "auto"),
    ("ubuntu-24.04", "x86_64", "musllinux_1_2"),
    ("ubuntu-24.04-arm", "aarch64", "auto"),
    ("ubuntu-24.04-arm", "aarch64", "musllinux_1_2"),
    ("macos-15-intel", "x86_64", '"off"'),
    ("macos-15", "aarch64", '"off"'),
    ("windows-2022", "x64", '"off"'),
}


def test_pyproject_builds_with_maturin() -> None:
    """Given python/pyproject.toml, when parsed, then maturin builds the abi3 pyo3 module."""
    config = tomllib.loads((ROOT / "python/pyproject.toml").read_text(encoding="utf-8"))
    assert config["build-system"]["build-backend"] == "maturin"
    maturin = config["tool"]["maturin"]
    assert maturin["bindings"] == "pyo3"
    assert maturin["module-name"] == "pyrmathactivity._native_pyo3"
    cargo = (ROOT / "python" / maturin["manifest-path"]).read_text(encoding="utf-8")
    assert re.search(r'pyo3 = \{ version = "=0\.30\.1", features = \["extension-module"', cargo)
    assert 'default = ["abi3"]' in cargo
    assert 'abi3 = ["pyo3/abi3-py311"]' in cargo
    assert "free-threaded = []" in cargo
    assert {"path": "pyrmathactivity/_lib/*", "format": "wheel"} in maturin["include"]


def test_wheels_workflow_publishes_only_on_py_tags() -> None:
    """Given wheels.yml, when read, then it builds every platform and only publish has id-token."""
    text = (ROOT / ".github/workflows/wheels.yml").read_text(encoding="utf-8")
    assert "uses: ricemath/" not in text
    assert "maturin" in text
    assert "cibuildwheel" not in text
    assert len(PLATFORMS) == 7
    lowered = text.lower()
    assert "secrets." not in lowered
    assert "twine" not in lowered
    assert 'tags: ["py-v*"]' in text
    assert "if: startsWith(github.ref, 'refs/tags/py-v')" in text
    assert "uses: pypa/gh-action-pypi-publish@" in text
    publish = text[text.index("\n  publish:") :]
    assert text.count("id-token: write") == 1
    assert "id-token: write" in publish
    assert "needs: wheels" in publish


def test_docs_describe_the_compiled_module() -> None:
    """Given docs/python.md, when read, then it names the compiled module and the call overhead."""
    text = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    assert "the wheel uses the compiled pyo3 module" in " ".join(text.lower().split())
    assert "## ctypes and pyo3 call overhead" in text


def test_wheels_workflow_extra_jobs_upload_extra_artifacts() -> None:
    """Given wheels.yml, when read, then sdist and freethreaded upload only extra- artifacts."""
    text = (ROOT / ".github/workflows/wheels.yml").read_text(encoding="utf-8")
    assert re.search(r"^  sdist:$", text, re.MULTILINE)
    assert re.search(r"^  freethreaded:$", text, re.MULTILINE)
    names = re.findall(r"^ {10}name: (\S+)$", text, re.MULTILINE)
    assert "extra-sdist" in names
    assert "extra-freethreaded-${{ matrix.python }}-${{ matrix.os }}" in names
    assert [name for name in names if name.startswith("wheels-")] == ["wheels-${{ matrix.name }}"]
    assert re.search(r"^ {10}pattern: wheels-\*$", text, re.MULTILINE)
