# Copyright (c) 2026 Kevin J. Rice
"""Keep the runnable example and public API documentation in agreement."""

import asyncio
import sys
from pathlib import Path

import ricemath_activity as activity

ROOT = Path(__file__).resolve().parents[2]


def expected_output(path: Path, example: str) -> str:
    """Read the nonempty text block immediately following an example marker."""
    document = path.read_text(encoding="utf-8")
    marker = f"<!-- expected output of {example} -->\n```text\n"
    output, closing, _ = document.split(marker, 1)[1].partition("```\n")
    assert closing
    assert output.strip()
    return output


def test_example_matches_document_and_c() -> None:
    """Given the example, when run, then its output equals both documented blocks."""
    stdout, stderr = asyncio.run(run_example())
    expected = expected_output(ROOT / "docs/python.md", "python/examples/example.py")
    assert stdout == expected
    assert expected == expected_output(ROOT / "docs/c-api.md", "capi/examples/example.c")
    assert not stderr


def test_document_covers_public_api() -> None:
    """Given the Python guide, when inspected, then sections and all exports are present."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    headings = ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example")
    positions = [document.index(f"## {heading}\n") for heading in headings]
    assert positions == sorted(positions)
    table = document.split("## API\n", 1)[1].split("## Threads\n", 1)[0]
    for name in activity.__all__:
        assert any(line.startswith(f"| `{name}` |") for line in table.splitlines()), name


async def run_example() -> tuple[str, str]:
    """Execute the checked repository example with a bounded subprocess wait."""
    process = await asyncio.create_subprocess_exec(
        sys.executable,
        str(ROOT / "python/examples/example.py"),
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.PIPE,
    )
    try:
        stdout, stderr = await asyncio.wait_for(process.communicate(), timeout=10)
    except TimeoutError:
        process.kill()
        await process.wait()
        raise
    assert process.returncode == 0, stderr.decode()
    return stdout.decode(), stderr.decode()
