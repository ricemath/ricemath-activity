# Copyright (c) 2026 Kevin J. Rice
"""The import of the package does not turn the global lock on in a free-threaded Python."""

import subprocess
import sys
import sysconfig
from pathlib import Path

from .gil_probe import compare

PROBE = Path(__file__).with_name("gil_probe.py")


def test_probe_in_fresh_process_keeps_lock_state() -> None:
    """Given a fresh process, when the package is imported, then the lock state is kept."""
    done = subprocess.run(
        [sys.executable, str(PROBE)], capture_output=True, text=True, check=True, timeout=30
    )
    before, after = (word == "True" for word in done.stdout.split())
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    assert compare(before, after, free)
    if free:
        assert before is False and after is False


def test_compare_rejects_wrong_pairs() -> None:
    """Given a wrong pair, when compared, then the answer is False."""
    assert compare(True, True, False)
    assert compare(False, False, True)
    assert not compare(False, True, False)
    assert not compare(True, False, False)
    assert not compare(True, True, True)
    assert not compare(False, True, True)
