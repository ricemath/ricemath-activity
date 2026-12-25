# Copyright (c) 2026 Kevin J. Rice
"""Run the replay rows in four threads, and check that the import keeps the GIL state."""

import asyncio
import sys
from concurrent.futures import ThreadPoolExecutor

from .test_replay import read_results
from .test_threads import outcome


def test_four_threads_equal_one_thread_bits() -> None:
    """Given the replay rows, when four threads run them, then each result has the serial bits."""
    rows, end = read_results()
    assert len(rows) == end
    serial = [outcome(row) for row in rows]
    with ThreadPoolExecutor(max_workers=4) as executor:
        runs = [list(executor.map(outcome, rows)) for _ in range(4)]
    assert all(run == serial for run in runs)


async def gil_import_exit_code() -> tuple[int | None, bytes]:
    """Import the package in a new interpreter; exit 1 if the import turns the GIL on."""
    code = (
        "import sys\n"
        "check = getattr(sys, '_is_gil_enabled', None)\n"
        "before = check() if check else None\n"
        "import pyrmathactivity\n"
        "after = check() if check else None\n"
        "sys.exit(0 if before is not False or after is False else 1)\n"
    )
    process = await asyncio.create_subprocess_exec(
        sys.executable, "-c", code, stderr=asyncio.subprocess.PIPE
    )
    _, stderr = await asyncio.wait_for(process.communicate(), timeout=30)
    return process.returncode, stderr


def test_import_keeps_the_gil_state() -> None:
    """Given sys._is_gil_enabled is False, when the package imports, then it stays False."""
    code, stderr = asyncio.run(gil_import_exit_code())
    assert code == 0, stderr.decode()
