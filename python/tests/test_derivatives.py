# Copyright (c) 2026 Kevin J. Rice
"""Given the temperature and mole number derivative references, check the Python functions."""

import sys
from pathlib import Path
from typing import Any

import pyrmathactivity as activity
import pytest

ROOT = Path(__file__).resolve().parents[2]
EPS = sys.float_info.epsilon
NAMES = {
    "wilson_ln_gamma_dt",
    "wilson_excess_enthalpy",
    "wilson_ln_gamma_dn",
    "nrtl_ln_gamma_dt",
    "nrtl_excess_enthalpy",
    "uniquac_ln_gamma_dt",
    "uniquac_excess_enthalpy",
}
UNIFAC = {
    f"{pre}_{kind}"
    for pre in ("unifac", "unifac_dortmund")
    for kind in ("ln_gamma_dt", "ln_gamma_dn", "excess_enthalpy")
}


def floats(text: str) -> list[float]:
    """Read a comma separated number list."""
    return [] if text == "-" else [float(v) for v in text.split(",")]


def read_cases() -> dict[int, dict[str, list[float]]]:
    """Read the parameter cases that the Rust tests read."""
    cases: dict[int, dict[str, list[float]]] = {}
    for line in (ROOT / "tests/fixtures/cases.tsv").read_text().splitlines():
        if line.startswith(("#", "case\t")):
            continue
        number, field, values = line.split("\t")
        cases.setdefault(int(number), {})[field] = floats(values)
    return cases


def read_rows() -> list[list[str]]:
    """Read the reference rows of the thirteen functions."""
    rows = []
    for name in ("derivatives_t.tsv", "derivatives_n.tsv"):
        for line in (ROOT / "tests/data" / name).read_text().splitlines():
            row = line.split("\t")
            if not line.startswith("#") and row[0] in NAMES:
                rows.append(row)
    for line in (ROOT / "tests/data/unifac_derivatives.tsv").read_text().splitlines():
        row = line.split("\t")
        if not line.startswith("#") and row[0] in UNIFAC:
            rows.append(row)
    return rows


CASES = read_cases()
ROWS = read_rows()


def call(name: str, case: dict[str, list[float]], t: float, x: list[float]) -> list[float]:
    """Call one function and return its values as a list."""
    n = int(case["n"][0])
    if name in UNIFAC:
        groups = activity.Groups(
            n, int(case["m"][0]), case["R"], case["Q"], [int(v) for v in case["main"]], case["nu"]
        )
        psi = activity.Interaction(int(case["m"][0]), *(case.get(k, []) for k in "abef"))
        work = [0.0] * 64
        if name.endswith("enthalpy"):
            return [getattr(activity, name)(groups, psi, t, x, work)]
        out = [0.0] * (n * n if name.endswith("_dn") else n)
        getattr(activity, name)(groups, psi, t, x, work, out)
        return out
    make: Any = activity.Interaction
    table = make(n, *(case.get(k, []) for k in "abef"))
    size = n * n if name.endswith("_dn") else n
    out = [0.0] * size
    work = [0.0] * (4 * n)
    alpha = case.get("alpha", [])
    alpha_dt = [v / 1024.0 for v in alpha]
    function = getattr(activity, name)
    if name.startswith("wilson"):
        args: list = [table, t, x, work]
    elif name.startswith("nrtl"):
        args = [table, alpha, t, x, alpha_dt, work]
    else:
        args = [case["r"], case["q"], table, t, x, work]
    if name.endswith("enthalpy"):
        return [function(*args)]
    function(*args, out)
    return out


def test_every_function_is_exported() -> None:
    """Given the package, when names are read, then all seven functions and f32 forms exist."""
    for name in NAMES | UNIFAC:
        assert callable(getattr(activity, name))
        assert callable(getattr(activity, name + "_f32"))


def test_reference_rows_are_read() -> None:
    """Given the reference files, when read, then every function has rows."""
    assert {row[0] for row in ROWS} == NAMES | UNIFAC


@pytest.mark.parametrize("row", ROWS, ids=lambda r: "-".join([r[0], r[1], r[3]]))
def test_matches_reference(row: list[str]) -> None:
    """Given a reference row, when called, then the result is within the Rust tolerance."""
    name, number, t, x, expected, scale, k = row[:7]
    got = call(name, CASES[int(number)], float(t), floats(x))
    bound = float(scale) * float(k) * EPS
    for value, reference in zip(got, floats(expected), strict=True):
        assert abs(value - reference) <= bound


@pytest.mark.parametrize("name", sorted(NAMES | UNIFAC))
def test_invalid_input_raises(name: str) -> None:
    """Given a negative temperature, when called, then InvalidInputError is raised."""
    row = next(r for r in ROWS if r[0] == name)
    case = CASES[int(row[1])]
    with pytest.raises(activity.InvalidInputError):
        call(name, case, -1.0, floats(row[3]))
