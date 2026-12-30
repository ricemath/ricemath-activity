# Copyright (c) 2026 Kevin J. Rice
"""Print the state of the GIL before and after the import of the package.

Run in a fresh process: `python3 -I python/tests/gil_probe.py`. The output is two words, True or False.
"""

import sys


def gil_state() -> bool:
    """Return True when the global lock is on (a Python without the call has the lock)."""
    check = getattr(sys, "_is_gil_enabled", None)
    return True if check is None else bool(check())


def compare(before: bool, after: bool, free_threaded: bool) -> bool:
    """Return True when the import left the lock as it was; a free-threaded Python needs both False."""
    if free_threaded:
        return before is False and after is False
    return before == after


def main() -> None:
    """Read the lock before and after the import, and print both."""
    before = gil_state()
    __import__("pyrmathactivity")
    print(before, gil_state())


if __name__ == "__main__":
    main()
