# Copyright (c) 2026 Kevin J. Rice
"""Check the PyPI page: python/README.md and the readme settings of pyproject.toml."""

import asyncio
import re
import sys
import tomllib
from pathlib import Path

PYTHON = Path(__file__).resolve().parents[1]
README = (PYTHON / "README.md").read_text(encoding="utf-8")


async def run(code: str) -> str:
    """Run the code in a new interpreter with a bounded wait and return what it prints."""
    process = await asyncio.create_subprocess_exec(
        sys.executable,
        "-c",
        code,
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
    return stdout.decode()


def test_example_prints_the_documented_output() -> None:
    """Given the README, when its first Python block runs, then it prints the next text block."""
    code, rest = README.split("```python\n", 1)[1].split("```\n", 1)
    expected = rest.split("```text\n", 1)[1].split("```", 1)[0]
    assert expected.strip()
    assert asyncio.run(run(code)) == expected


def test_readme_sections_are_in_order() -> None:
    """Given the README, when read, then the title and the sections are in the PyPI order."""
    assert README.startswith("# pyrmathactivity\n")
    assert re.findall(r"^## (.+)$", README, re.MULTILINE) == [
        "Install",
        "Example",
        "What you can calculate",
        "Errors and number types",
        "Accuracy",
        "Rust core",
        "Licence",
    ]
    assert "pip install pyrmathactivity\n" in README


def test_readme_links_are_absolute_and_text_is_for_users() -> None:
    """Given the README, when read, then each link is https and no repository work text occurs."""
    links = re.findall(r"\]\(([^)]*)\)|^\[[^\]]+\]:\s*(\S+)|<([a-z]+:[^>]*)>", README, re.MULTILINE)
    assert links
    for groups in links:
        assert "".join(groups).startswith("https://"), groups
    for text in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert text not in README


def test_pyproject_names_the_readme_and_urls() -> None:
    """Given pyproject.toml, when parsed, then it names the readme file and the four URLs."""
    text = (PYTHON / "pyproject.toml").read_text(encoding="utf-8")
    assert '\nreadme = "README.md"\n' in text
    project = tomllib.loads(text)["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert {"Homepage", "Documentation", "Repository", "Issues"} <= set(project["urls"])
