#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given native Rust calls, compare binding bits, signatures, and error details."""

import ast
import asyncio
import inspect
import os
import struct
import sys
from pathlib import Path

import pytest
import ricemath_activity as activity
from ricemath_activity import _functions, _native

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


def cases() -> list[tuple]:
    """Choose two valid distinct inputs per bound function and precision."""
    path = os.environ.get("RICEMATH_ACTIVITY_RESULTS", ROOT / "target/python/fixture_results.tsv")
    seen, result = {}, []
    for fields in map(lambda line: line.split("\t"), Path(path).read_text().splitlines()):
        if fields[0] == "R" and fields[6] == "0" and int(fields[2]) < len(NAMES):
            _, precision, number, _, arguments, bits, _, _ = fields
            name = NAMES[int(number)]
            prior = seen.setdefault((precision, name), set())
            if (
                name in dict(_functions.FUNCTIONS)
                and arguments not in prior
                and len(prior) < INPUTS_PER_FUNCTION
            ):
                result.append((precision, name, decode(arguments), bits))
                prior.add(arguments)
    equal(len(result), len(_functions.FUNCTIONS) * INPUTS_PER_FUNCTION * 2)
    return result


@pytest.mark.parametrize(("precision", "name", "wire", "bits"), cases())
def test_core_bits(precision: str, name: str, wire: list[float], bits: str) -> None:
    """Given Rust inputs, when Python calls C, then bits equal the Rust core run."""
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
    tree = ast.parse((ROOT / "python/ricemath_activity/__init__.pyi").read_text())
    for name in activity.__all__:
        equal(name in ast.unparse(tree), expected=True)
    for node in (n for n in tree.body if isinstance(n, ast.FunctionDef)):
        function = getattr(activity, node.name)
        equal(list(inspect.signature(function).parameters), [a.arg for a in node.args.args])
        equal((function.__name__, bool(function.__doc__)), (node.name, True))
    version = next(
        s for s in (ROOT / "Cargo.toml").read_text().splitlines() if s.startswith("version = ")
    )
    equal(activity.__version__, ast.literal_eval(version.split("=", 1)[1].strip()))


async def missing_import() -> None:
    """Given an absent explicit path, then import fails and names both loader locations."""
    process = await asyncio.create_subprocess_exec(
        sys.executable,
        "-c",
        "import ricemath_activity",
        stderr=asyncio.subprocess.PIPE,
        env=os.environ | {"RICEMATH_ACTIVITY_LIB": str(ROOT / "target/no-such-library")},
    )
    _, stderr = await process.communicate()
    equal(process.returncode == 0, expected=False)
    for text in (b"LibraryNotFoundError", b"RICEMATH_ACTIVITY_LIB", b"repository library"):
        equal(text in stderr, expected=True)


def test_missing_library() -> None:
    """Run the isolated import check."""
    asyncio.run(missing_import())


if __name__ == "__main__":
    raise SystemExit(pytest.main([__file__]))
