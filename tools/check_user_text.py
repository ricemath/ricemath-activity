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
    hits = []
    for rx, why in BAD:
        if rx.search(line):
            hits.append(why)
    return hits


def markdown_files():
    names = ["README.md", "CHANGELOG.md"]
    names += [os.path.relpath(p, ROOT) for p in glob.glob(os.path.join(ROOT, "*", "README.md"))]
    names += [os.path.relpath(p, ROOT) for p in glob.glob(os.path.join(ROOT, "docs", "*.md"))]
    for d in ["docs/pages", "docs/guide", "docs/validation"]:
        for p in glob.glob(os.path.join(ROOT, d, "**", "*"), recursive=True):
            if os.path.isfile(p):
                names.append(os.path.relpath(p, ROOT))
    out = []
    for n in sorted(set(names)):
        if n.startswith("cobol/") or os.path.basename(n) == "PROVENANCE.md":
            continue
        if n in {w for w, _ in WORK_NOTES}:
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
        if fenced:
            continue
        for why in scan_line(line):
            problems.append((rel, no, why))
    return problems


def scan_spec(rel, text):
    problems = []
    for no, line in enumerate(text.splitlines(), 1):
        if not CITATION_KEYS.match(line):
            continue
        for why in scan_line(line):
            problems.append((rel, no, why))
    return problems


def scan_src(rel, text):
    problems = []
    for no, line in enumerate(text.splitlines(), 1):
        s = line.lstrip()
        if not (s.startswith("//!") or s.startswith("///")):
            continue
        for why in scan_line(s):
            problems.append((rel, no, why))
    return problems


def run_scan():
    problems = []
    for rel in markdown_files():
        with open(os.path.join(ROOT, rel), encoding="utf-8") as f:
            problems += scan_markdown(rel, f.read())
    for p in sorted(glob.glob(os.path.join(ROOT, "spec", "*.yaml"))):
        rel = os.path.relpath(p, ROOT)
        with open(p, encoding="utf-8") as f:
            problems += scan_spec(rel, f.read())
    for p in sorted(glob.glob(os.path.join(ROOT, "src", "**", "*.rs"), recursive=True)):
        rel = os.path.relpath(p, ROOT)
        with open(p, encoding="utf-8") as f:
            problems += scan_src(rel, f.read())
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
            print("self-test FAIL: %r expected %d, got %d" % (line, want, got))
            return False
    # A planted file must fail on `plan row` and on a task name, and pass on a COBOL name.
    bad = scan_markdown("planted.md", "text\nplan row here\nACTIVITY-A-B-C\n")
    good = scan_markdown("planted.md", "RM-ABC-OK is a COBOL name\n")
    if len(bad) != 2 or good:
        print("self-test FAIL: planted markdown result %r %r" % (bad, good))
        return False
    print("self-test ok")
    return True


def main():
    if not self_test():
        return 1
    problems = run_scan()
    for rel, no, why in problems:
        print("%s:%d: %s" % (rel, no, why))
    if problems:
        print("check_user_text: %d problem(s)" % len(problems))
        return 1
    print("check_user_text: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
