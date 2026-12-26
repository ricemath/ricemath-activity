"""Check the vendored ricemath-core copy against its SNAPSHOT file.

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test (works on copies below target/)

Each `file <sha256> <path>` line of SNAPSHOT must match a regular file. A missing, extra,
changed or linked file is an error that names the file.
"""

import hashlib
import shutil
import sys
from pathlib import Path

DEFAULT = "vendor/generated/num-core"


def read_listed(folder: str | Path) -> dict[str, str]:
    """Return the path to digest map of the SNAPSHOT file."""
    listed = {}
    text = (Path(folder) / "SNAPSHOT").read_text(encoding="utf-8")
    for line in text.splitlines():
        parts = line.split(" ", 2)
        if len(parts) == 3 and parts[0] == "file":
            listed[parts[2]] = parts[1]
    return listed


def check_listed(folder: str | Path, listed: dict[str, str]) -> list[str]:
    """Check each listed file."""
    errors = []
    for rel, digest in sorted(listed.items()):
        path = Path(folder) / rel
        if path.is_symlink():
            errors.append(f"{rel}: is a link")
        elif not path.is_file():
            errors.append(f"{rel}: missing")
        elif hashlib.sha256(path.read_bytes()).hexdigest() != digest:
            errors.append(f"{rel}: changed")
    return errors


def check_extra(folder: str | Path, listed: dict[str, str]) -> list[str]:
    """Find files that SNAPSHOT does not list."""
    errors = []
    root = Path(folder)
    for path in sorted(root.rglob("*")):
        rel = path.relative_to(root).as_posix()
        if rel in listed or rel == "SNAPSHOT":
            continue
        if path.is_symlink():
            errors.append(f"{rel}: is a link")
        elif path.is_file():
            errors.append(f"{rel}: extra")
    return errors


def check(folder: str | Path) -> list[str]:
    """Return the errors of a folder."""
    try:
        listed = read_listed(folder)
    except OSError as e:
        return [f"SNAPSHOT: {e}"]
    return check_listed(folder, listed) + check_extra(folder, listed)


def mutate_changed(d: str | Path) -> None:
    """Change one byte."""
    with (d / "src/lib.rs").open("ab") as f:
        f.write(b"x")


def mutate_missing(d: str | Path) -> None:
    """Remove one file."""
    (d / "NOTICE").unlink()


def mutate_extra(d: str | Path) -> None:
    """Add one file."""
    (d / "extra.txt").write_text("x", encoding="utf-8")


def mutate_linked(d: str | Path) -> None:
    """Replace one file by a link."""
    (d / "NOTICE").unlink()
    (d / "NOTICE").symlink_to("README.md")


CASES = {
    "changed": (mutate_changed, "src/lib.rs"),
    "missing": (mutate_missing, "NOTICE"),
    "extra": (mutate_extra, "extra.txt"),
    "linked": (mutate_linked, "NOTICE"),
}


def self_test() -> int:
    """Run the checker on mutated copies."""
    base = Path("target") / "check_core_snapshot_selftest"
    shutil.rmtree(base, ignore_errors=True)
    if check(DEFAULT):
        print("self-test: the real folder is not clean", file=sys.stderr)
        return 1
    for case, (mutate, name) in CASES.items():
        d = base / case
        shutil.copytree(DEFAULT, d)
        mutate(d)
        errs = check(d)
        if not any(e.startswith(name + ":") for e in errs):
            print(f"self-test: case {case} not found: {errs}", file=sys.stderr)
            return 1
    shutil.rmtree(base, ignore_errors=True)
    print("check_core_snapshot self-test ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the command line."""
    if argv[1:] == ["--self-test"]:
        return self_test()
    errors = check(argv[1] if len(argv) > 1 else DEFAULT)
    for e in errors:
        print(f"check_core_snapshot: {e}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
