"""Generate UNIQUAC composition matrices: closed form O, central difference S, F64 bounds."""

from __future__ import annotations

import argparse
import math
import pathlib
import platform
import sys

import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import formulas as fm

# Share the oracle backend's mpmath module and working-precision context.
mp = fm.mpmath
ROOT = pathlib.Path(__file__).resolve().parents[2]


def closed(b: fm.Backend, c: fm.Case, t: float, x: list[float]) -> list[fm.Num]:
    """Differentiate the module-doc formula, holding tau fixed."""
    xn, r, q, phi, th, theta, tau, big_t = fm.uniquac_parts(b, c, t, x)
    n = len(x)
    one, five = b.num(1.0), b.num(5.0)
    rbar, qbar, big_l = b.num(0.0), b.num(0.0), b.num(0.0)
    ell = [five * (r[i] - q[i]) - (r[i] - one) for i in range(n)]
    for j in range(n):
        rbar, qbar = rbar + xn[j] * r[j], qbar + xn[j] * q[j]
        big_l = big_l + xn[j] * ell[j]
    out = []
    for i in range(n):
        for k in range(n):
            dth = [(b.num(float(j == k)) * q[j] - theta[j] * q[k]) / qbar for j in range(n)]
            dt = []
            for m in range(n):
                acc = b.num(0.0)
                for j in range(n):
                    acc = acc + dth[j] * tau(j, m)
                dt.append(acc)
            dphi = -phi[i] * ((r[k] - rbar) / rbar)
            dthi = -th[i] * ((q[k] - qbar) / qbar)
            dl = ell[k] - big_l
            comb = ((dphi / phi[i] + (five * q[i]) * (dthi / th[i] - dphi / phi[i]))
                    - dphi * big_l) - phi[i] * dl
            acc = dt[i] / big_t[i]
            for j in range(n):
                first = (dth[j] * tau(i, j)) / big_t[j]
                second = ((theta[j] * tau(i, j)) * dt[j]) / (big_t[j] * big_t[j])
                acc = acc + (first - second)
            out.append(comb - q[i] * acc)
    return out


def second(c: fm.Case, t: float, x: list[float]) -> list[fm.Num]:
    """Route S: central differences of activity logarithms in mole amounts."""
    with mp.workdps(250):
        h, xs = mp.mpf("1e-150"), [mp.mpf(v) for v in x]
        n, tot = len(x), sum(xs)

        def lng(k: int, sign: int) -> list[fm.Num]:
            return fm.uniquac_ln_gamma(fm.Mp(), c, t,
                                       [v + (sign * h if j == k else 0) for j, v in enumerate(xs)])

        diffs = [[tot * (u - d) / (2 * h) for u, d in zip(lng(k, 1), lng(k, -1), strict=True)]
                 for k in range(n)]
        return [diffs[k][i] for i in range(n) for k in range(n)]


def generate(date: str) -> None:
    """Read existing cases, verify O/S, and emit both types with measured bounds."""
    cases: dict[int, fm.Case] = {}
    for line in (ROOT / "tests/fixtures/cases.tsv").read_text().splitlines():
        if line.startswith(("#", "case")):
            continue
        cid, field, values = line.split("\t")
        cases.setdefault(int(cid), {})[field] = [float(v) for v in values.split(",")
                                               if v != "-"]
    points = [(201, [v, 1 - v]) for v in (0, 0.3, 1)] + [(201, [3, 7])]
    points += [(202, x) for x in ([1 / 3] * 3, [0.2, 0.3, 0.5], [0, 0.5, 0.5])]
    points += [(205, [1, 2, 3, 4, 5, 6])]
    points += [(240, x) for x in ([0.3, 0.7], [0.5, 0.5], [0, 1])]
    rows = []
    for cid, raw in points:
        t, x = (330.0 if cid == 202 else 300.0), [float(np.float32(v)) for v in raw]
        with mp.workdps(60):
            oracle = closed(fm.Mp(), cases[cid], t, x)
        check = second(cases[cid], t, x)
        with mp.workdps(60):
            scale = max(1, *[abs(v) for v in oracle])
            if any(abs(a - z) > mp.mpf("1e-40") * scale
                   for a, z in zip(oracle, check, strict=True)):
                msg = f"O/S mismatch: {cid} {x}"
                raise ValueError(msg)
        rows.append((cid, t, x, [float(v) for v in oracle],
                     closed(fm.F64(), cases[cid], t, x), float(scale)))
    errors = [(250, 300, [1, 1], "-", "InvalidInput:r"), (252, 300, [1, 1], "-", "InvalidInput:q"),
              (201, 0, [1, 1], "-", "InvalidInput:t"), (201, 300, [0, 0], "-", "InvalidInput:x"),
              (226, 300, [1, 1], "-", "InvalidInput:work"),
              (227, 300, [1, 1], "-", "InvalidInput:out"), (206, 300, [0.5, 0.5], "-", "NoValue")]
    dest = ROOT / "tests/data"
    dest.mkdir(exist_ok=True)
    for narrow, suffix, eps in ((False, "", 2**-52), (True, "_f32", 2**-23)):
        worst = max(abs((float(np.float32(y)) if narrow else float(y)) - o) / (eps * s)
                    for _, _, _, os, ys, s in rows for o, y in zip(os, ys, strict=True))
        k = max(16, 2 ** math.ceil(math.log2(max(1, 4 * worst))))
        versions = f"python {platform.python_version()}; mpmath {mp.__version__}; "
        lines = [(f"# generator: tools/oracle/gen_uniquac_dn.py 1.0; date {date}; "
                  f"{versions}numpy {np.__version__}"),
            f"# type: {'float32' if narrow else 'float64'}; inputs rounded to float32",
            "# O: closed form at 60 digits; S: ln_gamma central difference, 1e-150, 250 digits",
            "# row-major; |y-o| <= k eps scale; scale=max(max|o|,1); O/S <= 1e-40 scale",
            "# k: power of two >= max(16,4 mirror errors); change: invalid-input mutation",
            "function\tcase\tt\tx\tchange\terror\to\tscale\tk",
        ]
        for cid, t, x, os, _, scale in rows:
            fields = ["uniquac_ln_gamma_dn", str(cid), str(t), ",".join(map(repr, x)), "-", "-",
                      ",".join(map(repr, os)), repr(scale), str(k)]
            lines.append("\t".join(fields))
        for cid, t, x, change, error in errors:
            lines.append("\t".join(["uniquac_ln_gamma_dn", str(cid), str(t),
                                    ",".join(map(str, x)), change, error, "-", "-", "-"]))
        (dest / f"uniquac_dn{suffix}.tsv").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    generate(parser.parse_args().date)
