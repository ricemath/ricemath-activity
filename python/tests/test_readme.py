# Copyright (c) 2026 Kevin J. Rice
"""Check the PyPI page: python/README.md and the readme settings of pyproject.toml."""

import asyncio
import re
import sys
import tomllib
from pathlib import Path

import pytest

PYTHON = Path(__file__).resolve().parents[1]
README = (PYTHON / "README.md").read_text(encoding="utf-8")
BLOCK = re.compile(
    r"```python\n(.*?)```\n(?:\s*Output:\s*```text\n(.*?)```)?", re.DOTALL
)
SECTIONS = [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
]
FORM = ["In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"]
EXAMPLES = [
    pytest.param(c, o, id=str(n)) for n, (c, o) in enumerate(BLOCK.findall(README))
]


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


@pytest.mark.parametrize(("code", "expected"), EXAMPLES)
def test_example_prints_the_documented_output(code: str, expected: str) -> None:
    """Given a Python block of the README, when it runs, then it prints the block after it."""
    output = asyncio.run(run(code))
    if expected:
        assert output == expected


def test_readme_has_examples() -> None:
    """Given the README, when read, then it has many examples and most of them show output."""
    assert len(EXAMPLES) > 30
    assert sum(1 for _, o in BLOCK.findall(README) if o) > 30


def test_readme_sections_are_in_order() -> None:
    """Given the README, when read, then the title and the sections are in the PyPI order."""
    assert README.startswith("# pyrmathactivity\n")
    assert re.findall(r"^## (.+)$", README, re.MULTILINE) == SECTIONS
    assert "pip install pyrmathactivity\n" in README
    assert README.rstrip().endswith("<!-- user-page -->")


def test_each_public_function_has_a_full_section() -> None:
    """Given the type stubs, when compared with the README, then each function has its section."""
    stub = (PYTHON / "pyrmathactivity" / "__init__.pyi").read_text(encoding="utf-8")
    names = [
        n
        for n in re.findall(r"^def (\w+)", stub, re.MULTILINE)
        if not n.endswith("_f32")
    ]
    assert len(names) > 20
    for name in names:
        match = re.search(
            rf"^### `{name}`\n(.*?)(?=^### |^## )", README, re.MULTILINE | re.DOTALL
        )
        assert match, name
        body = match.group(1)
        positions = [body.find(f"- **{label}:**") for label in FORM]
        assert all(p >= 0 for p in positions), (name, positions)
        assert positions == sorted(positions), name
        assert f"`{name}_f32`" in body, name


def test_readme_links_are_absolute_and_text_is_for_users() -> None:
    """Given the README, when read, then each link is https or in-page and no work text occurs."""
    links = re.findall(
        r"\]\(([^)]*)\)|^\[[^\]]+\]:\s*(\S+)|<([a-z]+:[^>]*)>", README, re.MULTILINE
    )
    assert links
    for groups in links:
        assert "".join(groups).startswith(("https://", "#")), groups
    for text in ("factory-progress", "dev-0", "owner", "path/to/", "ctypes", "pyo3"):
        assert text not in README
    assert "justanyone.com" in README
    assert "Copyright (c) 2026" in README


def test_pyproject_names_the_readme_and_urls() -> None:
    """Given pyproject.toml, when parsed, then it names the readme file and the URLs."""
    text = (PYTHON / "pyproject.toml").read_text(encoding="utf-8")
    assert '\nreadme = "README.md"\n' in text
    project = tomllib.loads(text)["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert {"Homepage", "Documentation", "Repository", "Issues", "Changelog"} <= set(
        project["urls"]
    )
    assert project["keywords"]
    assert any(
        c.startswith("Programming Language :: Python :: 3.")
        for c in project["classifiers"]
    )
    assert not any(c.startswith("License ::") for c in project["classifiers"])
    assert (
        project["urls"]["Repository"] == "https://github.com/ricemath/ricemath-activity"
    )
