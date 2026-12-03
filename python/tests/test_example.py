# Copyright (c) 2026 Kevin J. Rice
"""Keep the runnable example and public API documentation in agreement."""

import subprocess
import sys
from pathlib import Path

import ricemath_activity as activity

ROOT = Path(__file__).resolve().parents[2]


def expected_output(path: Path, example: str) -> str:
    """Read the nonempty text block immediately following an example marker."""
    document = path.read_text(encoding="utf-8")
    marker = f"<!-- expected output of {example} -->\n```text\n"
    output, closing, _ = document.split(marker, 1)[1].partition("```\n")
    assert closing and output.strip()
    return output


def test_example_matches_document_and_c() -> None:
    """Given the example, when run, then its output equals both documented blocks."""
    result = subprocess.run(
        [sys.executable, str(ROOT / "python/examples/example.py")],
        check=True,
        capture_output=True,
        text=True,
        timeout=10,
    )
    expected = expected_output(ROOT / "docs/python.md", "python/examples/example.py")
    assert result.stdout == expected
    assert expected == expected_output(ROOT / "docs/c-api.md", "capi/examples/example.c")
    assert not result.stderr


def test_document_covers_public_api() -> None:
    """Given the Python guide, when inspected, then sections and all exports are present."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    headings = ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example")
    positions = [document.index(f"## {heading}\n") for heading in headings]
    assert positions == sorted(positions)
    table = document.split("## API\n", 1)[1].split("## Threads\n", 1)[0]
    for name in activity.__all__:
        assert any(line.startswith(f"| `{name}` |") for line in table.splitlines()), name
