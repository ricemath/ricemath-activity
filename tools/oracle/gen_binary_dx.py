"""Generate binary x1 derivatives: hand O, independent central-difference S, F64 bounds."""

from __future__ import annotations

import argparse
import math
import pathlib
import platform
import sys

import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import formulas as fm

mp = fm.mpmath
ROOT = pathlib.Path(__file__).resolve().parents[2]


def closed(b: fm.Backend, c: fm.Case, x: float, *, van: bool) -> list[fm.Num]:
    """Differentiate the module-doc formulas in their stated operation order."""
    a, z, x, y = fm.binary_ab(b, c, [x])
    two = b.num(2.0)
    if not van:
        p, q = two * (z - a), two * (a - z)
        return [(-two * y) * (a + p * x) + (y * y) * p,
                (two * x) * (z + q * y) - (x * x) * q]
    if a == 0 and z == 0:
        return [b.num(0.0), b.num(0.0)]
    d, dd = a * x + z * y, a - z
    u, w = (z * y) / d, (a * x) / d
    du, dw = (-z - u * dd) / d, (a - w * dd) / d
    return [(two * a) * (u * du), (two * z) * (w * dw)]


def second(c: fm.Case, x: float, *, van: bool) -> list[fm.Num]:
    """Central difference of formulas.py logarithms, including the endpoints."""
    with mp.workdps(250):
        h, xx = mp.mpf("1e-150"), mp.mpf(x)
        f = fm.van_laar_ln_gamma if van else fm.margules_ln_gamma
        up, down = f(fm.Mp(), c, 0, [xx + h]), f(fm.Mp(), c, 0, [xx - h])
        return [(u - d) / (2 * h) for u, d in zip(up, down, strict=True)]


def reference(c: fm.Case, x: float, *, van: bool, stability: bool, narrow: bool,
              cid: int) -> tuple[int, float, list[float], list[float], float]:
    """Verify one O/S point and return the oracle, mirror and scale."""
    with mp.workdps(60):
        oracle = closed(fm.Mp(), c, x, van=van)
    check = second(c, x, van=van)
    with mp.workdps(60):
        if any(abs(a - z) > mp.mpf("1e-40") * max(abs(a), 1)
               for a, z in zip(oracle, check, strict=True)):
            msg = f"O/S mismatch: {cid} {x}"
            raise ValueError(msg)
        mirror = closed(fm.F64(), c, x, van=van)
        if stability:
            oracle = [1 + mp.mpf(x) * check[0]]
            mirror = [1 + np.float64(x) * mirror[0]]
        os = [float(v) for v in oracle]
    ys = [float(np.float32(v)) if narrow else float(v) for v in mirror]
    return cid, x, os, ys, max(1.0, *map(abs, os))


def generate(date: str) -> None:
    """Verify O/S, measure tolerances per function and type, then emit all rows."""
    cases: dict[int, fm.Case] = {}
    for line in (ROOT / "tests/fixtures/cases.tsv").read_text().splitlines():
        if line.startswith(("#", "case")):
            continue
        cid, field, values = line.split("\t")
        cases.setdefault(int(cid), {})[field] = [float(v) for v in values.split(",")
                                               if v != "-"]
    for narrow, suffix, eps in ((False, "", 2**-52), (True, "_f32", 2**-23)):
        lines = [
            (f"# generator: tools/oracle/gen_binary_dx.py 1.0; {date}; "
            f"Python {platform.python_version()}; mp {mp.__version__}; np {np.__version__}"),
            f"# type: {'float32' if narrow else 'float64'}; inputs rounded to float32",
            ("# O: hand derivatives/60 dps; S: formulas.py ln_gamma diff/250 dps h=1e-150; "
            "agree 1e-40 scale; stability reference=1+x1*S_1"),
            ("# bound=k eps scale; scale=max(max|o|,1); eps=2^-52/2^-23; "
            "k=least power of 2 >=16 and >=4*max F64 error/(eps scale); f32 rounds F64"),
            "function\tcase\tt\tx\tbad\terror\to\tscale\tk",
        ]
        for van in (False, True):
            points = [(cid, x) for cid in range(501, 506)
                      for x in (0, 0.1, 0.3, 0.5, 0.7, 0.9, 1)]
            if not van:
                points += [(cid, 0.3) for cid in (510, 511, 512)]
            for stability in (False, True):
                key = ("van_laar" if van else "margules") + (
                    "_stability" if stability else "_ln_gamma_dx")
                rows = []
                for cid, raw in points:
                    x = float(np.float32(raw))
                    rows.append(reference(cases[cid], x, van=van, stability=stability,
                                          narrow=narrow, cid=cid))
                worst = max(abs(y - o) / (eps * s) for _, _, os, ys, s in rows
                            for o, y in zip(os, ys, strict=True))
                k = max(16, 2 ** math.ceil(math.log2(max(1, 4 * worst))))
                for cid, x, os, _, scale in rows:
                    lines.append("\t".join([key, str(cid), "-", repr(x), "-", "-",
                                            ",".join(map(repr, os)), repr(scale), str(k)]))
                errors = [(cid, 0.3, "a12" if cid == 513 else "a21")
                          for cid in range(510 if van else 513, 515)]
                errors += [(501, x, "x1") for x in (-0.1, 1.1, math.nan, math.inf, -math.inf)]
                for cid, x, name in errors:
                    lines.append("\t".join([key, str(cid), "-", repr(x), "-",
                                            f"InvalidInput:{name}", "-", "-", "-"]))
        (ROOT / f"tests/data/binary_dx{suffix}.tsv").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    generate(parser.parse_args().date)
