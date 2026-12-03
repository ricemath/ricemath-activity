# Copyright (c) 2026 Kevin J. Rice
"""Replay every native fixture call through the Python package with equal bits."""

import os
import struct
from collections.abc import Iterator
from dataclasses import dataclass, replace
from pathlib import Path

import pytest
import ricemath_activity as activity

# Stable wire order from wasm/src/lib.rs; integer positions are public call arguments.
FUNCTIONS = (
    ("margules_ln_gamma", ()),
    ("margules_gibbs_excess", ()),
    ("van_laar_ln_gamma", ()),
    ("van_laar_gibbs_excess", ()),
    ("wilson_ln_gamma", ()),
    ("wilson_gibbs_excess", ()),
    ("nrtl_ln_gamma", ()),
    ("nrtl_gibbs_excess", ()),
    ("uniquac_ln_gamma", ()),
    ("uniquac_gibbs_excess", ()),
    ("regular_ln_gamma", ()),
    ("regular_gibbs_excess", ()),
    ("regular_flory_huggins_ln_gamma", ()),
    ("regular_flory_huggins_gibbs_excess", ()),
    ("unifac_ln_gamma", ()),
    ("unifac_gibbs_excess", ()),
    ("unifac_dortmund_ln_gamma", ()),
    ("unifac_dortmund_gibbs_excess", ()),
    ("unifac_work_len", (0, 1)),
    ("margules_ln_gamma_dx", ()),
    ("margules_stability", ()),
    ("van_laar_ln_gamma_dx", ()),
    ("van_laar_stability", ()),
    ("nrtl_ln_gamma_dn", ()),
    ("regular_ln_gamma_dn", ()),
    ("regular_flory_huggins_ln_gamma_dn", ()),
    ("uniquac_ln_gamma_dn", ()),
    ("bubble_pressure", ()),
    ("dew_pressure", ()),
)


@dataclass(frozen=True)
class ReplayRow:
    """One immutable reference call, safe to share between replay workers."""

    precision: str
    number: int
    case: str
    arguments: tuple[float, ...]
    bits: str
    status: int
    detail: str


def decode(text: str) -> tuple[float, ...]:
    """Decode the wire's f64 hex slots, including widened f32 values."""
    return (
        ()
        if text == "-"
        else tuple(struct.unpack(">d", bytes.fromhex(value))[0] for value in text.split(","))
    )


def decode_line(line: str) -> ReplayRow:
    """Decode and validate a single R line without loading the fixture file."""
    marker, precision, number, case, arguments, bits, status, detail = line.split("\t")
    assert marker == "R", f"invalid replay marker: {marker}"
    assert precision in {"f64", "f32"}, f"invalid precision: {precision}"
    return ReplayRow(precision, int(number), case, decode(arguments), bits, int(status), detail)


def read_results() -> tuple[list[ReplayRow], int]:
    """Require the gate's reference file and a single final END count."""
    path = os.environ.get("RICEMATH_ACTIVITY_RESULTS")
    assert path, "RICEMATH_ACTIVITY_RESULTS must name the Rust fixture_results.tsv"
    lines = Path(path).read_text(encoding="utf-8").splitlines()
    assert lines, "empty replay file"
    assert lines[-1].startswith("END "), "missing final END count"
    return [decode_line(line) for line in lines[:-1]], int(lines[-1].removeprefix("END "))


def array(values: Iterator[float]) -> list[float]:
    """Consume a counted floating-point slice from the wire."""
    return [next(values) for _ in range(int(next(values)))]


def interaction(values: Iterator[float]) -> activity.Interaction:
    """Consume the integer dimension and four caller-owned coefficient slices."""
    return activity.Interaction(int(next(values)), *(array(values) for _ in range(4)))


def group_arguments(values: Iterator[float]) -> tuple[dict, int, int]:
    """Decode UNIFAC integer group indices without narrowing them to f32."""
    n, m = int(next(values)), int(next(values))
    r, q, main, nu = (array(values) for _ in range(4))
    groups = activity.Groups(n, m, r, q, [int(value) for value in main], nu)
    # Allocate directly: an invalid model must reach the tested call, not a helper call.
    return {"groups": groups, "psi": interaction(values)}, n, n + 3 * len(r)


def model_arguments(name: str, values: Iterator[float]) -> tuple[dict, int, int]:
    """Decode each model family in the Rust wire's argument order."""
    if name.startswith("unifac"):
        return group_arguments(values)
    if name.startswith("regular"):
        v, delta = array(values), array(values)
        return {"v": v, "delta": delta}, len(v), 0
    args = {}
    if name.startswith("uniquac"):
        args.update(r=array(values), q=array(values))
    table = interaction(values)
    args["lambda_" if name.startswith("wilson") else "tau"] = table
    if name.startswith("nrtl"):
        args["alpha"] = array(values)
    return args, table.n, table.n * (2 if name.startswith("nrtl") else 1)


def failed_host(_x: list[float], out: list[float]) -> None:
    """Match the native wire runner's unavailable host callback (NoValue)."""
    out[:] = [float("nan")] * len(out)


def pressure_arguments(name: str, values: Iterator[float]) -> dict:
    """Decode pressure inputs and retain the separately returned phase output."""
    psat, phase, slot = array(values), array(values), int(next(values))
    assert slot == 0, f"unsupported native callback slot: {slot}"
    args = {"psat": psat, "ln_gamma": failed_host}
    if name == "dew_pressure":
        args.update(y=phase, x=[0.0] * len(psat), work=[0.0] * len(psat))
    else:
        args.update(x=phase, y=[0.0] * len(psat))
    assert list(values) == [], "unused pressure slots"
    return args


def arguments_for(row: ReplayRow) -> tuple[str, tuple | dict]:
    """Create fresh Python arguments and scratch buffers for one reference call."""
    name, integers = FUNCTIONS[row.number]
    if name == "unifac_work_len" or name.startswith(("margules", "van_laar")):
        args = tuple(int(v) if i in integers else v for i, v in enumerate(row.arguments))
        return name, args
    values = iter(row.arguments)
    if name.endswith("pressure"):
        return name, pressure_arguments(name, values)
    args, n, work = model_arguments(name, values)
    args.update(t=next(values), x=list(values))
    if name.startswith("unifac") or ("ln_gamma" in name and not name.startswith("regular")):
        args["work"] = [0.0] * work
    if "ln_gamma" in name:
        args["out"] = [0.0] * (n * n if name.endswith("_dn") else n)
    return name, args


def compare_call(row: ReplayRow) -> str | None:
    """Return one diagnostic on a mismatch; each call owns all mutable storage."""
    name, arguments = arguments_for(row)
    function = getattr(activity, name + ("_f32" if row.precision == "f32" else ""))
    status, detail, bits = 0, "-", "-"
    try:
        result = function(**arguments) if isinstance(arguments, dict) else function(*arguments)
        output = result if isinstance(result, tuple) else (result,)
        if name.endswith("pressure"):
            output += tuple(arguments["x" if name == "dew_pressure" else "y"])
        bits = ",".join(struct.pack(">d", float(value)).hex() for value in output) or "-"
        if isinstance(arguments, dict) and "out" in arguments:
            out_bits = ",".join(struct.pack(">d", value).hex() for value in arguments["out"])
            assert out_bits == bits, f"{name}: returned values differ from output buffer"
    except activity.ActivityError as error:
        # The wire records the kind; C also encodes the parameter position above bit 7.
        status, detail = error.status & 255, error.name or "-"
    wanted, actual = (row.status, row.detail, row.bits), (status, detail, bits)
    if wanted != actual:
        return f"{row.precision} {name} case {row.case}: Rust {wanted}, Python {actual}"
    return None


def test_fixture_rows_replay() -> None:
    """Given Rust rows, when replayed, then every status, field and result bit matches."""
    rows, _ = read_results()
    differences = []
    for row in rows:
        difference = compare_call(row)
        if difference is not None:
            differences.append(difference)
    assert not differences, f"{len(differences)} replay differences:\n" + "\n".join(
        differences[:10]
    )


def test_every_function_covered() -> None:
    """Given references, when counted, then END and both widths cover the entire table."""
    rows, end = read_results()
    assert len(rows) == end, f"R count {len(rows)} differs from END {end}"
    expected = {(width, i) for width in ("f64", "f32") for i in range(len(FUNCTIONS))}
    assert {(row.precision, row.number) for row in rows} == expected
    for name, _ in FUNCTIONS:
        assert callable(getattr(activity, name))
        assert callable(getattr(activity, name + "_f32"))


def test_missing_results_environment(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given no reference variable, when loading, then fail and name the variable."""
    monkeypatch.delenv("RICEMATH_ACTIVITY_RESULTS", raising=False)
    with pytest.raises(AssertionError, match="RICEMATH_ACTIVITY_RESULTS"):
        read_results()


def test_comparison_detects_differences() -> None:
    """Given altered references, when compared, then bits, status and field each fail."""
    rows, _ = read_results()
    success = next(row for row in rows if row.status == 0)
    failure = next(row for row in rows if row.status != 0 and row.detail != "-")
    # Flip one reference bit, retaining the complete expected output shape.
    first, *rest = success.bits.split(",")
    changed_bits = ",".join((f"{int(first, 16) ^ 1:016x}", *rest))
    for row in (
        replace(success, bits=changed_bits),
        replace(failure, status=0),
        replace(failure, detail="incorrect field"),
    ):
        assert compare_call(row) is not None
