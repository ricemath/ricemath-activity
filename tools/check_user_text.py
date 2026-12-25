#!/usr/bin/env python3
"""Fail when text that users read holds internal work names.

Checked text: README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/,
docs/guide/, docs/validation/, the citation fields of spec/*.yaml, and the
doc comments (//! and ///) of src/. Code blocks in Markdown are skipped.

Failures: `plan row` / `plan rows`; a task name (ACTIVITY- and three more
capital words joined by -); `Row ` or `task ` before an ACTIVITY- name.

Usage: python3 tools/check_user_text.py          (self-test, then the scan)
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

BAD = [
    (re.compile(r"\bplan rows?\b"), "`plan row` wording"),
    (re.compile(r"\bACTIVITY-[A-Z0-9]+(?:-[A-Z0-9]+){2,}"), "task name"),
    (re.compile(r"\b(?:Row|task) `?ACTIVITY-"), "task name after Row/task"),
]

# Work notes under docs/ that no page links to. Each entry: path, reason.
WORK_NOTES: list[tuple[str, str]] = []

CITATION_KEYS = re.compile(r"^\s*(?:-\s*)?(source|via|read|locator|note)\s*:")


def scan_line(line: str) -> list[str]:
    """Return the reasons for every bad pattern found in one line."""
    return [why for rx, why in BAD if rx.search(line)]


def rel_glob(pattern: str, *, recursive: bool = False) -> list[str]:
    """Return repository-relative paths that match a glob pattern."""
    matches = ROOT.rglob(pattern) if recursive else ROOT.glob(pattern)
    return [p.relative_to(ROOT).as_posix() for p in matches]


def markdown_files() -> list[str]:
    """List the Markdown and page files that users read."""
    names = ["README.md", "CHANGELOG.md"]
    names += rel_glob("*/README.md")
    names += rel_glob("docs/*.md")
    for folder in ("docs/pages", "docs/guide", "docs/validation"):
        names += rel_glob(f"{folder}/**/*", recursive=True)
    skipped = {w for w, _ in WORK_NOTES}
    out = []
    for name in sorted(set(names)):
        if name.startswith("cobol/") or Path(name).name == "PROVENANCE.md" or name in skipped:
            continue
        if (ROOT / name).is_file():
            out.append(name)
    return out


def scan_markdown(rel: str, text: str) -> list[tuple[str, int, str]]:
    """Scan Markdown text, skipping fenced code blocks."""
    problems = []
    fenced = False
    for no, line in enumerate(text.splitlines(), 1):
        if line.lstrip().startswith("```"):
            fenced = not fenced
            continue
        if not fenced:
            problems += [(rel, no, why) for why in scan_line(line)]
    return problems


def scan_spec(rel: str, text: str) -> list[tuple[str, int, str]]:
    """Scan only the citation fields of a spec file."""
    problems = []
    for no, line in enumerate(text.splitlines(), 1):
        if CITATION_KEYS.match(line):
            problems += [(rel, no, why) for why in scan_line(line)]
    return problems


def scan_src(rel: str, text: str) -> list[tuple[str, int, str]]:
    """Scan only the doc comments of a Rust source file."""
    problems = []
    for no, line in enumerate(text.splitlines(), 1):
        s = line.lstrip()
        if s.startswith(("//!", "///")):
            problems += [(rel, no, why) for why in scan_line(s)]
    return problems


def read(rel: str) -> str:
    """Read a repository file as UTF-8 text."""
    return (ROOT / rel).read_text(encoding="utf-8")


def run_scan() -> list[tuple[str, int, str]]:
    """Scan every checked file and return all problems."""
    problems: list[tuple[str, int, str]] = []
    for rel in markdown_files():
        problems += scan_markdown(rel, read(rel))
    for rel in rel_glob("spec/*.yaml"):
        problems += scan_spec(rel, read(rel))
    for rel in rel_glob("src/**/*.rs", recursive=True):
        problems += scan_src(rel, read(rel))
    return problems


def self_test() -> bool:
    """Check the patterns on known lines and on a planted file."""
    # Each case: (line, expected hit count). A COBOL name must pass.
    cases = [
        ("the plan row for this model", 1),
        ("the plan rows are listed", 1),
        ("see ACTIVITY-BINARY-DX-AND-STABILITY for details", 1),
        ("row `ACTIVITY-BINARY-DX-AND-STABILITY`", 1),
        ("Row ACTIVITY-VLE-X-Y", 1),
        ("task ACTIVITY-VLE-X-Y", 1),
        ("the names RM-ABC-OK are COBOL names", 0),
        ("The specification is in spec/binary_dx.yaml and the tests are in tests/binary_dx.rs.", 0),
    ]
    for line, want in cases:
        got = len(scan_line(line))
        if (got > 0) != (want > 0):
            print(f"self-test FAIL: {line!r} expected {want}, got {got}")
            return False
    # A planted file must fail on `plan row` and on a task name, and pass on a COBOL name.
    bad = scan_markdown("planted.md", "text\nplan row here\nACTIVITY-A-B-C\n")
    good = scan_markdown("planted.md", "RM-ABC-OK is a COBOL name\n")
    if len(bad) != 2 or good:
        print(f"self-test FAIL: planted markdown result {bad!r} {good!r}")
        return False
    print("self-test ok")
    return True


def main() -> int:
    """Run the self-test, then the scan of the repository."""
    if not self_test():
        return 1
    problems = run_scan()
    for rel, no, why in problems:
        print(f"{rel}:{no}: {why}")
    if problems:
        print(f"check_user_text: {len(problems)} problem(s)")
        return 1
    print("check_user_text: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
