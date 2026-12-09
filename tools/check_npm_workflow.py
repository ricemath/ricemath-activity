#!/usr/bin/env python3
"""Check .github/workflows/npm.yml: a tag publishes from environment npm, a manual run is a dry run.

Standard library only. Usage:
  check_npm_workflow.py FILE      check the workflow file; exit 0 when it passes
  check_npm_workflow.py --self-test
Each finding is printed as FILE:LINE: RULE: MESSAGE, and the exit code is 1.
"""

import re
import sys
from pathlib import Path

TAG_PATTERN = "npm-v*"
TAG_TEST = "github.ref_type == 'tag'"
TAG_PREFIX = "startsWith(github.ref_name, 'npm-v')"
DRY_RUN = "npm publish --dry-run --access public"

GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: The tag is npm-v plus the package version
        if: github.ref_type == 'tag'
        env:
          TAG: ${{ github.ref_name }}
        run: |
          v="$(node -p "require('./wasm/js/package.json').version")"
          test "${TAG}" = "npm-v${v}"
      - name: Manual run is a dry run
        if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
        working-directory: wasm/js
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: The tag is npm-v plus the package version
        env:
          TAG: ${{ github.ref_name }}
        run: |
          v="$(node -p "require('./wasm/js/package.json').version")"
          test "${TAG}" = "npm-v${v}"
      - name: Publish with provenance
        run: npm publish --provenance --access public
        working-directory: wasm/js
"""


def parse_jobs(lines):
    """Return {job name: {"line", "if", "environment", "lines"}} for the jobs: section."""
    jobs = {}
    current = None
    in_jobs = False
    for number, line in enumerate(lines, 1):
        if not line.strip() or line.startswith("#"):
            continue
        if re.match(r"^jobs:\s*$", line):
            in_jobs = True
            continue
        if not line.startswith(" "):
            in_jobs = False
            current = None
            continue
        if not in_jobs:
            continue
        match = re.match(r"^  ([A-Za-z0-9_-]+):\s*$", line)
        if match:
            current = match[1]
            jobs[current] = {"line": number, "if": "", "environment": "", "lines": []}
            continue
        if current is None:
            continue
        jobs[current]["lines"].append(number)
        match = re.match(r"^    if:\s*(.*?)\s*$", line)
        if match:
            jobs[current]["if"] = match[1]
        match = re.match(r"^    environment:\s*(.*?)\s*$", line)
        if match:
            jobs[current]["environment"] = match[1]
    return jobs


def step_conditions(lines, number):
    """Return the if: values of the step that holds line number (lines are 1-based)."""
    start = number
    while start > 1 and not re.match(r"^\s*- ", lines[start - 1]):
        start -= 1
    conditions = []
    for line in lines[start - 1 : number]:
        match = re.match(r"^\s*(?:- )?if:\s*(.*?)\s*$", line)
        if match:
            conditions.append(match[1])
    return conditions


def check(text, name):
    """Return the list of findings for the workflow text."""
    findings = []
    lines = text.split("\n")

    def add(number, rule, message):
        findings.append(f"{name}:{number}: {rule}: {message}")

    # The trigger section: the tag pattern and the manual trigger.
    in_on = False
    tag_found = False
    dispatch_found = False
    for number, line in enumerate(lines, 1):
        if line.startswith("on:"):
            in_on = True
            continue
        if line and not line.startswith((" ", "#")):
            in_on = False
        if not in_on:
            continue
        if re.match(r"^  workflow_dispatch:", line):
            dispatch_found = True
        if re.match(r"^\s+tags:", line):
            tag_found = True
            match = re.search(r"\[(.*)\]", line)
            values = [v.strip().strip("'\"") for v in match[1].split(",")] if match else []
            if values != [TAG_PATTERN]:
                add(number, "tag pattern", f"the push tag pattern must be ['{TAG_PATTERN}'], found {values}")
    if not tag_found:
        add(1, "tag pattern", f"no push tag pattern; it must be ['{TAG_PATTERN}']")
    if not dispatch_found:
        add(1, "workflow_dispatch", "the workflow_dispatch trigger is missing")

    jobs = parse_jobs(lines)
    for number, line in enumerate(lines, 1):
        if line.lstrip().startswith("#") or not re.search(r"\bnpm publish\b", line):
            continue
        if "--dry-run" in line:
            continue
        job = next((j for j in jobs.values() if number in j["lines"]), None)
        if job is None:
            add(number, "workflow_dispatch", "npm publish without --dry-run is outside any job")
            continue
        conditions = [job["if"]] + step_conditions(lines, number)
        if not any(TAG_TEST in c for c in conditions):
            add(number, "workflow_dispatch",
                f"npm publish without --dry-run can run on workflow_dispatch: the if: must require {TAG_TEST}")
        if not any(TAG_PREFIX in c for c in conditions):
            add(number, "tag pattern", "npm publish without --dry-run must require a tag that starts with npm-v")
        if job["environment"] != "npm":
            add(job["line"], "environment",
                "the job that publishes has no environment: npm (trusted publishing needs it)")

    if not re.search(r"npm-v\$\{\w+\}", text) or "wasm/js/package.json" not in text:
        add(1, "tag/version check",
            "missing: the tag must be npm-v plus the version of wasm/js/package.json")
    if DRY_RUN not in text:
        add(1, "workflow_dispatch", f"a manual run must run: {DRY_RUN}")

    for number, line in enumerate(lines, 1):
        match = re.match(r"^\s*(?:- )?uses:\s*(\S+)", line)
        if match and not re.search(r"@[0-9a-f]{40}$", match[1]):
            add(number, "pin", f"action {match[1]} is not pinned by a 40-character sha")
    return findings


def line_of(text, needle):
    """Return the 1-based number of the first line that contains needle."""
    for number, line in enumerate(text.split("\n"), 1):
        if needle in line:
            return number
    raise AssertionError(f"self-test: {needle!r} is not in the text")


def self_test():
    """Check the good file passes and each failure is reported with its rule and line."""
    if check(GOOD, "good.yml"):
        print("self-test: the good file reports findings:", file=sys.stderr)
        for finding in check(GOOD, "good.yml"):
            print(finding, file=sys.stderr)
        return 1
    cases = [
        ("publish on workflow_dispatch",
         GOOD.replace("if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')", "if: always()"),
         "workflow_dispatch", "npm publish --provenance"),
        ("publish job without environment",
         GOOD.replace("    environment: npm\n", ""),
         "environment", "npm publish --provenance"),
        ("tag pattern not npm-v*",
         GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"),
         "tag pattern", "tags:"),
        ("no tag/version check",
         GOOD.replace('"npm-v${v}"', '"${v}"'),
         "tag/version check", "tags:"),
        ("action not pinned by sha",
         GOOD.replace("actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2",
                      "actions/checkout@v4"),
         "pin", "uses: actions/checkout@v4"),
    ]
    for label, text, rule, needle in cases:
        findings = check(text, "case.yml")
        matching = [f for f in findings if f": {rule}: " in f]
        if not matching:
            print(f"self-test: {label}: no {rule} finding; got {findings}", file=sys.stderr)
            return 1
        if not any(re.match(r"^case\.yml:[1-9][0-9]*: ", f) for f in matching):
            print(f"self-test: {label}: no file and line in {matching}", file=sys.stderr)
            return 1
        if needle not in text:
            print(f"self-test: {label}: the needle {needle!r} is missing", file=sys.stderr)
            return 1
        print(f"self-test: {label}: {matching[0]}")
    print(f"self-test: {len(cases)} failure cases and 1 good file: OK")
    return 0


def main(argv):
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    findings = check(Path(argv[0]).read_text(encoding="utf-8"), argv[0])
    for finding in findings:
        print(finding, file=sys.stderr)
    if findings:
        return 1
    print(f"npm workflow: {argv[0]} passes")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
