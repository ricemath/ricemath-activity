"""Check .github/workflows/npm.yml: a tag publishes from environment npm, a manual run is a dry run.

Standard library only. Run it with python3 -I. Usage:
  python3 -I tools/check_npm_workflow.py FILE      check the workflow file; exit 0 when it passes
  python3 -I tools/check_npm_workflow.py --self-test
Each finding is printed as FILE:LINE: RULE: MESSAGE to standard error, and the exit code is 1.
"""

import re
import sys
from collections.abc import Callable
from dataclasses import dataclass, field
from pathlib import Path

Add = Callable[[int, str, str], None]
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


@dataclass
class Job:
    """One job of the jobs: section: its first line, its lines, its if: and its environment."""

    line: int
    lines: list[int] = field(default_factory=list)
    condition: str = ""
    environment: str = ""


def _read_job_line(job: Job, line: str) -> None:
    """Record the if: and environment: values of one line of a job."""
    match = re.match(r"^    if:\s*(.*?)\s*$", line)
    if match:
        job.condition = match[1]
    match = re.match(r"^    environment:\s*(.*?)\s*$", line)
    if match:
        job.environment = match[1]


def parse_jobs(lines: list[str]) -> dict[str, Job]:
    """Return the jobs of the jobs: section, with the if:, environment and line numbers."""
    jobs: dict[str, Job] = {}
    current: Job | None = None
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
        match = re.match(r"^  ([A-Za-z0-9_-]+):\s*$", line)
        if in_jobs and match:
            current = Job(line=number, lines=[number])
            jobs[match[1]] = current
            continue
        if current is None or not in_jobs:
            continue
        current.lines.append(number)
        _read_job_line(current, line)
    return jobs


def step_conditions(lines: list[str], number: int) -> list[str]:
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


def check_triggers(lines: list[str], add: Add) -> None:
    """Check the on: section: the push tag pattern and the workflow_dispatch trigger."""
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
                message = f"the push tag pattern must be ['{TAG_PATTERN}'], found {values}"
                add(number, "tag pattern", message)
    if not tag_found:
        add(1, "tag pattern", f"no push tag pattern; it must be ['{TAG_PATTERN}']")
    if not dispatch_found:
        add(1, "workflow_dispatch", "the workflow_dispatch trigger is missing")


def check_publish_lines(lines: list[str], add: Add) -> None:
    """Check every npm publish line that is not a dry run: its job and its conditions."""
    jobs = parse_jobs(lines)
    for number, line in enumerate(lines, 1):
        if line.lstrip().startswith("#") or not re.search(r"\bnpm publish\b", line):
            continue
        if "--dry-run" in line:
            continue
        job = next((j for j in jobs.values() if number in j.lines), None)
        if job is None:
            add(number, "workflow_dispatch", "npm publish without --dry-run is outside any job")
            continue
        conditions = [job.condition, *step_conditions(lines, number)]
        if not any(TAG_TEST in c for c in conditions):
            message = (
                "npm publish without --dry-run can run on workflow_dispatch: "
                f"the if: must require {TAG_TEST}"
            )
            add(number, "workflow_dispatch", message)
        if not any(TAG_PREFIX in c for c in conditions):
            message = "npm publish without --dry-run must require a tag that starts with npm-v"
            add(number, "tag pattern", message)
        if job.environment != "npm":
            message = "the job that publishes has no environment: npm (trusted publishing needs it)"
            add(job.line, "environment", message)


def check_pins(lines: list[str], add: Add) -> None:
    """Check that every uses: line names an action by a 40-character commit sha."""
    for number, line in enumerate(lines, 1):
        match = re.match(r"^\s*(?:- )?uses:\s*(\S+)", line)
        if match and not re.search(r"@[0-9a-f]{40}$", match[1]):
            add(number, "pin", f"action {match[1]} is not pinned by a 40-character sha")

def check(text: str, name: str) -> list[str]:
    """Return the list of findings for the workflow text."""
    findings: list[str] = []

    def add(number: int, rule: str, message: str) -> None:
        findings.append(f"{name}:{number}: {rule}: {message}")

    lines = text.split("\n")
    check_triggers(lines, add)
    check_publish_lines(lines, add)
    if not re.search(r"npm-v\$\{\w+\}", text) or "wasm/js/package.json" not in text:
        add(
            1,
            "tag/version check",
            "missing: the tag must be npm-v plus the version of wasm/js/package.json",
        )
    if DRY_RUN not in text:
        add(1, "workflow_dispatch", f"a manual run must run: {DRY_RUN}")
    check_pins(lines, add)
    return findings


def self_test() -> int:
    """Check that the good file passes and that each failure is reported with its rule and line."""
    good_findings = check(GOOD, "good.yml")
    if good_findings:
        for finding in good_findings:
            print(finding, file=sys.stderr)
        return 1
    cases = [
        ("publish on workflow_dispatch",
         GOOD.replace(
            "if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')",
            "if: always()",
        ),
         "workflow_dispatch"),
        ("publish job without environment",
         GOOD.replace("    environment: npm\n", ""),
         "environment"),
        ("tag pattern not npm-v*",
         GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"),
         "tag pattern"),
        ("no tag/version check",
         GOOD.replace('"npm-v${v}"', '"${v}"'),
         "tag/version check"),
        ("action not pinned by sha",
         GOOD.replace("actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2",
                      "actions/checkout@v4"),
         "pin"),
    ]
    for label, text, rule in cases:
        matching = [f for f in check(text, "case.yml") if f": {rule}: " in f]
        if not matching:
            print(f"self-test: {label}: no {rule} finding", file=sys.stderr)
            return 1
        if not any(re.match(r"^case\.yml:[1-9][0-9]*: ", f) for f in matching):
            print(f"self-test: {label}: no file and line in {matching}", file=sys.stderr)
            return 1
        print(f"self-test: {label}: {matching[0]}")
    print(f"self-test: {len(cases)} failure cases and 1 good file: OK")
    return 0


def main(argv: list[str]) -> int:
    """Check the file named in argv, or run the self-test."""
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
