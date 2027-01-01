"""Fresh derivative references: 60-digit O differentiation and 250-digit S differences.

Only the repository's model formulas are used; no Rust or binding code is called.
Inputs are invented, exactly representable in f32, with an interior and a zero-amount limit.
The 512 epsilon bound is the existing derivative replay bound, not an all-input guarantee.
"""

from __future__ import annotations

import argparse
import importlib
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
fm = importlib.import_module("formulas")

mp = fm.mpmath
MODELS = {
    "wilson": 1,
    "nrtl": 101,
    "uniquac": 201,
    "regular": 401,
    "regular_flory_huggins": 401,
    "unifac": 301,
    "unifac_dortmund": 301,
}


def reference(model: str, case: dict, x: list, kind: str, *, second: bool) -> list:
    """Differentiate activities, using independent differences for route S."""
    lng = getattr(fm, f"{model}_ln_gamma")
    gibbs = getattr(fm, f"{model}_gibbs_excess")
    t = mp.mpf("337.25")
    xs = list(map(mp.mpf, x))
    h = mp.mpf("1e-100")
    if kind == "dt":
        if second:
            up, down = lng(fm.Mp(), case, t + h, xs), lng(fm.Mp(), case, t - h, xs)
            return [(u - d) / (2 * h) for u, d in zip(up, down, strict=True)]
        return [mp.diff(lambda v, i=i: lng(fm.Mp(), case, v, xs)[i], t) for i in range(len(xs))]
    if kind == "enthalpy":
        if second:
            derivative = mp.diff(lambda v: gibbs(fm.Mp(), case, v, xs)[0], t)
        else:
            ds = reference(model, case, x, "dt", second=False)
            derivative = sum(a * b for a, b in zip(xs, ds, strict=True)) / sum(xs)
        return [-fm.Mp().gas() * t * t * derivative]
    values = []
    for i in range(len(xs)):
        for j in range(len(xs)):

            def activity(v: object, i: int = i, j: int = j) -> object:
                amounts = xs.copy()
                amounts[j] += v
                return lng(fm.Mp(), case, t, amounts)[i]

            value = (
                (mp.mpf(activity(h)) - mp.mpf(activity(-h))) / (2 * h)
                if second
                else mp.diff(activity, 0)
            )
            values.append(sum(xs) * value)
    return values


def binary_reference(model: str, case: dict, x: float, *, second: bool) -> list:
    """O: automatic derivative; S: symmetric difference of the activity formula."""
    lng = getattr(fm, f"{model}_ln_gamma")
    xx, h = mp.mpf(x), mp.mpf("1e-100")
    if second:
        up, down = lng(fm.Mp(), case, 0, [xx + h]), lng(fm.Mp(), case, 0, [xx - h])
        return [(u - d) / (2 * h) for u, d in zip(up, down, strict=True)]
    return [mp.diff(lambda v, i=i: lng(fm.Mp(), case, 0, [v])[i], xx) for i in range(2)]


def rows(key: str, cid: int, x: list, oracle: list, check: list) -> list[str]:
    """Check O/S before rounding and serialize one row per output."""
    out = []
    with mp.workdps(60):
        for i, (o, s) in enumerate(zip(oracle, check, strict=True)):
            scale = max(1, abs(o))
            if abs(o - s) > mp.mpf("1e-40") * scale:
                raise ArithmeticError(key, cid, x, i)
            out.append(
                "\t".join(
                    [
                        key,
                        str(cid),
                        "337.25",
                        ",".join(map(str, x)),
                        str(i),
                        mp.nstr(o, 17),
                        mp.nstr(s, 17),
                        repr(float(scale)),
                        "512",
                    ]
                )
            )
    return out


def generate(date: str) -> None:
    """Write reproducible fresh points without modifying release fixtures."""
    cases: dict[int, dict] = {}
    for line in (ROOT / "tests/fixtures/cases.tsv").read_text().splitlines():
        if line.startswith(("#", "case")):
            continue
        cid, field, values = line.split("\t")
        cases.setdefault(int(cid), {})[field] = [
            float(value) for value in values.split(",") if value != "-"
        ]
    out = [
        f"# generator: tools/sverif/repair_points.py 1.0; {date}; mpmath {mp.__version__}",
        (
            "# O: differentiation at 60 dps; S: central difference h=1e-100 at 250 dps; "
            "O/S <=1e-40 scale"
        ),
        "function\tcase\tt\tx\ti\to\ts\tscale\tk",
    ]
    for model, cid in MODELS.items():
        kinds = ("dn",) if model.startswith("regular") else ("dt", "enthalpy", "dn")
        for x in ([0.375, 0.625], [0.0, 1.0]):
            for kind in kinds:
                with mp.workdps(60):
                    oracle = reference(model, cases[cid], x, kind, second=False)
                with mp.workdps(250):
                    check = reference(model, cases[cid], x, kind, second=True)
                suffix = "excess_enthalpy" if kind == "enthalpy" else f"ln_gamma_{kind}"
                out.extend(rows(f"{model}_{suffix}", cid, x, oracle, check))
    for model in ("margules", "van_laar"):
        for x in (0.375, 0.0):
            with mp.workdps(60):
                oracle = binary_reference(model, cases[501], x, second=False)
            with mp.workdps(250):
                check = binary_reference(model, cases[501], x, second=True)
            out.extend(rows(f"{model}_ln_gamma_dx", 501, [x], oracle, check))
            with mp.workdps(60):
                o, s = 1 + mp.mpf(x) * oracle[0], 1 + mp.mpf(x) * check[0]
            out.extend(rows(f"{model}_stability", 501, [x], [o], [s]))
    path = ROOT / "tests/sverif/generated/repairs.tsv"
    path.write_text("\n".join(out) + "\n")
    print(f"fresh repair rows: {len(out) - 3}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    generate(parser.parse_args().date)
