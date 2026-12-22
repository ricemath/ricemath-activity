# Copyright (c) 2026 Kevin J. Rice
"""Replay electrolyte reference data and check Python errors and documented examples."""

import csv
import math
import struct
from pathlib import Path

import pyrmathactivity as activity
import pytest
from pyrmathactivity import _functions

NAMES = (
    "dhll_ln_gamma",
    "edh_ln_gamma",
    "davies_ln_gamma",
    "pitzer_ln_gamma",
    "pitzer_osmotic_coefficient",
)
TABLE = Path(__file__).resolve().parents[2] / "tests/data/electrolyte.tsv"


def reference_rows() -> list[tuple[str, list[float], float]]:
    """Read the original generated table, omitting its unused fixed Pitzer b input."""
    with TABLE.open() as stream:
        rows = csv.DictReader((line for line in stream if not line.startswith("#")), delimiter="\t")
        result = []
        for row in rows:
            args = [float(value) for value in row["args"].split(",")]
            if row["function"].startswith("pitzer"):
                assert args.pop(5) == 1.2
            result.append((row["function"], args, float(row["value"])))
    return result


@pytest.mark.parametrize("binding", [activity, _functions], ids=["public", "ctypes"])
@pytest.mark.parametrize("suffix", ["", "_f32"], ids=["f64", "f32"])
def test_reference_values(binding: object, suffix: str) -> None:
    """Given generated inputs, when either float form runs, then all five models agree."""
    seen = set()
    for name, args, expected in reference_rows():
        actual = getattr(binding, name + suffix)(*args)
        assert isinstance(actual, float)
        # f64 uses tests/electrolyte.rs; f32 includes input and output rounding.
        tolerance = 1e-12 if not suffix else 16 * 2**-23
        assert abs(actual - expected) <= tolerance * max(abs(expected), 1), (name, args)
        seen.add(name)
    assert seen == set(NAMES)


INVALID = [
    ("dhll_ln_gamma", [0.0, 1, 1, 0.1], "a"),
    ("edh_ln_gamma", [1.0, -1.0, 1, 1, 0.1], "ba"),
    ("davies_ln_gamma", [1.0, 1, 1, math.nan], "ionic_strength"),
    ("pitzer_ln_gamma", [0.39, 0.1, 0.2, 0, 2, 1, 1, 1, 1, -1], "molality"),
    ("pitzer_osmotic_coefficient", [0.39, 0.1, 0.2, 0, 2, 1, 1, 1, 2, 1], "nu_x"),
]


@pytest.mark.parametrize("binding", [activity, _functions], ids=["public", "ctypes"])
@pytest.mark.parametrize("suffix", ["", "_f32"], ids=["f64", "f32"])
@pytest.mark.parametrize(("name", "args", "field"), INVALID)
def test_invalid_input(binding: object, suffix: str, name: str, args: list, field: str) -> None:
    """Given an invalid model input, when called, then its kind and argument match Rust."""
    with pytest.raises(activity.InvalidInputError) as caught:
        getattr(binding, name + suffix)(*args)
    assert caught.value.kind == activity.ErrorKind.INVALID_INPUT
    assert caught.value.name == field


@pytest.mark.parametrize("name", NAMES)
def test_documented_examples(name: str) -> None:
    """Given each user-page example, when it runs, then its printed output agrees."""
    if name.startswith("pitzer"):
        args = [0.39, 0.1, 0.2, 0, 2, 1, 1, 1, 1, 0]
        expected = "1.000000" if name.endswith("coefficient") else "0.000000"
    else:
        args = [1.0, 1, 1, 0.25]
        if name.startswith("edh"):
            args.insert(1, 2.0)
        expected = {
            "dhll_ln_gamma": "-0.500000",
            "edh_ln_gamma": "-0.250000",
            "davies_ln_gamma": "-0.258333",
        }[name]
    assert f"{getattr(activity, name)(*args):.6f}" == expected


@pytest.mark.parametrize("name", NAMES)
def test_f32_rounds_the_wide_result(name: str) -> None:
    """Given f32 inputs, when each model runs, then it rounds the f64 core result once."""

    def narrow(value: float) -> float:
        return struct.unpack("f", struct.pack("f", value))[0]

    for function, args, _ in reference_rows():
        if function == name:
            inputs = [narrow(value) for value in args]
            expected = narrow(getattr(_functions, name)(*inputs))
            assert getattr(activity, name + "_f32")(*inputs) == expected
