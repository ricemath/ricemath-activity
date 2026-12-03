# Copyright (c) 2026 Kevin J. Rice
"""Given native Rust calls, compare binding bits, signatures, and error details."""

import ast
import asyncio
import ctypes as c
import inspect
import os
import struct
import sys
from pathlib import Path

import pytest
import ricemath_activity as activity
from ricemath_activity import _native

ROOT = Path(__file__).resolve().parents[2]
LIMIT = 2
NAMES = [
    "margules_ln_gamma",
    "margules_gibbs_excess",
    "van_laar_ln_gamma",
    "van_laar_gibbs_excess",
    "wilson_ln_gamma",
    "wilson_gibbs_excess",
    "nrtl_ln_gamma",
    "nrtl_gibbs_excess",
    "uniquac_ln_gamma",
    "uniquac_gibbs_excess",
    "regular_ln_gamma",
    "regular_gibbs_excess",
    "regular_flory_huggins_ln_gamma",
    "regular_flory_huggins_gibbs_excess",
    "unifac_ln_gamma",
    "unifac_gibbs_excess",
    "unifac_dortmund_ln_gamma",
    "unifac_dortmund_gibbs_excess",
    "unifac_work_len",
    "margules_ln_gamma_dx",
    "margules_stability",
    "van_laar_ln_gamma_dx",
    "van_laar_stability",
    "nrtl_ln_gamma_dn",
    "regular_ln_gamma_dn",
    "regular_flory_huggins_ln_gamma_dn",
]


def verify(actual: object, expected: object) -> None:
    """Compare observables without conflicting assertion lints."""
    if actual != expected:
        message = f"{actual!r} != {expected!r}"
        raise AssertionError(message)


def decode(text: str) -> list[float]:
    """Decode the hex from one Rust core run, never type reference values."""
    return (
        [] if text == "-" else [struct.unpack(">d", bytes.fromhex(h))[0] for h in text.split(",")]
    )


def cases() -> list[tuple[str, str, list[float], str]]:
    """Select two distinct valid inputs of each named function and precision."""
    path = Path(
        os.environ.get("RICEMATH_ACTIVITY_RESULTS", ROOT / "target/python/fixture_results.tsv"),
    )
    seen = {}
    result = []
    for line in path.read_text().splitlines():
        fields = line.split("\t")
        if fields[0] != "R" or fields[6] != "0" or int(fields[2]) >= len(NAMES):
            continue
        _, precision, number, _, arguments, bits, _, _ = fields
        name = NAMES[int(number)]
        if not hasattr(activity, name):
            continue
        key = (precision, name)
        prior = seen.setdefault(key, set())
        if arguments not in prior and len(prior) < LIMIT:
            result.append((precision, name, decode(arguments), bits))
            prior.add(arguments)
    verify(len(result), 68)
    return result


@pytest.mark.parametrize(("precision", "name", "wire", "bits"), cases())
def test_core_bits(precision: str, name: str, wire: list[float], bits: str) -> None:
    """Given Rust inputs, when Python calls C, then bits equal the Rust core run."""
    values = iter(wire)

    def array() -> list[float]:
        return [next(values) for _ in range(int(next(values)))]

    if "x1" in inspect.signature(getattr(activity, name)).parameters:
        arguments = wire
    else:
        if name.startswith("nrtl"):
            count = int(next(values))
            tau = activity.Interaction(count, *(array() for _ in range(4)))
            arguments = [tau, array()]
        else:
            volumes, delta = (array(), array())
            count = len(volumes)
            arguments = [volumes, delta]
        arguments.extend((next(values), list(values)))
        if name.startswith("nrtl") and "ln_gamma" in name:
            arguments.append([0.0] * (2 * count))
        if "ln_gamma" in name:
            arguments.append([0.0] * (count * count if name.endswith("_dn") else count))
    result = getattr(activity, name + ("_f32" if precision == "f32" else ""))(*arguments)
    result = result if isinstance(result, tuple) else (result,)
    fmt = "<f" if precision == "f32" else "<d"
    verify([struct.pack(fmt, v) for v in result], [struct.pack(fmt, v) for v in decode(bits)])


@pytest.mark.parametrize(
    ("name", "arguments", "status", "field", "position"),
    [
        ("margules_ln_gamma", (float("nan"), 1.0, 0.5), 257, "a12", 0),
        ("nrtl_gibbs_excess", (activity.Interaction(1), [0.0], -1.0, [1.0]), 513, "t", 1),
        ("regular_gibbs_excess", ([-1.0], [0.0], 300.0, [1.0]), 257, "v", 0),
    ],
)
def test_errors(name: str, arguments: tuple, status: int, field: str, position: int) -> None:
    """Given invalid inputs, C status, reason and position survive on each exception."""
    for suffix in ("", "_f32"):
        with pytest.raises(activity.InvalidInputError) as caught:
            getattr(activity, name + suffix)(*arguments)
        error = caught.value
        verify((error.status, error.name, error.position), (status, field, position))
        verify(error.kind_name, "invalid_input")
        verify(
            error.reason,
            "must be finite" if field == "a12" else "must be finite and greater than 0",
        )
        verify(isinstance(error, ValueError), expected=True)


def test_contract() -> None:
    """Given public exports, stubs match signatures and the version matches Cargo."""
    tree = ast.parse((ROOT / "python/ricemath_activity/__init__.pyi").read_text())
    functions = {
        node.name: [a.arg for a in node.args.args]
        for node in tree.body
        if isinstance(node, ast.FunctionDef)
    }
    for name in activity.__all__:
        if name in functions:
            verify(list(inspect.signature(getattr(activity, name)).parameters), functions[name])
        else:
            verify(name in ast.unparse(tree), expected=True)
    verify(activity.__version__ in (ROOT / "Cargo.toml").read_text(), expected=True)
    verify(c.sizeof(_native.Detail), 208)


async def missing_import() -> tuple[int, bytes]:
    """Run the package import in a clean interpreter with an invalid explicit path."""
    process = await asyncio.create_subprocess_exec(
        sys.executable,
        "-c",
        "import ricemath_activity",
        stderr=asyncio.subprocess.PIPE,
        env={**os.environ, "RICEMATH_ACTIVITY_LIB": str(ROOT / "target/no-such-library")},
    )
    _, stderr = await process.communicate()
    return (process.returncode, stderr)


def test_missing_library() -> None:
    """Given a missing explicit path, import fails and names both loader locations."""
    status, stderr = asyncio.run(missing_import())
    verify(status != 0, expected=True)
    for text in (b"LibraryNotFoundError", b"RICEMATH_ACTIVITY_LIB", b"repository library"):
        verify(text in stderr, expected=True)
