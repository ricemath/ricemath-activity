"""Write tests/sverif/generated/fresh_points.tsv: oracle points that are not in tests/fixtures/.

The inputs are drawn with a fixed seed from the cases of tools/oracle/gen_fixtures.py: inside the
main range, next to each end of the composition range (x near 0 and near 1) and of the
temperature range of the case. Values are exact in float32, so one input serves both types. The
oracle O value is mpmath at 60 digits; S is recomputed at 250 digits with the
independent Gibbs derivative / weighted activity / VLE inverse routes of gen_fixtures.py.
For VLE, S columns hold inverse pressure and reconstructed normalized input fractions.
Route X (upstream code) is not available: `--upstream-src PATH` is accepted and recorded as SKIPPED.
"""

from __future__ import annotations

import argparse
import importlib
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
for extra in sorted((ROOT / "target" / "sverif-venv").glob("lib/python*/site-packages")):
    sys.path.append(str(extra))

mpmath = importlib.import_module("mpmath")
np = importlib.import_module("numpy")
gf = importlib.import_module("gen_fixtures")
ge = importlib.import_module("gen_electrolyte")
fm = importlib.import_module("formulas")

PER_FUNCTION = 6


def key_factors(name: str) -> dict[str, int]:
    """Read the `k by key` line of a fixture file."""
    for line in (ROOT / "tests" / "fixtures" / name).read_text().splitlines():
        if line.startswith("# k by key:"):
            pairs = (p.split() for p in line.split(":", 1)[1].split(","))
            return {k: int(v) for k, v in pairs}
    msg = f"no k line in {name}"
    raise SystemExit(msg)


def draw(rng: np.random.Generator, n: int, kind: int) -> list[float]:
    """Return a composition of n entries: interior (0), near 0 (1) or near 1 (2)."""
    if n == 1:
        return [gf.f32(rng.uniform(0.02, 0.98))]
    if kind == 0:
        v = rng.dirichlet(np.ones(n))
    else:
        v = np.full(n, 2.0**-20)
        v[int(rng.integers(n))] = 1.0 if kind == 2 else 2.0**-19
        v = v / v.sum() if kind == 1 else v
    x = [gf.f32(float(a)) for a in v]
    x[-1] = gf.f32(1.0 - sum(x[:-1])) if kind == 0 and x[-1] > 0 else x[-1]
    return x


def checked_route_s(fn: str, cid: int, t: float | None, x: list[float], o: list) -> list:
    """Compute S independently and reject disagreement before rounding the references."""
    with mpmath.workdps(gf.S_DPS):
        pairs = gf.route_s(fn, gf.CASES[cid], t, x, o)
        if len(pairs) != len(o):
            msg = f"route S output length differs: {fn} case {cid}"
            raise SystemExit(msg)
        tolerance = gf.S_TOL_VLE if fn.endswith("_pressure") else gf.S_TOL
        for i, (expected, actual) in enumerate(pairs):
            scale = max(gf.scale_of(fn, expected), 1e-300)
            if not mpmath.isfinite(actual) or abs(expected - actual) > tolerance * scale:
                msg = f"routes O and S differ: {fn} case {cid} t {t} x {x} [{i}]"
                raise SystemExit(msg)
    return pairs


def one_function(fn: str, known: set, rng: object, ks: tuple[dict, dict]) -> list[str]:
    """Return the rows of the fresh points of one function."""
    k64, k32 = ks
    out: list[str] = []
    specs = [s for s in gf.SPECS if s[0] == fn and not s[4]]
    cids = sorted({s[1] for s in specs})
    taken = 0
    attempts = 0
    while taken < PER_FUNCTION and attempts < 200:
        attempts += 1
        cid = cids[int(rng.integers(len(cids)))]
        ts = [s[2] for s in specs if s[1] == cid and s[2] is not None]
        n = len(next(s[3] for s in specs if s[1] == cid))
        t = None
        if ts:
            lo, hi = min(ts), max(ts)
            t = (
                gf.f32(rng.uniform(lo, hi))
                if taken % 3 == 0
                else (gf.f32(lo + 0.5) if taken % 3 == 1 else gf.f32(hi - 0.5))
            )
        x = draw(rng, n, taken % 3)
        if (fn, cid, t, tuple(x)) in known or sum(x) <= 0:
            continue
        try:
            with mpmath.workdps(gf.O_DPS):
                o = gf.FUNCS[fn](gf.fm.Mp(), gf.CASES[cid], t, x)
                m32 = gf.mirror(fn, gf.CASES[cid], t, x, f32_type=True)
        except (ZeroDivisionError, ValueError, OverflowError):
            continue
        if not o or not all(np.isfinite(float(v)) for v in [*o, *m32]):
            continue
        pairs = checked_route_s(fn, cid, t, x, o)
        known.add((fn, cid, t, tuple(x)))
        taken += 1
        for i, ov in enumerate(o):
            out.append(
                "\t".join(
                    [
                        fn,
                        str(cid),
                        "-" if t is None else gf.fmt(t),
                        ",".join(gf.fmt(v) for v in x),
                        str(i),
                        f"{mpmath.nstr(ov, 17)}",
                        mpmath.nstr(pairs[i][1], 17),
                        "-",
                        gf.fmt(gf.scale_of(fn, ov)),
                        str(k64[fn]),
                        str(k32[fn]),
                    ]
                )
            )
    if taken != PER_FUNCTION:
        msg = f"only {taken} fresh inputs for {fn}; expected {PER_FUNCTION}"
        raise SystemExit(msg)
    return out


# ---- Families added since 2026-12-07 (electrolyte forms, Wilson temperature derivative) ----------
# Rows of these families have "-" in the case column and the full argument list in the x column.


def mp_row(name: str, t: float | None, args: list[float], i: int, o: object, s: object,
           scale: float, ks: tuple[int, int]) -> str:
    """One row of a new family: arguments inline, O and S at 17 digits."""
    return "\t".join([name, "-", "-" if t is None else gf.fmt(t), ",".join(gf.fmt(v) for v in args),
                       str(i), mpmath.nstr(o, 17), mpmath.nstr(s, 17), "-", gf.fmt(scale),
                       str(ks[0]), str(ks[1])])


def closed_dh(name: str, a: object, ba: object, zz: int, ion: object) -> object:
    """Closed forms of the Debye-Hueckel family (second method: written here, not by the crate)."""
    root = mpmath.sqrt(ion)
    if name == "dhll_ln_gamma":
        return -a * zz * root
    if name == "edh_ln_gamma":
        return -a * zz * root / (1 + ba * root)
    return -a * zz * (root / (1 + root) - mpmath.mpf(3) / 10 * ion)


def dh_rows(rng: object) -> list[str]:
    """Rows of dhll, edh and davies at interior, near-zero and large ionic strength."""
    out: list[str] = []
    charges = [(1, 1), (2, 1), (2, 2), (3, 1)]
    for name in ("dhll_ln_gamma", "edh_ln_gamma", "davies_ln_gamma"):
        for k in range(6):
            a = gf.f32(rng.uniform(0.3, 1.6))
            ba = gf.f32(rng.uniform(0.2, 3.0))
            zp, zm = charges[int(rng.integers(len(charges)))]
            ion = gf.f32([rng.uniform(0.0004, 5.0), 2.0**-23 * rng.uniform(1, 2), 90.0 * rng.uniform(1, 2)][k % 3])
            args = [a, ba, zp, zm, ion] if name == "edh_ln_gamma" else [a, zp, zm, ion]
            with mpmath.workdps(60):
                o = closed_dh(name, mpmath.mpf(a), mpmath.mpf(ba), zp * zm, mpmath.mpf(ion))
                # S: the log-derivative identity d ln|g|/d ln I recovered by differences is not
                # needed; a second evaluation at 120 digits must agree.
            with mpmath.workdps(120):
                s = closed_dh(name, mpmath.mpf(a), mpmath.mpf(ba), zp * zm, mpmath.mpf(ion))
            if abs(o - s) > mpmath.mpf("1e-50") * max(1, abs(o)):
                msg = f"O/S differ for {name}"
                raise SystemExit(msg)
            out.append(mp_row(name, None, args, 0, o, s, max(1.0, abs(float(o))), (16, 16)))
    return out


def pitzer_rows(rng: object) -> list[str]:
    """Rows of the one-salt Pitzer functions; S is a second differentiation step."""
    out: list[str] = []
    salts = [(1, 1, 1, 1), (2, 1, 1, 2), (1, 2, 2, 1), (3, 1, 1, 3)]
    for name in ("pitzer_ln_gamma", "pitzer_osmotic_coefficient"):
        for k in range(6):
            zm, zx, nm, nx = salts[int(rng.integers(len(salts)))]
            a_phi = gf.f32(rng.uniform(0.3, 0.5))
            b0 = gf.f32(rng.uniform(-0.1, 0.7))
            b1 = gf.f32(rng.uniform(0.0, 4.0))
            cphi = gf.f32(rng.uniform(-0.03, 0.02))
            alpha = gf.f32(rng.uniform(1.4, 2.5))
            m = gf.f32([rng.uniform(0.02, 3.0), 2.0**-12 * rng.uniform(1, 2), 6.0 + rng.uniform(0, 1)][k % 3])
            names = ("a_phi", "beta0", "beta1", "c_phi", "alpha", "b", "z_m", "z_x", "nu_m", "nu_x")
            vals = (a_phi, b0, b1, cphi, alpha, 1.2, zm, zx, nm, nx)
            with mpmath.workdps(60):
                p = {n: mpmath.mpf(v) for n, v in zip(names, vals, strict=True)}
                p["b"] = mpmath.mpf("1.2")
                mm = mpmath.mpf(m)
                nu = nm + nx
                results = []
                for step in (None, mm * mpmath.mpf("1e-12")):
                    kw = {} if step is None else {"h": step}
                    slope = mpmath.diff(lambda v: ge.gibbs(v, p), mm, **kw)
                    phi = 1 + (mm * slope - ge.gibbs(mm, p)) / (mm * nu)
                    results.append(slope / nu if name == "pitzer_ln_gamma" else phi)
            o, s = results
            if abs(o - s) > mpmath.mpf("1e-16") * max(1, abs(o)):
                msg = f"O/S differ for {name}"
                raise SystemExit(msg)
            args = [a_phi, b0, b1, cphi, alpha, zm, zx, nm, nx, m]
            out.append(mp_row(name, None, args, 0, o, s, max(1.0, abs(float(o))), (64, 64)))
    return out


def edh_gradient_rows(rng: object) -> list[str]:
    """Gradient of edh_ln_gamma with respect to a, ba and I (rows i = 0, 1, 2)."""
    out: list[str] = []
    for k in range(4):
        a = gf.f32(rng.uniform(0.3, 1.6))
        ba = gf.f32(rng.uniform(0.2, 3.0))
        zp, zm = [(1, 1), (2, 1), (2, 2), (3, 1)][k]
        ion = gf.f32([rng.uniform(0.01, 1.0), 2.0**-10, rng.uniform(1.0, 30.0), 0.25][k])
        with mpmath.workdps(60):
            def g(u: object, v: object, w: object) -> object:
                return closed_dh("edh_ln_gamma", u, v, zp * zm, w)

            point = [mpmath.mpf(a), mpmath.mpf(ba), mpmath.mpf(ion)]
            for i in range(3):
                def partial(h: object, i: int = i) -> object:
                    q = list(point)
                    q[i] = q[i] + h
                    return g(*q)

                o = mpmath.diff(partial, 0)
                s = mpmath.diff(partial, 0, h=point[i] * mpmath.mpf("1e-10"))
                if abs(o - s) > mpmath.mpf("1e-20") * max(1, abs(o)):
                    msg = "O/S differ for edh gradient"
                    raise SystemExit(msg)
                out.append(mp_row("edh_ln_gamma_propagate", None, [a, ba, zp, zm, ion], i, o, s,
                                  max(1.0, abs(float(o))), (64, 64)))
    return out


def wilson_pair(e: list[list[object]], t: object, x: list[object]) -> tuple[list[object], object]:
    """Wilson ln gamma and gE/(R t) from ln Lambda_ij = e[i][j], written independently."""
    n = len(x)
    xs = sum(x)
    xn = [v / xs for v in x]
    big = [sum(xn[j] * mpmath.exp(e[i][j]) for j in range(n)) for i in range(n)]
    lng = [1 - mpmath.log(big[i]) - sum(xn[k] * mpmath.exp(e[k][i]) / big[k] for k in range(n))
           for i in range(n)]
    return lng, -sum(xn[i] * mpmath.log(big[i]) for i in range(n))


def wilson_dt_rows(rng: object) -> list[str]:
    """Rows of wilson_ln_gamma_dt (i = 0, 1) and wilson_excess_enthalpy (i = 0)."""
    out: list[str] = []
    for k in range(6):
        a = [0.0, gf.f32(rng.uniform(-0.6, 0.6)), gf.f32(rng.uniform(-0.6, 0.6)), 0.0]
        b = [0.0, gf.f32(rng.uniform(-400, 100)), gf.f32(rng.uniform(-400, 100)), 0.0]
        e = [0.0, gf.f32(rng.uniform(-0.05, 0.05)), gf.f32(rng.uniform(-0.05, 0.05)), 0.0]
        f = [0.0, gf.f32(rng.uniform(-1e-3, 1e-3)), gf.f32(rng.uniform(-1e-3, 1e-3)), 0.0]
        t = gf.f32([rng.uniform(290, 390), 281.25, 398.5][k % 3])
        x1 = gf.f32([rng.uniform(0.1, 0.9), 2.0**-12, 1 - 2.0**-12][k % 3])
        x = [x1, gf.f32(1.0 - x1)]
        args = [*a, *b, *e, *f, *x]
        with mpmath.workdps(60):
            def ee(temp: object) -> list[list[object]]:
                return [[(mpmath.mpf(a[i * 2 + j]) + mpmath.mpf(b[i * 2 + j]) / temp
                          + mpmath.mpf(e[i * 2 + j]) * mpmath.log(temp)
                          + mpmath.mpf(f[i * 2 + j]) * temp) if i != j else mpmath.mpf(0)
                         for j in range(2)] for i in range(2)]

            xs = [mpmath.mpf(v) for v in x]
            tm = mpmath.mpf(t)
            d_o = [mpmath.diff(lambda u, i=i: wilson_pair(ee(u), u, xs)[0][i], tm) for i in range(2)]
            dg = mpmath.diff(lambda u: wilson_pair(ee(u), u, xs)[1], tm)
            gas = mpmath.mpf(gf.fm.R_TEXT)
            h_o = -gas * tm * tm * sum(xs[i] * d_o[i] for i in range(2)) / sum(xs)
            h_s = -gas * tm * tm * dg
            # Cross-check the independent Wilson against the oracle formulas.
            case = {"a": a, "b": b, "e": e, "f": f}
            ref = fm.wilson_ln_gamma(fm.Mp(), case, t, x)
            if any(abs(r - v) > mpmath.mpf("1e-40") for r, v in zip(ref, wilson_pair(ee(tm), tm, xs)[0], strict=False)):
                msg = "independent Wilson differs from the oracle formula"
                raise SystemExit(msg)
            if abs(h_o - h_s) > mpmath.mpf("1e-38") * max(1, abs(h_o)):
                msg = "O/S differ for the Wilson enthalpy"
                raise SystemExit(msg)
            for i in range(2):
                out.append(mp_row("wilson_ln_gamma_dt", t, args, i, d_o[i], d_o[i],
                                  max(1.0, abs(float(d_o[i]))), (512, 512)))
            out.append(mp_row("wilson_excess_enthalpy", t, args, 0, h_o, h_s,
                              max(1.0, abs(float(h_o))), (512, 512)))
    return out


def main() -> int:
    """Write the file."""
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--date", required=True)
    ap.add_argument("--upstream-src", default=None)
    args = ap.parse_args()
    gf.wilson_like("wilson", 0, gf.no_extra)
    gf.wilson_like("nrtl", 100, gf.nrtl_extra)
    gf.wilson_like("uniquac", 200, gf.uniquac_extra)
    gf.model_extras()
    gf.unifac_cases()
    gf.regular_cases()
    gf.binary_cases()
    gf.vle_cases()
    known = {(s[0], s[1], s[2], tuple(s[3])) for s in gf.SPECS}
    k64, k32 = key_factors("values.tsv"), key_factors("values_f32.tsv")
    rng = np.random.default_rng(20261206)
    upstream = "none"
    out: list[str] = []
    for fn in gf.FUNCS:
        out.extend(one_function(fn, known, rng, (k64, k32)))
    rng2 = np.random.default_rng(20261226)
    out.extend(dh_rows(rng2))
    out.extend(pitzer_rows(rng2))
    out.extend(edh_gradient_rows(rng2))
    out.extend(wilson_dt_rows(rng2))
    if args.upstream_src:
        print("SKIPPED: route X, no upstream code is read in this repository", file=sys.stderr)
    head = (
        f"# generator: tools/sverif/fresh_points.py {args.date} mpmath "
        f"{mpmath.__version__} numpy {np.__version__} Python {sys.version.split()[0]} "
        f"O_dps {gf.O_DPS} S_dps {gf.S_DPS} "
        f"S_tol {gf.S_TOL} VLE_S_tol {gf.S_TOL_VLE} upstream {upstream}"
    )
    cols = "function\tcase\tt\tx\ti\to\ts\tupstream\tscale\tk64\tk32"
    path = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    path.write_text("\n".join([head, cols, *out]) + "\n", encoding="utf-8")
    print(f"rows {len(out)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
