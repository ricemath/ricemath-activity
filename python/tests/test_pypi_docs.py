# Copyright (c) 2026 Kevin J. Rice
"""Check the documents that the PyPI sidebar links to, and the links to them."""

import asyncio
import re
import tomllib
from pathlib import Path

import pytest

from .test_readme import run

ROOT = Path(__file__).resolve().parents[2]
NAMES = ("python-install.md", "python-wheels.md", "python-notes.md")
DOCS = {name: (ROOT / "docs" / name).read_text(encoding="utf-8") for name in NAMES}
BASE = "https://github.com/ricemath/ricemath-activity/blob/main/"
BLOCKS = [
    pytest.param(block, id=f"{name}-{number}")
    for name in ("python-install.md", "python-notes.md")
    for number, block in enumerate(
        re.findall(r"^```python\n(.*?)^```", DOCS[name], re.MULTILINE | re.DOTALL)
    )
    if block.split("\n", 1)[0] != "# not run"
]


@pytest.mark.parametrize("name", NAMES)
def test_document_has_a_title_good_links_and_user_text(name: str) -> None:
    """Given a document, then it has a title, its relative links exist and no work text occurs."""
    text = DOCS[name]
    assert text.startswith("# ")
    for link in re.findall(r"\]\(([^)]*)\)", text):
        if not link.startswith(("https://", "#")):
            assert (ROOT / "docs" / link.split("#", 1)[0]).is_file(), link
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert word not in text


def test_install_document_names_the_commands_and_the_variable() -> None:
    """Given the install document, then it has the install, venv, build and variable text."""
    text = DOCS["python-install.md"]
    gate = (ROOT / "tools/gate.sh").read_text(encoding="utf-8")
    build = "build --quiet --release --offline --locked --target-dir ../target/pyo3"
    assert build in gate
    assert build in text
    for part in (
        "pip install pyrmathactivity\n",
        "Python 3.11 or newer",
        ".venv/bin/activate",
        r".venv\Scripts\Activate.ps1",
        "RICEMATH_ACTIVITY_LIB",
        "LibraryNotFoundError",
    ):
        assert part in text


def test_wheel_table_has_each_workflow_platform() -> None:
    """Given the workflow, then the wheel table has one row for each platform it builds."""
    workflow = (ROOT / ".github/workflows/wheels.yml").read_text(encoding="utf-8")
    assert "platform-wheels.yml@" in workflow
    matrix = [
        ("ubuntu", "x86_64", "auto"),
        ("ubuntu", "x86_64", "musllinux_1_2"),
        ("ubuntu", "aarch64", "auto"),
        ("ubuntu", "aarch64", "musllinux_1_2"),
        ("macos", "x86_64", "off"),
        ("macos", "aarch64", "off"),
        ("windows", "x64", "off"),
    ]
    rows = re.findall(
        r"^\| (?:Linux|macOS|Windows)[^`]*`([^`]+)`", DOCS["python-wheels.md"], re.MULTILINE
    )
    expected = set()
    for system, cpu, libc in matrix:
        if system.startswith("ubuntu"):
            expected.add(f"{'manylinux_*' if libc == 'auto' else libc}_{cpu}")
        elif system.startswith("macos"):
            expected.add(f"macosx_*_{'arm64' if cpu == 'aarch64' else cpu}")
        else:
            expected.add("win_amd64")
    assert matrix
    assert len(rows) == len(matrix)
    assert set(rows) == expected


def test_pyproject_and_readme_link_the_documents() -> None:
    """Given pyproject.toml and the README, then both link the documents with https URLs."""
    text = (ROOT / "python/pyproject.toml").read_text(encoding="utf-8")
    urls = tomllib.loads(text)["project"]["urls"]
    readme = (ROOT / "python/README.md").read_text(encoding="utf-8")
    for key, name in zip(("Install", "Wheels", "Python notes"), NAMES, strict=True):
        assert urls[key] == f"{BASE}docs/{name}"
        assert f"({urls[key]})" in readme
    assert urls["Changelog"] == f"{BASE}CHANGELOG.md"


@pytest.mark.parametrize("code", BLOCKS)
def test_python_block_runs(code: str) -> None:
    """Given a Python block of a document, when it runs, then it ends without an error."""
    asyncio.run(run(code))
