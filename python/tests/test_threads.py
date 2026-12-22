# Copyright (c) 2026 Kevin J. Rice
"""Compare concurrent native calls with serial calls over every replay row."""

import struct
from concurrent.futures import ThreadPoolExecutor
from time import monotonic

import pyrmathactivity as activity

from .test_replay import FUNCTIONS, ReplayRow, arguments_for, read_results


def outcome(row: ReplayRow) -> tuple:
    """Capture result and output bits, or the native exception identity and details."""
    name, arguments = arguments_for(row)
    function = getattr(activity, name + ("_f32" if row.precision == "f32" else ""))
    try:
        result = function(**arguments) if isinstance(arguments, dict) else function(*arguments)
    except activity.ActivityError as error:
        return type(error), error.status, error.name
    values = result if isinstance(result, tuple) else (result,)
    if isinstance(arguments, dict):
        for key in ("out", "x" if name == "dew_pressure" else "y"):
            values += tuple(arguments.get(key, ()))
    return tuple(struct.pack(">d", float(value)) for value in values)


def test_threads_equal_serial_bits() -> None:
    """Given eight threads, when every row runs four times, then serial bits agree in 20 s."""
    started = monotonic()
    rows, end = read_results()
    assert len(rows) == end
    assert {(row.precision, row.number) for row in rows} == {
        (precision, number) for precision in ("f64", "f32") for number in range(len(FUNCTIONS))
    }
    serial = [outcome(row) for row in rows]
    # The C library has no state; each call makes its own detail struct.
    # ctypes releases the Python lock during CDLL calls; callbacks reacquire it.
    with ThreadPoolExecutor(max_workers=8) as executor:
        concurrent = list(executor.map(outcome, rows * 4))
    assert concurrent == serial * 4
    assert monotonic() - started < 20


def test_electrolyte_threads_equal_serial_bits() -> None:
    """Given concurrent electrolyte calls, when both types run, then serial bits agree."""
    from .test_electrolyte import reference_rows

    calls = [
        (name + suffix, args)
        for name, args, _ in reference_rows()
        for suffix in ("", "_f32")
    ]

    def run(call: tuple[str, list[float]]) -> bytes:
        name, args = call
        return struct.pack(">d", getattr(activity, name)(*args))

    serial = [run(call) for call in calls]
    with ThreadPoolExecutor(max_workers=8) as executor:
        assert list(executor.map(run, calls * 4)) == serial * 4
