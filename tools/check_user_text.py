#!/usr/bin/env python3
"""Fail when text that users read holds internal work names.

Checked text: README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/,
docs/guide/, docs/validation/, the citation fields of spec/*.yaml, and the
doc comments (//! and ///) of src/. Code blocks in Markdown are skipped.

Failures: `plan row` / `plan rows`; a task name (ACTIVITY- and three more
capital words joined by -); `Row ` or `task ` before an ACTIVITY- name.

Usage: python3 tools/check_user_text.py          (self-test, then the scan)
"""
import glob
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

BAD = [
    (re.compile(r"\bplan rows?\b"), "`plan row` wording"),
    (re.compile(r"\bACTIVITY-[A-Z0-9]+(?:-[A-Z0-9]+){2,}"), "task name"),
    (re.compile(r"\b(?:Row|task) `?ACTIVITY-"), "task name after Row/task"),
]

# Work notes under docs/ that no page links to. Each entry: path, reason.
WORK_NOTES = []

CITATION_KEYS = re.compile(r"^\s*(?:-\s*)?(source|via|read|locator|note)\s*:")


def scan_line(line):
    return [why for rx, why in BAD if rx.search(line)]


def rel_glob(pattern, recursive=False):
    return [os.path.relpath(p, ROOT) for p in glob.glob(os.path.join(ROOT, pattern), recursive=recursive)]


def markdown_files():
    names = ["README.md", "CHANGELOG.md"]
    names += rel_glob(os.path.join("*", "README.md"))
    names += rel_glob(os.path.join("docs", "*.md"))
    for d in ("docs/pages", "docs/guide", "docs/validation"):
        names += rel_glob(os.path.join(d, "**", "*"), recursive=True)
    skipped = {w for w, _ in WORK_NOTES}
    out = []
    for n in sorted(set(names)):
        if n.startswith("cobol/") or os.path.basename(n) == "PROVENANCE.md" or n in skipped:
            continue
        if os.path.isfile(os.path.join(ROOT, n)):
            out.append(n)
    return out


def scan_markdown(rel, text):
    problems = []
    fenced = False
    for no, line in enumerate(text.splitlines(), 1):
        if line.lstrip().startswith("```"):
            fenced = not fenced
            continue
        if not fenced:
            problems += [(rel, no, why) for why in scan_line(line)]
    return problems


def scan_spec(rel, text):
    problems = []
    for no, line in enumerate(text.splitlines(), 1):
        if CITATION_KEYS.match(line):
            problems += [(rel, no, why) for why in scan_line(line)]
    return problems


def scan_src(rel, text):
    problems = []
    for no, line in enumerate(text.splitlines(), 1):
        s = line.lstrip()
        if s.startswith(("//!", "///")):
            problems += [(rel, no, why) for why in scan_line(s)]
    return problems


def read(rel):
    with open(os.path.join(ROOT, rel), encoding="utf-8") as f:
        return f.read()


def run_scan():
    problems = []
    for rel in markdown_files():
        problems += scan_markdown(rel, read(rel))
    for rel in rel_glob(os.path.join("spec", "*.yaml")):
        problems += scan_spec(rel, read(rel))
    for rel in rel_glob(os.path.join("src", "**", "*.rs"), recursive=True):
        problems += scan_src(rel, read(rel))
    return problems


def self_test():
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


def main():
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
