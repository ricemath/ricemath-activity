# Copyright (c) 2026 Kevin J. Rice
"""Given core calls, verify the remaining Python models and VLE callbacks."""

import inspect
import os
import struct
from itertools import groupby, islice
from operator import itemgetter
from pathlib import Path

import pytest
import ricemath_activity as activity

RESULTS = Path(os.environ.get("RICEMATH_ACTIVITY_RESULTS", "target/python/fixture_results.tsv"))


def equal(actual: object, expected: object) -> None:
    """Report a mismatched result."""
    if actual != expected:
        pytest.fail(f"{actual!r} != {expected!r}")


def decode(text: str) -> list[float]:
    """Read hex bits emitted by the Rust core reference runner."""
    return [struct.unpack(">d", bytes.fromhex(h))[0] for h in text.split(",")]


NAMES = {
    4: "wilson_ln_gamma",
    5: "wilson_gibbs_excess",
    8: "uniquac_ln_gamma",
    9: "uniquac_gibbs_excess",
    14: "unifac_ln_gamma",
    15: "unifac_gibbs_excess",
    16: "unifac_dortmund_ln_gamma",
    17: "unifac_dortmund_gibbs_excess",
    26: "uniquac_ln_gamma_dn",
    27: "bubble_pressure",
    28: "dew_pressure",
}
ROWS = {
    tuple(row[p] for p in (1, 2, 4)): row
    for row in (line.split("\t") for line in RESULTS.read_text().splitlines())
    if row[0] == "R" and row[6] == "0" and int(row[2]) in NAMES
}
CASES = [
    row
    for _, group in groupby(sorted(ROWS.values(), key=itemgetter(1, 2)), key=itemgetter(1, 2))
    for row in islice(group, 2)
]


def ideal(_x: list[float], out: list[float]) -> None:
    """Supply the ideal activity callback used by the Rust reference run."""
    out[:] = [0.0] * len(out)


def arguments_for(row: list[str]) -> tuple[str, dict]:
    """Given two inputs per width, then all returned and output bits equal Rust."""
    _, precision, number, _, wire, bits, _, _ = row
    name, values = NAMES[int(number)], iter(decode(wire))

    def array() -> list[float]:
        return [next(values) for _ in range(int(next(values)))]

    def table() -> activity.Interaction:
        return activity.Interaction(int(next(values)), *(array() for _ in range(4)))

    arguments = {}
    if name.startswith("unifac"):
        n, m = int(next(values)), int(next(values))
        r, q, main, nu = (array() for _ in range(4))
        arguments.update(
            groups=activity.Groups(n, m, r, q, [int(v) for v in main], nu), psi=table()
        )
        work = activity.unifac_work_len(n, len(r))
    elif name.startswith("uniquac"):
        arguments.update(r=array(), q=array(), tau=table())
        n, work = arguments["tau"].n, len(arguments["r"])
    elif name.startswith("wilson"):
        arguments["lambda_"] = table()
        n = work = arguments["lambda_"].n
    else:
        arguments.update(psat=array())
        composition = array()
        n = work = len(composition)
        next(values)  # callback slot in the Rust wire
        arguments.update(ln_gamma=ideal, **{"y" if name == "dew_pressure" else "x": composition})
    if "pressure" not in name:
        arguments.update(t=next(values), x=list(values))
    signature = inspect.signature(getattr(activity, name))
    for p in signature.parameters:
        if p not in arguments:
            length = work if p == "work" else n * n if name.endswith("_dn") else n
            arguments[p] = [0.0] * length
    return name, arguments


@pytest.mark.parametrize("row", CASES)
def test_core_bits(row: list[str]) -> None:
    """Given core inputs, then all returned and mutable output bits match."""
    _, precision, _, _, _, bits, _, _ = row
    name, arguments = arguments_for(row)
    function = getattr(activity, name + ("_f32" if precision == "f32" else ""))
    result = function(**arguments)
    actual = result if isinstance(result, tuple) else (result,)
    if "pressure" in name:
        actual += tuple(arguments["x" if name == "dew_pressure" else "y"])
    # Hex bits come from one Rust core run; f32 is compared through struct.pack("<f", v).
    fmt = "<f" if precision == "f32" else "<d"
    equal([struct.pack(fmt, v) for v in actual], [struct.pack(fmt, v) for v in decode(bits)])
    if "out" in arguments:
        equal(tuple(arguments["out"]), actual)


def test_coverage_and_work_len() -> None:
    """Given the reference run, then each function has two inputs in both widths."""
    equal(len(CASES), (len(NAMES) - 2) * 4)
    for n, g in ((2, 3), (4, 5)):
        equal(activity.unifac_work_len_f32(n, g), activity.unifac_work_len(n, g))


@pytest.mark.parametrize("name", ["bubble_pressure", "dew_pressure"])
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_callback_exception(name: str, suffix: str) -> None:
    """Given a failing callback, then the exact Python exception survives C."""
    error = ValueError("callback failure")

    def fail(_x: list[float], _out: list[float]) -> None:
        raise error

    args = ([10.0, 20.0], [0.3, 0.7], fail)
    args += ([0.0, 0.0],) * (2 if name == "dew_pressure" else 1)
    with pytest.raises(ValueError, match="callback failure") as caught:
        getattr(activity, name + suffix)(*args)
    equal(caught.value is error, expected=True)
