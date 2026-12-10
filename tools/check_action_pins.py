"""Check the action pins of the GitHub workflow files without the network.

Two things fail the check:
- a workflow pins pypa/gh-action-pypi-publish to the commit that does not exist
  (aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b); the real v1.14.3 tag is 7245906f;
- a `uses: owner/repo@<sha>` line whose sha is not 40 lowercase hex characters.

Standard library only. Run with --self-test to check that the bad pin, a short
sha and a correct file are judged as expected.
"""

import pathlib
import re
import sys
import tempfile

WORKFLOWS = pathlib.Path(".github/workflows")
BAD_PYPI_PIN = "aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
GOOD_PYPI_PIN = "7245906fb61fa33a13554f9d5fb856fe61758086"
USES = re.compile(r"^\s*(?:-\s*)?uses\s*:\s*(\S+)")
REF = re.compile(r"^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[A-Za-z0-9_.-]+)*@(.+)$")
FULL_SHA = re.compile(r"^[0-9a-f]{40}$")


def problems(name: str, text: str) -> list[str]:
    """Return one message per bad line of a workflow text, naming the file and line."""
    found = []
    for number, line in enumerate(text.splitlines(), start=1):
        if BAD_PYPI_PIN in line:
            found.append(
                f"{name}:{number}: pypa/gh-action-pypi-publish is pinned to a commit "
                f"that does not exist; use {GOOD_PYPI_PIN} (v1.14.3)"
            )
            continue
        uses = USES.match(line)
        if not uses:
            continue
        ref = REF.match(uses.group(1))
        if ref and not FULL_SHA.match(ref.group(1)):
            found.append(
                f"{name}:{number}: action ref {ref.group(1)!r} is not a 40 lowercase hex sha"
            )
    return found


def check_folder(folder: pathlib.Path) -> list[str]:
    """Return the problems of every .yml file of a folder."""
    found = []
    for path in sorted(folder.glob("*.yml")):
        found.extend(problems(str(path), path.read_text(encoding="utf-8")))
    return found


def self_test() -> None:
    """Check that the bad pin, a short sha and a correct file are judged as expected."""
    bad = f"      - uses: pypa/gh-action-pypi-publish@{BAD_PYPI_PIN} # v1.14.3\n"
    short = "      - uses: actions/checkout@34e114876b0b11c390a56381ad16ebd13914f8d\n"
    good = (
        "      - uses: actions/checkout@34e114876b0b11c390a56381ad16ebd13914f8d5 # v4\n"
        f"      - uses: pypa/gh-action-pypi-publish@{GOOD_PYPI_PIN} # v1.14.3\n"
    )
    cases = {"bad.yml": (bad, 1), "short.yml": (short, 1), "good.yml": (good, 0)}
    with tempfile.TemporaryDirectory() as folder:
        for name, (text, _count) in cases.items():
            pathlib.Path(folder, name).write_text(text, encoding="utf-8")
        for name, (_text, count) in cases.items():
            text = pathlib.Path(folder, name).read_text(encoding="utf-8")
            found = problems(name, text)
            if len(found) != count:
                msg = f"self-test: {name} gave {len(found)} problems, expected {count}"
                raise SystemExit(msg)
            if count and not found[0].startswith(f"{name}:1:"):
                msg = f"self-test: {name} does not name line 1: {found[0]}"
                raise SystemExit(msg)
    print("check_action_pins self-test: ok")


def main() -> int:
    """Run the self-test with --self-test, otherwise check the workflow folder."""
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        return 0
    if sys.argv[1:]:
        msg = "usage: check_action_pins.py [--self-test]"
        raise SystemExit(msg)
    found = check_folder(WORKFLOWS) if WORKFLOWS.is_dir() else []
    for message in found:
        print(f"gate: ERROR: {message}", file=sys.stderr)
    if found:
        return 1
    print("action pins: every workflow action is pinned by a 40 hex commit sha")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
