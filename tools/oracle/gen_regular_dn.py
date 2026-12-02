"""Generate scaled composition derivatives; O closed forms, S differences, F64 bounds."""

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
KEYS = ("regular_ln_gamma_dn", "regular_flory_huggins_ln_gamma_dn")


def closed(b: fm.Backend, c: fm.Case, x: list[float], *, flory: bool) -> list[fm.Num]:
    """Differentiate the regular module formulas in the documented operation order."""
    _, v, d, vb, db, rt = fm.regular_parts(b, c, 300.0, x)
    return [
        (((-b.num(2.0) * vi) * vj) * ((di - db) * (dj - db))) / (rt * vb)
        + (((vi - vb) * (vj - vb)) / (vb * vb) if flory else b.num(0.0))
        for vi, di in zip(v, d, strict=True)
        for vj, dj in zip(v, d, strict=True)
    ]


def second(c: fm.Case, x: list[float], *, flory: bool) -> list[fm.Num]:
    """Differentiate existing activity formulas at 250 digits, independent of closed()."""
    with mp.workdps(250):
        h = mp.mpf("1e-150")
        xs = [mp.mpf(v) for v in x]
        f = fm.regular_flory_huggins_ln_gamma if flory else fm.regular_ln_gamma
        columns = []
        for j in range(len(x)):
            up, down = xs.copy(), xs.copy()
            up[j] += h
            down[j] -= h
            u, d = f(fm.Mp(), c, 300.0, up), f(fm.Mp(), c, 300.0, down)
            columns.append([sum(xs) * (a - b) / (2 * h) for a, b in zip(u, d, strict=True)])
        return [columns[j][i] for i in range(len(x)) for j in range(len(x))]


def read_cases() -> dict[int, fm.Case]:
    """Read only the three invented cases used here."""
    cases: dict[int, fm.Case] = {i: {} for i in (401, 402, 405)}
    for line in (ROOT / "tests/fixtures/cases.tsv").read_text().splitlines():
        if line.startswith(("#", "case")):
            continue
        cid, field, values = line.split("\t")
        if int(cid) in cases:
            cases[int(cid)][field] = [float(v) for v in values.split(",")]
    return cases


def main() -> None:
    """Read invented cases, validate both routes, measure bounds and write both types."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    cases = read_cases()
    binary = [[a, float(np.float32(1 - np.float32(a)))] for a in (0, 1e-8, 0.3, 1)]
    points = {401: [*binary, [3, 7]],
              402: [[1/3]*3, [0.2, 0.3, 0.5], [0, 0.5, 0.5]], 405: [[1]*5]}
    records = []
    worst = {(key, bits): 0.0 for key in KEYS for bits in (32, 64)}
    for flory, key in enumerate(KEYS):
        for cid, xs in points.items():
            for source in xs:
                x = [float(np.float32(v)) for v in source]
                with mp.workdps(60):
                    oracle = closed(fm.Mp(), cases[cid], x, flory=bool(flory))
                check = second(cases[cid], x, flory=bool(flory))
                scale = max(1.0, *(float(abs(v)) for v in oracle))
                err_s = max(abs(a-b) for a, b in zip(oracle, check, strict=True))
                if err_s > mp.mpf("1e-40") * scale:
                    raise ArithmeticError(key, cid, x)
                mirror = closed(fm.F64(), cases[cid], x, flory=bool(flory))
                for bits in (32, 64):
                    ys = [float(np.float32(v)) if bits == 32 else float(v) for v in mirror]
                    err = max(abs(y - float(o)) for y, o in zip(ys, oracle, strict=True))
                    eps = 2**(-23 if bits == 32 else -52)
                    worst[key, bits] = max(worst[key, bits], err / (eps * scale))
                records.append((key, cid, x, oracle, scale))
    for bits in (64, 32):
        ks = {key: max(16, 2 ** math.ceil(math.log2(max(1, 4 * worst[key, bits])))) for key in KEYS}
        versions = f"Python {platform.python_version()}; mpmath {mp.__version__}; numpy {np.__version__}"
        lines = [f"# generator: tools/oracle/gen_regular_dn.py 1.0; {args.date}; {versions}",
                 f"# float{bits}; cases: tests/fixtures/cases.tsv; t: K; x: mole amounts; o: row-major n*n",
                 "# O: 60-digit closed forms; S: formulas.py differences, 250 digits, h=1e-150; agree 1e-40 scale",
                 "# bound: k eps scale; scale=max(max|o|,1); eps=2^-52/2^-23 (f64/f32)",
                 "# k: smallest power of two >=16, >=4*max mirror error/(eps scale); f32 rounds F64",
                 "# bad: replace argument by NaN (out: length 0); error: InvalidInput:<name>",
                 "function\tcase\tt\tx\tbad\terror\to\tscale\tk"]
        for key, cid, x, oracle, scale in records:
            amounts = ",".join(map(repr, x))
            values = ",".join(repr(float(v)) for v in oracle)
            lines.append(f"{key}\t{cid}\t300\t{amounts}\t-\t-\t{values}\t{scale!r}\t{ks[key]}")
        lines.extend(f"{key}\t401\t300\t0.5,0.5\t{bad}\tInvalidInput:{bad}\t-\t-\t-"
                     for key in KEYS for bad in ("v", "delta", "t", "x", "out"))
        path = ROOT / "tests/data" / ("regular_dn.tsv" if bits == 64 else "regular_dn_f32.tsv")
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
