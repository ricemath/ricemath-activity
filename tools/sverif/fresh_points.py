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
