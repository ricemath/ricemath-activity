#!/usr/bin/env python3
"""Check the vendored ricemath-core copy against its SNAPSHOT file.

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test (works on copies below target/)

Each `file <sha256> <path>` line of SNAPSHOT must match a regular file. A missing, extra,
changed or linked file is an error that names the file.
"""
import hashlib
import os
import shutil
import sys

DEFAULT = "vendor/generated/num-core"


def check(folder):
    errors = []
    listed = {}
    try:
        with open(os.path.join(folder, "SNAPSHOT"), encoding="utf-8") as f:
            for line in f:
                parts = line.rstrip("\n").split(" ", 2)
                if len(parts) == 3 and parts[0] == "file":
                    listed[parts[2]] = parts[1]
    except OSError as e:
        return [f"SNAPSHOT: {e}"]
    for rel, digest in sorted(listed.items()):
        path = os.path.join(folder, rel)
        if os.path.islink(path):
            errors.append(f"{rel}: is a link")
        elif not os.path.isfile(path):
            errors.append(f"{rel}: missing")
        else:
            with open(path, "rb") as f:
                if hashlib.sha256(f.read()).hexdigest() != digest:
                    errors.append(f"{rel}: changed")
    for root, dirs, files in os.walk(folder):
        for name in dirs + files:
            path = os.path.join(root, name)
            rel = os.path.relpath(path, folder).replace(os.sep, "/")
            if os.path.islink(path):
                if rel not in listed:
                    errors.append(f"{rel}: is a link")
            elif os.path.isfile(path) and rel != "SNAPSHOT" and rel not in listed:
                errors.append(f"{rel}: extra")
    return errors


def self_test():
    base = os.path.join("target", "check_core_snapshot_selftest")
    shutil.rmtree(base, ignore_errors=True)
    cases = {
        "changed": lambda d: open(os.path.join(d, "src/lib.rs"), "ab").write(b"x"),
        "missing": lambda d: os.unlink(os.path.join(d, "NOTICE")),
        "extra": lambda d: open(os.path.join(d, "extra.txt"), "w").write("x"),
        "linked": lambda d: (os.unlink(os.path.join(d, "NOTICE")),
                             os.symlink("README.md", os.path.join(d, "NOTICE"))),
    }
    names = {"changed": "src/lib.rs", "missing": "NOTICE", "extra": "extra.txt", "linked": "NOTICE"}
    if check(DEFAULT):
        print("self-test: the real folder is not clean", file=sys.stderr)
        return 1
    for case, mutate in cases.items():
        d = os.path.join(base, case)
        shutil.copytree(DEFAULT, d)
        mutate(d)
        errs = check(d)
        if not any(e.startswith(names[case] + ":") for e in errs):
            print(f"self-test: case {case} not found: {errs}", file=sys.stderr)
            return 1
    shutil.rmtree(base, ignore_errors=True)
    print("check_core_snapshot self-test ok")
    return 0


def main(argv):
    if argv[1:] == ["--self-test"]:
        return self_test()
    folder = argv[1] if len(argv) > 1 else DEFAULT
    errors = check(folder)
    for e in errors:
        print(f"check_core_snapshot: {e}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
