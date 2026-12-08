#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given native Rust calls, compare binding bits, signatures, and error details."""

import ast
import asyncio
import inspect
import os
import struct
import sys
from itertools import groupby, islice
from operator import itemgetter
from pathlib import Path

import pyrmathactivity as activity
import pytest
from pyrmathactivity import _functions, _native

ROOT = Path(__file__).resolve().parents[2]
NAMES = [
    n.removeprefix("rm_activity_") for n, _, _ in _native.PROTOTYPES[3:] if not n.endswith("_f32")
]
INPUTS_PER_FUNCTION = 2


def equal(actual: object, expected: object) -> None:
    """Report comparisons without conflicting pytest and security assertion rules."""
    if actual != expected:
        pytest.fail(f"{actual!r} != {expected!r}")


def decode(text: str) -> list[float]:
    """Decode hexadecimal bits from one Rust core run; no hand-written reference values."""
    return (
        [] if text == "-" else [struct.unpack(">d", bytes.fromhex(h))[0] for h in text.split(",")]
    )


RESULTS = Path(
    os.environ.get("RICEMATH_ACTIVITY_RESULTS", ROOT / "target/python/fixture_results.tsv"),
)
ROWS = {
    tuple(row[p] for p in (1, 2, 4)): row
    for row in (line.split("\t") for line in RESULTS.read_text().splitlines())
    if row[0] == "R"
    and row[6] == "0"
    and int(row[2]) < len(NAMES)
    and NAMES[int(row[2])] in dict(_functions.FUNCTIONS)
}
CASES = [
    row
    for _, group in groupby(sorted(ROWS.values(), key=itemgetter(1, 2)), key=itemgetter(1, 2))
    for row in islice(group, INPUTS_PER_FUNCTION)
]


@pytest.mark.parametrize("row", CASES)
def test_core_bits(row: list[str]) -> None:
    """Given Rust inputs, when Python calls C, then bits equal the Rust core run."""
    _, precision, number, _, wire, bits, _, _ = row
    wire, name = decode(wire), NAMES[int(number)]
    values, arguments, count = iter(wire), [], 0

    def array() -> list[float]:
        return [next(values) for _ in range(int(next(values)))]

    for parameter in inspect.signature(getattr(activity, name)).parameters:
        if parameter == "tau":
            count = int(next(values))
            arguments.append(activity.Interaction(count, *(array() for _ in range(4))))
        elif parameter in {"v", "delta", "alpha"}:
            arguments.append(array())
            count = len(arguments[0]) if parameter == "v" else count
        elif parameter == "x":
            arguments.append(list(values))
        elif parameter in {"work", "out"}:
            length = (
                2 * count if parameter == "work" else count ** (2 if name.endswith("_dn") else 1)
            )
            arguments.append([0.0] * length)
        else:
            arguments.append(next(values))
    result = getattr(activity, name + ("_f32" if precision == "f32" else ""))(*arguments)
    result = result if isinstance(result, tuple) else (result,)
    fmt = "<f" if precision == "f32" else "<d"
    equal([struct.pack(fmt, v) for v in result], [struct.pack(fmt, v) for v in decode(bits)])
    if "out" in inspect.signature(getattr(activity, name)).parameters:
        equal(tuple(arguments[-1]), result)


@pytest.mark.parametrize(
    ("name", "arguments", "status", "field", "position"),
    [
        ("margules_ln_gamma", (float("nan"), 1.0, 0.5), 257, "a12", 0),
        ("nrtl_gibbs_excess", (activity.Interaction(1), [0.0], -1.0, [1.0]), 513, "t", 1),
        ("regular_gibbs_excess", ([-1.0], [0.0], 300.0, [1.0]), 257, "v", 0),
    ],
)
def test_errors(name: str, arguments: tuple, status: int, field: str, position: int) -> None:
    """Given invalid inputs, then C status, reason and position survive per call."""
    reason = "must be finite" if field == "a12" else "must be finite and greater than 0"
    for suffix in ("", "_f32"):
        with pytest.raises(activity.InvalidInputError) as caught:
            getattr(activity, name + suffix)(*arguments)
        equal(
            tuple(getattr(caught.value, p) for p in ("status", "name", "position", "reason")),
            (status, field, position, reason),
        )


def test_contract() -> None:
    """Given exports, then stub signatures and Cargo version match."""
    equal(len(CASES), len(_functions.FUNCTIONS) * INPUTS_PER_FUNCTION * 2)
    tree = ast.parse((ROOT / "python/pyrmathactivity/__init__.pyi").read_text())
    declared = {n.id for n in ast.walk(tree) if isinstance(n, ast.Name)}
    declared.update(n.name for n in tree.body if isinstance(n, ast.FunctionDef | ast.ClassDef))
    declared.update(
        a.asname or a.name for n in tree.body if isinstance(n, ast.ImportFrom) for a in n.names
    )
    equal(set(activity.__all__) <= declared, expected=True)
    for node in (n for n in tree.body if isinstance(n, ast.FunctionDef)):
        function = getattr(activity, node.name)
        equal(list(inspect.signature(function).parameters), [a.arg for a in node.args.args])
        equal((function.__name__, bool(function.__doc__)), (node.name, True))
    version = next(
        s for s in (ROOT / "Cargo.toml").read_text().splitlines() if s.startswith("version = ")
    )
    equal(activity.__version__, ast.literal_eval(version.split("=", 1)[1].strip()))
    asyncio.run(missing_import())


async def missing_import() -> None:
    """Given an absent explicit path, then import fails and names both loader locations."""
    process = await asyncio.create_subprocess_exec(
        sys.executable,
        "-c",
        "import pyrmathactivity",
        stderr=asyncio.subprocess.PIPE,
        env=os.environ | {"RICEMATH_ACTIVITY_LIB": str(ROOT / "target/no-such-library")},
    )
    _, stderr = await process.communicate()
    equal(process.returncode == 0, expected=False)
    for text in (b"LibraryNotFoundError", b"RICEMATH_ACTIVITY_LIB", b"repository library"):
        equal(text in stderr, expected=True)
