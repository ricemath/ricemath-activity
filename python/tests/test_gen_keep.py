# Copyright (c) 2026 Kevin J. Rice
"""Check that tools/gen_keep.py --check fails when keep.rs misses an exported C function."""

import importlib.util
import sys
from pathlib import Path
from types import ModuleType

import pytest

ROOT = Path(__file__).resolve().parents[2]


def load_tool() -> ModuleType:
    """Import tools/gen_keep.py as a module."""
    spec = importlib.util.spec_from_file_location("gen_keep", ROOT / "tools/gen_keep.py")
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def test_check_passes_on_the_repository_file(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given the committed keep.rs, when --check runs, then it returns 0."""
    monkeypatch.setattr(sys, "argv", ["gen_keep.py", "--check"])
    assert load_tool().main() == 0


def test_check_fails_when_a_function_is_missing(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    """Given a keep.rs without one C function, when --check runs, then it returns 1."""
    tool = load_tool()
    lines = (ROOT / "python/pyo3/src/keep.rs").read_text(encoding="utf-8").splitlines()
    kept = [line for line in lines if "rm_activity_version " not in line]
    assert len(kept) == len(lines) - 1
    stale = tmp_path / "keep.rs"
    stale.write_text("\n".join(kept) + "\n", encoding="utf-8")
    monkeypatch.setattr(tool, "TARGET", stale)
    monkeypatch.setattr(sys, "argv", ["gen_keep.py", "--check"])
    assert tool.main() == 1
