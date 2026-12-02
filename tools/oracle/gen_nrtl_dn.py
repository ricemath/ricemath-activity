"""Generate NRTL composition matrices: closed form O, central difference S, F64 bounds."""

from __future__ import annotations

import argparse
import math
import pathlib
import platform
import sys

import mpmath as mp
import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import formulas as fm

ROOT = pathlib.Path(__file__).resolve().parents[2]


def closed(b: fm.Backend, c: fm.Case, t: float, x: list[float]) -> list[fm.Num]:
    """Differentiate the module-doc formula, holding tau and G fixed."""
    xn, e, g, ss, cc = fm.nrtl_sums(b, c, t, x)
    n = len(x)
    out = []
    for i in range(n):
        for k in range(n):
            ds = [g(k, j) - ss[j] for j in range(n)]
            dr = [((e(k, j) * g(k, j) - cc[j]) - (cc[j] / ss[j]) * ds[j]) / ss[j] for j in range(n)]
            acc = dr[i]
            for j in range(n):
                w = (xn[j] * g(i, j)) / ss[j]
                dw = ((b.num(float(j == k)) - xn[j]) * g(i, j) - w * ds[j]) / ss[j]
                acc = acc + (dw * (e(i, j) - cc[j] / ss[j]) - w * dr[j])
            out.append(acc)
    return out


def second(c: fm.Case, t: float, x: list[float]) -> list[fm.Num]:
    """Route S: central differences of activity logarithms in mole amounts."""
    with mp.workdps(250):
        h = mp.mpf("1e-150")
        xs = [mp.mpf(v) for v in x]
        cols = []
        for k in range(len(x)):
            up, down = xs.copy(), xs.copy()
            up[k] += h
            down[k] -= h
            u = fm.nrtl_ln_gamma(fm.Mp(), c, t, up)
            d = fm.nrtl_ln_gamma(fm.Mp(), c, t, down)
            cols.append([sum(xs) * (a - z) / (2 * h) for a, z in zip(u, d, strict=True)])
        return [cols[k][i] for i in range(len(x)) for k in range(len(x))]


def generate(date: str) -> None:
    """Read existing cases, verify O/S, and emit both types with measured bounds."""
    cases: dict[int, fm.Case] = {}
    for line in (ROOT / "tests/fixtures/cases.tsv").read_text().splitlines():
        if line.startswith(("#", "case")):
            continue
        cid, field, values = line.split("\t")
        cases.setdefault(int(cid), {})[field] = (
            [] if values == "-" else [float(v) for v in values.split(",")]
        )
    points = [(101, [v, 1 - v]) for v in (0, 0.3, 0.7, 1)] + [(101, [3, 7])]
    points += [(102, x) for x in ([1 / 3] * 3, [0.2, 0.3, 0.5], [0, 0.5, 0.5])]
    points += [(105, [1, 2, 3, 4, 5, 6])]
    points += [(cid, x) for cid in (140, 141) for x in ([0.3, 0.7], [0, 1])]
    rows = []
    for cid, raw in points:
        x = [float(np.float32(v)) for v in raw]
        t = 330.0 if cid == 102 else 300.0
        with mp.workdps(60):
            oracle = closed(fm.Mp(), cases[cid], t, x)
        check = second(cases[cid], t, x)
        with mp.workdps(60):
            scale = max(1, *[abs(v) for v in oracle])
            if any(
                abs(a - z) > mp.mpf("1e-40") * scale for a, z in zip(oracle, check, strict=True)
            ):
                msg = f"O/S mismatch: {cid} {x}"
                raise ValueError(msg)
        rows.append(
            (
                cid,
                t,
                x,
                [float(v) for v in oracle],
                closed(fm.F64(), cases[cid], t, x),
                float(scale),
            )
        )
    errors = [
        (101, 300, [1, 1], change, f"InvalidInput:{name}")
        for change, name in (
            ("alpha_short", "alpha"),
            ("alpha_negative", "alpha"),
            ("alpha_nan", "alpha"),
            ("work", "work"),
            ("out", "out"),
        )
    ]
    errors += [
        (101, 0, [1, 1], "-", "InvalidInput:t"),
        (101, 300, [0, 0], "-", "InvalidInput:x"),
        (142, 300, [0.5, 0.5], "-", "NoValue"),
    ]
    dest = ROOT / "tests/data"
    dest.mkdir(exist_ok=True)
    for narrow, suffix, eps in ((False, "", 2**-52), (True, "_f32", 2**-23)):
        worst = max(
            abs((float(np.float32(y)) if narrow else float(y)) - o) / (eps * s)
            for _, _, _, os, ys, s in rows
            for o, y in zip(os, ys, strict=True)
        )
        k = max(16, 2 ** math.ceil(math.log2(max(1, 4 * worst))))
        lines = [
            (
                f"# generator: tools/oracle/gen_nrtl_dn.py 1.0; date {date}; "
                f"python {platform.python_version()}; mpmath {mp.__version__}; numpy {np.__version__}"
            ),
            f"# type: {'float32' if narrow else 'float64'}; inputs rounded to float32",
            "# O: closed form at 60 digits; S: ln_gamma central difference, 1e-150, 250 digits",
            "# O/S agreement <= 1e-40 scale; scale = max(max|o|, 1); row-major matrices",
            "# bound: |y-o| <= k eps scale; k smallest power of two >= 4 mirror errors, >= 16",
            "# change: explicit invalid-input mutation applied to the named case",
            "function\tcase\tt\tx\tchange\terror\to\tscale\tk",
        ]
        for cid, t, x, os, _, scale in rows:
            fields = [
                "nrtl_ln_gamma_dn",
                str(cid),
                str(t),
                ",".join(map(repr, x)),
                "-",
                "-",
                ",".join(map(repr, os)),
                repr(scale),
                str(k),
            ]
            lines.append("\t".join(fields))
        for cid, t, x, change, error in errors:
            lines.append(
                "\t".join(
                    [
                        "nrtl_ln_gamma_dn",
                        str(cid),
                        str(t),
                        ",".join(map(str, x)),
                        change,
                        error,
                        "-",
                        "-",
                        "-",
                    ]
                )
            )
        (dest / f"nrtl_dn{suffix}.tsv").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    generate(parser.parse_args().date)
