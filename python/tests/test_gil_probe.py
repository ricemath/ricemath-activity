# Copyright (c) 2026 Kevin J. Rice
"""The import of the package does not turn the global lock on in a free-threaded Python."""

import asyncio
import sys
import sysconfig
from pathlib import Path

from .gil_probe import compare

PROBE = Path(__file__).with_name("gil_probe.py")


async def run_probe() -> str:
    """Run the probe in a fresh process with a bounded wait."""
    process = await asyncio.create_subprocess_exec(
        sys.executable,
        str(PROBE),
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.PIPE,
    )
    stdout, stderr = await asyncio.wait_for(process.communicate(), timeout=30)
    assert process.returncode == 0, stderr.decode()
    return stdout.decode()


def test_probe_in_fresh_process_keeps_lock_state() -> None:
    """Given a fresh process, when the package is imported, then the lock state is kept."""
    before, after = (word == "True" for word in asyncio.run(run_probe()).split())
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    assert compare(before=before, after=after, free_threaded=free)
    if free:
        assert not before
        assert not after


def test_compare_rejects_wrong_pairs() -> None:
    """Given a wrong pair, when compared, then the answer is False."""
    assert compare(before=True, after=True, free_threaded=False)
    assert compare(before=False, after=False, free_threaded=True)
    assert not compare(before=False, after=True, free_threaded=False)
    assert not compare(before=True, after=False, free_threaded=False)
    assert not compare(before=True, after=True, free_threaded=True)
    assert not compare(before=False, after=True, free_threaded=True)
