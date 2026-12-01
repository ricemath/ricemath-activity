"""Write tests/fixtures/{cases.tsv, values.tsv, values_f32.tsv, MANIFEST}.

Run from the repository root with the oracle environment (mpmath and numpy):

    nice -n 10 <oracle python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Route O: the formulas of `formulas.py` in mpmath at 60 digits, rounded to float64.
Route S: an independent computation at 100 digits; the generator stops when it disagrees.
  ln_gamma: the numerical derivative (mpmath.diff) of N gE/RT by the amount N_i, from the
  closed form of gE (UNIFAC: the group form of gE, which does not use ln Gamma_k);
  gibbs_excess: sum_i x_i ln g_i of the closed forms of ln g; bubble_pressure: the dew point
  of the bubble y gives back p and x; dew_pressure: the bubble point of the dew x gives back
  p and y.
Mirror: the same formulas in numpy float64 in the operation order of the module docs; it sets
  the tolerance factor k of each key and type, and a non-finite mirror result is a NoValue row.
Every input number is rounded to float32 first, so both types read the same cases.
"""

from __future__ import annotations

import argparse
import hashlib
import math
import pathlib
import platform
import sys
from typing import TYPE_CHECKING, Any

import mpmath
import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import formulas as fm

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

VERSION = "1.0"
ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
FIX = ROOT / "tests" / "fixtures"
EPS64 = 2.0**-52
EPS32 = 2.0**-23
O_DPS = 60
S_DPS = 250
S_STEP = "1e-150"
S_TOL = 1e-40
S_TOL_VLE = 1e-30


def f32(v: float) -> float:
    """Round to the nearest float32 value (as a Python float)."""
    return float(np.float32(v))


def vec(*vals: float) -> list[float]:
    """Return the float32 values of `vals`."""
    return [f32(v) for v in vals]


def square(n: int, off: dict[tuple[int, int], float]) -> list[float]:
    """Return a row-major n x n matrix with 0 on the diagonal and the given entries."""
    m = [0.0] * (n * n)
    for (i, j), v in off.items():
        m[i * n + j] = f32(v)
    return m


def rand_square(rng: np.random.Generator, n: int, lo: float, hi: float) -> list[float]:
    """Return a random n x n matrix with 0 on the diagonal (test input)."""
    return square(
        n, {(i, j): float(rng.uniform(lo, hi)) for i in range(n) for j in range(n) if i != j}
    )


RNG = np.random.default_rng(20261201)
CASES: dict[int, fm.Case] = {}
SPECS: list[tuple[str, int, float | None, list[float], str | None]] = []


def case(cid: int, **fields: list[float]) -> int:
    """Add a case (field values must already be float32 values)."""
    if cid in CASES:
        msg = f"case {cid} twice"
        raise ValueError(msg)
    CASES[cid] = dict(fields)
    return cid


def rows(
    fns: Sequence[str], cid: int, ts: Sequence[float | None], xs: Sequence[list[float]]
) -> None:
    """Add a value spec for each function, temperature and composition."""
    SPECS.extend(
        (fn, cid, None if t is None else f32(t), vec(*x), None)
        for fn in fns
        for t in ts
        for x in xs
    )


def err(fns: Sequence[str], cid: int, t: float | None, x: list[float], code: str) -> None:
    """Add an error spec for each function."""
    SPECS.extend((fn, cid, None if t is None else f32(t), vec(*x), code) for fn in fns)


def sweep() -> list[list[float]]:
    """Return the binary composition sweep (x1, 1 - x1) with the hard cases."""
    x1s = [0.0, 1e-30, 1e-8, 0.001, 0.1, 0.3, 0.5, 0.7, 0.9, 0.999, 1.0]
    out = [[a, f32(1.0 - f32(a))] for a in x1s]
    return [*out, [3.0, 7.0], [1e-20, 3e-20], [1e20, 2e20]]


TERNARY = [
    [1.0 / 3, 1.0 / 3, 1.0 / 3],
    [0.2, 0.3, 0.5],
    [0.0, 0.5, 0.5],
    [1.0, 0.0, 0.0],
    [0.001, 0.001, 0.998],
    [2.0, 5.0, 1.0],
]


def rand_x(n: int, count: int) -> list[list[float]]:
    """Return random compositions; the first has a 0 entry (test input)."""
    out = []
    for c in range(count):
        x = [float(v) for v in RNG.uniform(0.0, 1.0, n)]
        if c == 0:
            x[n // 2] = 0.0
        out.append(x)
    return out


def bad_inputs(fns: Sequence[str], cid: int, t_ok: float, n: int) -> None:
    """Add the error rows of t and x for a model case with n components."""
    good = [1.0] * n
    for t in (0.0, -5.0, math.nan, math.inf):
        err(fns, cid, t, good, "InvalidInput:t")
    err(fns, cid, t_ok, [1.0] * (n + 1), "InvalidInput:x")
    err(fns, cid, t_ok, [-0.1] + [1.0] * (n - 1), "InvalidInput:x")
    err(fns, cid, t_ok, [0.0] * n, "InvalidInput:x")
    err(fns, cid, t_ok, [math.nan] + [1.0] * (n - 1), "InvalidInput:x")
    err(fns, cid, t_ok, [math.inf] + [1.0] * (n - 1), "InvalidInput:x")


def wilson_like(prefix: str, base: int, extra: Callable[[int], dict[str, list[float]]]) -> None:
    """Add the cases and rows of a model with an n x n interaction (Wilson, NRTL, UNIQUAC)."""
    fns = [f"{prefix}_ln_gamma", f"{prefix}_gibbs_excess"]
    lng = fns[:1]
    tern_t = {
        "a": square(3, {(0, 1): 0.2, (0, 2): -0.1, (1, 0): 0.3, (1, 2): 0.05, (2, 0): -0.4,
                        (2, 1): 0.1}),
        "b": square(3, {(0, 1): -200, (0, 2): 100, (1, 0): -50, (1, 2): -300, (2, 0): 150,
                        (2, 1): -80}),
        "e": square(3, {(0, 1): 0.01, (0, 2): -0.02, (1, 0): 0.03, (1, 2): 0.01, (2, 0): -0.01,
                        (2, 1): 0.02}),
        "f": square(3, {(0, 1): 1e-4, (0, 2): -2e-4, (1, 0): 5e-5, (1, 2): 1e-4, (2, 0): -1e-4,
                        (2, 1): 2e-4}),
    }
    c1 = case(base + 1, n=[2.0], a=square(2, {(0, 1): -0.3, (1, 0): 0.2}),
              b=square(2, {(0, 1): -150, (1, 0): -420}), **extra(2))
    rows(fns, c1, [250.0, 298.15, 350.0, 450.0], sweep())
    c2 = case(base + 2, n=[3.0], **tern_t, **extra(3))
    rows(fns, c2, [300.0, 400.0], TERNARY)
    c3 = case(base + 3, n=[2.0], a=square(2, {(0, 1): -6.0, (1, 0): -4.0}), **extra(2))
    rows(fns, c3, [300.0], sweep())
    c4 = case(base + 4, n=[1.0], a=[0.0], **extra(1))
    rows(fns, c4, [300.0], [[1.0], [5.0]])
    c5 = case(base + 5, n=[6.0], a=rand_square(RNG, 6, -1.0, 1.0),
              b=rand_square(RNG, 6, -300.0, 300.0), **extra(6))
    rows(fns, c5, [320.0], rand_x(6, 5))
    c6 = case(base + 6, n=[2.0], a=square(2, {(0, 1): 800.0}), **extra(2))
    rows(fns, c6, [300.0], [[0.5, 0.5], [1.0, 0.0]])
    c7 = case(base + 7, n=[2.0], b=square(2, {(0, 1): -100, (1, 0): -200}), **extra(2))
    rows(fns, c7, [350.0], sweep()[::3])
    good2 = extra(2)
    two = {"n": [2.0], "a": square(2, {(0, 1): 0.1})}
    err(fns, case(base + 20, n=[2.0], a=[0.0, 0.1, 0.2], **good2), 300.0, [1, 1],
        "InvalidInput:a")
    err(fns, case(base + 21, n=[2.0], a=[0.1, 0.0, 0.0, 0.0], **good2), 300.0, [1, 1],
        "InvalidInput:a")
    err(fns, case(base + 22, n=[2.0], b=[0.0, math.nan, 0.0, 0.0], **good2), 300.0, [1, 1],
        "InvalidInput:b")
    err(fns, case(base + 23, n=[2.0], e=[0.0, math.inf, 0.0, 0.0], **good2), 300.0, [1, 1],
        "InvalidInput:e")
    err(fns, case(base + 24, n=[2.0], f=[0.0, 0.0, 0.0], **good2), 300.0, [1, 1],
        "InvalidInput:f")
    err(fns, case(base + 25, n=[0.0], **extra(0)), 300.0, [], "InvalidInput:n")
    err(lng, case(base + 26, **two, work=[1.0], **good2), 300.0, [1, 1], "InvalidInput:work")
    err(lng, case(base + 27, **two, out=[3.0], **good2), 300.0, [1, 1], "InvalidInput:out")
    bad_inputs(fns, c1, 300.0, 2)


def no_extra(_n: int) -> dict[str, list[float]]:
    """Wilson has no parameter besides the interaction."""
    return {}


def nrtl_extra(n: int) -> dict[str, list[float]]:
    """NRTL: alpha = 0.3 off the diagonal (0.2 and 0.47 in the ternary)."""
    if n == 3:
        return {"alpha": square(3, {(0, 1): 0.2, (1, 0): 0.2, (0, 2): 0.47, (2, 0): 0.47,
                                    (1, 2): 0.3, (2, 1): 0.25})}
    return {"alpha": square(n, {(i, j): 0.3 for i in range(n) for j in range(n) if i != j})}


def uniquac_extra(n: int) -> dict[str, list[float]]:
    """UNIQUAC: r and q of each component (test inputs)."""
    r = [2.1055, 0.92, 3.2, 1.5, 4.0, 2.6][:n]
    q = [1.972, 1.4, 2.8, 1.4, 3.3, 2.2][:n]
    return {"r": vec(*r), "q": vec(*q)}


def model_extras() -> None:
    """Add the model-specific cases of NRTL and UNIQUAC."""
    fns = ["nrtl_ln_gamma", "nrtl_gibbs_excess"]
    c = case(140, n=[2.0], a=square(2, {(0, 1): 4.0, (1, 0): 6.0}),
             alpha=square(2, {(0, 1): 0.2, (1, 0): 0.2}))
    rows(fns, c, [300.0], sweep())
    c = case(141, n=[2.0], a=square(2, {(0, 1): -3.0, (1, 0): -2.0}), alpha=[0.0] * 4)
    rows(fns, c, [300.0], sweep()[::2])
    c = case(142, n=[2.0], a=square(2, {(0, 1): -800.0}),
             alpha=square(2, {(0, 1): 1.0, (1, 0): 1.0}))
    rows(fns, c, [300.0], [[0.5, 0.5]])
    good = {"n": [2.0], "a": square(2, {(0, 1): 1.0})}
    err(fns, case(150, **good, alpha=[0.0, 0.3, 0.3]), 300.0, [1, 1], "InvalidInput:alpha")
    err(fns, case(151, **good, alpha=[0.0, -0.3, 0.3, 0.0]), 300.0, [1, 1],
        "InvalidInput:alpha")
    err(fns, case(152, **good, alpha=[0.0, math.nan, 0.3, 0.0]), 300.0, [1, 1],
        "InvalidInput:alpha")
    err(fns[:1], case(153, **good, alpha=[0.0, 0.3, 0.3, 0.0], work=[3.0]), 300.0, [1, 1],
        "InvalidInput:work")
    fns = ["uniquac_ln_gamma", "uniquac_gibbs_excess"]
    c = case(240, n=[2.0], b=square(2, {(0, 1): -50, (1, 0): -300}), r=vec(20.0, 1.0),
             q=vec(16.0, 1.0))
    rows(fns, c, [300.0], sweep())
    good = {"n": [2.0], "a": square(2, {(0, 1): 0.5})}
    err(fns, case(250, **good, r=vec(1.0), q=vec(1.0, 1.0)), 300.0, [1, 1], "InvalidInput:r")
    err(fns, case(251, **good, r=vec(1.0, 0.0), q=vec(1.0, 1.0)), 300.0, [1, 1],
        "InvalidInput:r")
    err(fns, case(252, **good, r=vec(1.0, 1.0), q=[1.0, math.nan]), 300.0, [1, 1],
        "InvalidInput:q")
    err(fns, case(253, **good, r=vec(1.0, 1.0), q=vec(1.0, 1.0, 1.0)), 300.0, [1, 1],
        "InvalidInput:q")


GROUPS = {"R": vec(0.9, 0.67, 1.2, 1.0, 0.92), "Q": vec(0.85, 0.54, 1.1, 1.2, 1.4),
          "main": [0.0, 0.0, 1.0, 2.0, 3.0], "m": [4.0]}
# ln psi_mn = E(m, n) with b = -a_mn (K): the original UNIFAC form exp(-a_mn / t).
A_MN = {(0, 1): 61.0, (1, 0): -35.0, (0, 2): 990.0, (2, 0): 160.0, (0, 3): 1300.0,
        (3, 0): 300.0, (1, 2): 640.0, (2, 1): -25.0, (1, 3): 470.0, (3, 1): 210.0,
        (2, 3): -230.0, (3, 2): 290.0}


def unifac_cases() -> None:
    """Add the cases and rows of both UNIFAC modules (invented test groups, not data)."""
    fns = ["unifac_ln_gamma", "unifac_gibbs_excess", "unifac_dortmund_ln_gamma",
           "unifac_dortmund_gibbs_excess"]
    lng = [fns[0], fns[2]]
    psi = {"b": square(4, {k: -v for k, v in A_MN.items()})}
    psi_t = {"a": square(4, {(0, 1): 0.3, (1, 0): -0.2, (2, 3): 0.5, (3, 2): -0.4}),
             "b": psi["b"], "f": square(4, {(0, 2): -1e-3, (2, 0): 5e-4, (1, 3): 2e-3})}
    nu_a, nu_b, nu_c = [2, 4, 0, 0, 0], [1, 1, 0, 1, 0], [0, 0, 0, 0, 1]
    c = case(301, n=[2.0], nu=vec(*nu_a, *nu_b), **GROUPS, **psi)
    rows(fns, c, [298.15, 350.0], sweep())
    c = case(302, n=[3.0], nu=vec(*nu_a, *nu_b, *nu_c), **GROUPS, **psi)
    rows(fns, c, [300.0, 360.0], TERNARY)
    c = case(303, n=[2.0], nu=vec(2, 0, 0, 0, 0, 0, 3, 0, 0, 0), **GROUPS, **psi)
    rows(fns, c, [300.0], sweep()[::2])
    c = case(304, n=[1.0], nu=vec(*nu_a), **GROUPS, **psi)
    rows(fns, c, [300.0], [[1.0], [4.0]])
    c = case(305, n=[4.0], nu=vec(*nu_a, *nu_b, *nu_c, 3, 5, 1, 1, 0), **GROUPS, **psi)
    rows(fns, c, [330.0], rand_x(4, 4))
    c = case(306, n=[3.0], nu=vec(*nu_a, *nu_b, *nu_c), **GROUPS, **psi_t)
    rows(fns, c, [280.0, 400.0], TERNARY)
    two = vec(*nu_a, *nu_b)
    bad = dict(GROUPS)
    err(fns, case(320, n=[2.0], nu=two, **{**bad, "main": [0.0, 0.0, 1.0, 2.0, 4.0]}, **psi),
        300.0, [1, 1], "InvalidInput:main")
    err(fns, case(321, n=[2.0], nu=vec(2, 4, 0, 0, 0, 1, 1.5, 0, 1, 0), **GROUPS, **psi),
        300.0, [1, 1], "InvalidInput:nu")
    err(fns, case(322, n=[2.0], nu=vec(2, 4, 0, 0, 0, 1, -1, 0, 1, 0), **GROUPS, **psi),
        300.0, [1, 1], "InvalidInput:nu")
    err(fns, case(323, n=[2.0], nu=vec(2, 4, 0, 0, 0, 0, 0, 0, 0, 0), **GROUPS, **psi),
        300.0, [1, 1], "InvalidInput:nu")
    err(fns, case(324, n=[2.0], nu=two, **{**bad, "R": vec(0.9, 0.67, 1.2, 1.0)}, **psi),
        300.0, [1, 1], "InvalidInput:q")
    err(fns, case(325, n=[2.0], nu=two, **{**bad, "Q": vec(0.85, 0.54, 0.0, 1.2, 1.4)}, **psi),
        300.0, [1, 1], "InvalidInput:q")
    err(fns, case(326, n=[2.0], nu=two, **{**bad, "m": [0.0]}, **psi), 300.0, [1, 1],
        "InvalidInput:m")
    err(fns, case(327, n=[0.0], nu=[], **GROUPS, **psi), 300.0, [], "InvalidInput:n")
    err(fns, case(328, n=[2.0], nu=two, **GROUPS, pm=[3.0], b=square(3, {(0, 1): 1.0})), 300.0,
        [1, 1], "InvalidInput:psi")
    err(lng, case(329, n=[2.0], nu=two, **GROUPS, **psi, work=[16.0]), 300.0, [1, 1],
        "InvalidInput:work")
    err(lng, case(330, n=[2.0], nu=two, **GROUPS, **psi, out=[1.0]), 300.0, [1, 1],
        "InvalidInput:out")
    bad_inputs(fns, 301, 300.0, 2)


def regular_cases() -> None:
    """Add the cases and rows of the regular solution (test inputs)."""
    fns = ["regular_ln_gamma", "regular_gibbs_excess", "regular_flory_huggins_ln_gamma",
           "regular_flory_huggins_gibbs_excess"]
    c = case(401, v=vec(8.9e-5, 1.087e-4), delta=vec(18.8e3, 16.8e3))
    rows(fns, c, [250.0, 298.15, 350.0], sweep())
    c = case(402, v=vec(8.9e-5, 1.087e-4, 4.0e-5), delta=vec(18.8e3, 16.8e3, 26.0e3))
    rows(fns, c, [300.0], TERNARY)
    c = case(403, v=vec(1.2e-4), delta=vec(15e3))
    rows(fns, c, [300.0], [[1.0], [2.0]])
    c = case(404, v=vec(5e-5, 2e-4), delta=vec(17e3, 17e3))
    rows(fns, c, [300.0], sweep()[::2])
    c = case(405, v=vec(*RNG.uniform(3e-5, 3e-4, 5)), delta=vec(*RNG.uniform(14e3, 30e3, 5)))
    rows(fns, c, [310.0], rand_x(5, 4))
    err(fns, case(420, v=[], delta=[]), 300.0, [], "InvalidInput:v")
    err(fns, case(421, v=vec(1e-4, 0.0), delta=vec(1e4, 2e4)), 300.0, [1, 1], "InvalidInput:v")
    err(fns, case(422, v=vec(1e-4, 1e-4), delta=vec(1e4, -2e4)), 300.0, [1, 1],
        "InvalidInput:delta")
    err(fns, case(423, v=vec(1e-4, 1e-4), delta=vec(1e4)), 300.0, [1, 1], "InvalidInput:delta")
    err(fns[0::2], case(424, v=vec(1e-4, 1e-4), delta=vec(1e4, 2e4), out=[1.0]), 300.0,
        [1, 1], "InvalidInput:out")
    bad_inputs(fns, 401, 300.0, 2)


def binary_cases() -> None:
    """Add the cases and rows of the Margules and van Laar models."""
    fns = ["margules_ln_gamma", "margules_gibbs_excess", "van_laar_ln_gamma",
           "van_laar_gibbs_excess"]
    x1s = [[v] for v in (0.0, 1e-30, 0.001, 0.25, 0.5, 0.75, 0.999, 1.0)]
    for cid, (a12, a21) in enumerate([(1.2, 0.8), (-0.5, -0.9), (0.0, 0.0), (2.5, 2.5),
                                      (3.0, 0.5)]):
        rows(fns, case(501 + cid, a12=vec(a12), a21=vec(a21)), [None], x1s)
    c = case(510, a12=vec(1.0), a21=vec(-1.0))
    rows(fns[:2], c, [None], x1s[::2])
    err(fns[2:], c, None, [0.5], "InvalidInput:a21")
    err(fns[2:], case(511, a12=vec(1.0), a21=vec(0.0)), None, [0.5], "InvalidInput:a21")
    err(fns[2:], case(512, a12=vec(0.0), a21=vec(2.0)), None, [0.5], "InvalidInput:a21")
    err(fns, case(513, a12=[math.nan], a21=vec(1.0)), None, [0.5], "InvalidInput:a12")
    err(fns, case(514, a12=vec(1.0), a21=[math.inf]), None, [0.5], "InvalidInput:a21")
    for x1 in (1.5, -0.1, math.nan):
        err(fns, 501, None, [x1], "InvalidInput:x1")


def vle_cases() -> None:
    """Add the cases and rows of the bubble and dew pressure (Wilson model inside)."""
    fns = ["bubble_pressure", "dew_pressure"]
    w1 = {"n": [2.0], "a": square(2, {(0, 1): -0.3, (1, 0): 0.2}),
          "b": square(2, {(0, 1): -150, (1, 0): -420})}
    c = case(601, **w1, psat=vec(101325.0, 47000.0))
    rows(fns, c, [350.0], sweep()[:12])
    c = case(602, n=[2.0], a=square(2, {(0, 1): -1.5, (1, 0): -1.2}), psat=vec(90000.0, 70000.0))
    rows(fns, c, [350.0], sweep()[:12])
    c = case(603, n=[3.0], a=square(3, {(0, 1): -0.5, (1, 0): 0.1, (0, 2): -0.2, (2, 0): -0.6,
                                         (1, 2): 0.3, (2, 1): -0.9}),
             psat=vec(1e5, 5e4, 2e4))
    rows(fns, c, [330.0], TERNARY)
    c = case(604, n=[2.0], a=square(2, {(0, 1): -1.0, (1, 0): -1.0}), psat=vec(3e38, 3e38))
    rows(fns, c, [300.0], [[0.5, 0.5], [0.3, 0.7]])
    c = case(605, n=[1.0], a=[0.0], psat=vec(5e4))
    rows(fns, c, [300.0], [[1.0], [3.0]])
    c = case(620, **w1, psat=vec(1e5))
    err(fns[:1], c, 350.0, [1, 1], "InvalidInput:x")
    err(fns[1:], c, 350.0, [1, 1], "InvalidInput:y")
    err(fns, case(621, **w1, psat=vec(1e5, 0.0)), 350.0, [1, 1], "InvalidInput:psat")
    err(fns, case(622, **w1, psat=[]), 350.0, [], "InvalidInput:psat")
    err(fns, case(623, **w1, psat=vec(1e5, math.nan)), 350.0, [1, 1], "InvalidInput:psat")
    err(fns[:1], case(624, **w1, psat=vec(1e5, 5e4), out=[3.0]), 350.0, [1, 1],
        "InvalidInput:y")
    err(fns[1:], case(625, **w1, psat=vec(1e5, 5e4), out=[3.0]), 350.0, [1, 1],
        "InvalidInput:x")
    err(fns[1:], case(626, **w1, psat=vec(1e5, 5e4), work=[1.0]), 350.0, [1, 1],
        "InvalidInput:work")
    err(fns[:1], 601, 350.0, [-1.0, 1.0], "InvalidInput:x")
    err(fns[1:], 601, 350.0, [-1.0, 1.0], "InvalidInput:y")
    err(fns[:1], 601, 350.0, [0.0, 0.0], "InvalidInput:x")
    err(fns[1:], 601, 350.0, [0.0, 0.0], "InvalidInput:y")


FUNCS: dict[str, Callable[..., list[Any]]] = {
    name: getattr(fm, name)
    for name in (
        "wilson_ln_gamma", "wilson_gibbs_excess", "nrtl_ln_gamma", "nrtl_gibbs_excess",
        "uniquac_ln_gamma", "uniquac_gibbs_excess", "unifac_ln_gamma", "unifac_gibbs_excess",
        "unifac_dortmund_ln_gamma", "unifac_dortmund_gibbs_excess", "regular_ln_gamma",
        "regular_gibbs_excess", "regular_flory_huggins_ln_gamma",
        "regular_flory_huggins_gibbs_excess", "margules_ln_gamma", "margules_gibbs_excess",
        "van_laar_ln_gamma", "van_laar_gibbs_excess", "bubble_pressure", "dew_pressure",
    )
}


def closed_gibbs(fn: str) -> Callable[[fm.Case, fm.Num, Sequence[fm.Num]], fm.Num]:
    """Return the closed form of gE/RT (in mpmath) that route S differentiates."""
    model = fn.removesuffix("_ln_gamma")
    if model in ("unifac", "unifac_dortmund"):
        dortmund = model == "unifac_dortmund"

        def g(c: fm.Case, t: fm.Num, x: Sequence[fm.Num]) -> fm.Num:
            u = fm.Unifac(fm.Mp(), c, t)
            xs = [mpmath.mpf(v) for v in x]
            s = fm.total(fm.Mp(), xs)
            return u.gibbs_closed([v / s for v in xs], dortmund=dortmund)

        return g
    ge = FUNCS[f"{model}_gibbs_excess"]
    return lambda c, t, x: ge(fm.Mp(), c, t, x)[0]


def route_s(fn: str, c: fm.Case, t: float | None, x: list[float], o: list[fm.Num]) -> list[fm.Num]:
    """Return (expected, route S value) pairs that must agree (see the module doc)."""
    mp = fm.Mp()
    xs = [mpmath.mpf(v) for v in x]
    s = fm.total(mp, xs)
    xn = [v / s for v in xs] if s else xs
    if fn.endswith("_gibbs_excess"):
        lg = FUNCS[fn.replace("_gibbs_excess", "_ln_gamma")](mp, c, t, x)
        xx = [xs[0], 1 - xs[0]] if fn.startswith(("margules", "van_laar")) else x
        return [(o[0], fm.sum_x_ln_gamma(mp, xx, lg)[0])]
    if fn in ("bubble_pressure", "dew_pressure"):
        assert t is not None
        other = fm.dew_pressure if fn == "bubble_pressure" else fm.bubble_pressure
        back = other(mp, c, t, o[1:])
        return [(o[0], back[0]), *zip(xn, back[1:], strict=True)]
    if fn in ("margules_ln_gamma", "van_laar_ln_gamma"):
        ge = FUNCS[fn.replace("_ln_gamma", "_gibbs_excess")]

        def big_g2(nn: Sequence[fm.Num]) -> fm.Num:
            tot = nn[0] + nn[1]
            return tot * ge(mp, c, t, [nn[0] / tot])[0]

        n2 = [xs[0], 1 - xs[0]]
        return list(zip(o, [derivative(big_g2, n2, i) for i in range(2)], strict=True))
    ge = closed_gibbs(fn)

    def big_g(nn: Sequence[fm.Num]) -> fm.Num:
        return fm.total(mp, nn) * ge(c, t, nn)

    return list(zip(o, [derivative(big_g, xn, i) for i in range(len(x))], strict=True))


def derivative(f: Callable[[Sequence[fm.Num]], fm.Num], nn: Sequence[fm.Num], i: int) -> fm.Num:
    """Return d f / d N_i at nn by a central difference with the step S_STEP."""

    def along(h: fm.Num) -> fm.Num:
        m = list(nn)
        m[i] = m[i] + h
        return f(m)

    h = mpmath.mpf(S_STEP)
    return (along(h) - along(-h)) / (2 * h)


def scale_of(fn: str, o: fm.Num) -> float:
    """Return the scale of the bound: |o| for pressures and fractions, else max(|o|, 1)."""
    if fn in ("bubble_pressure", "dew_pressure"):
        return abs(float(o))
    return max(abs(float(o)), 1.0)


def r32(v: fm.Num) -> fm.Num:
    """Round to float32 and back to float64."""
    return np.float64(np.float32(v))


def mirror(fn: str, c: fm.Case, t: float | None, x: list[float], *, f32_type: bool) -> list[float]:
    """Return the float mirror values of a spec in the type (f32: as float64 values)."""
    b = fm.F64()
    with np.errstate(all="ignore"):
        if fn in ("bubble_pressure", "dew_pressure"):
            mode = fm.Mode(r32, EPS32) if f32_type else fm.Mode(fm.keep, EPS64)
            got = FUNCS[fn](b, c, t, x, mode)
            if not got:
                msg = f"{fn} {c} {x}: the mirror iteration does not converge"
                raise SystemExit(msg)
        else:
            got = FUNCS[fn](b, c, t, x)
        return [float(r32(v)) if f32_type else float(v) for v in got]


def one_spec(spec: tuple[str, int, float | None, list[float], str | None]) -> dict[str, fm.Num]:
    """Compute routes O and S and both mirrors of one value spec."""
    fn, cid, t, x, _ = spec
    c = CASES[cid]
    with mpmath.workdps(O_DPS):
        o = FUNCS[fn](fm.Mp(), c, t, x)
        if fn == "dew_pressure" and not o:
            msg = f"oracle dew iteration does not converge: {spec}"
            raise SystemExit(msg)
    with mpmath.workdps(S_DPS):
        for i, (ev, sv) in enumerate(route_s(fn, c, t, x, o)):
            tol = S_TOL_VLE if fn.endswith("_pressure") else S_TOL
            if abs(ev - sv) > tol * max(scale_of(fn, ev), 1e-300):
                msg = f"routes O and S differ: {spec} [{i}] {ev} {sv}"
                raise SystemExit(msg)
    return {"o": [float(v) for v in o], "m64": mirror(fn, c, t, x, f32_type=False),
            "m32": mirror(fn, c, t, x, f32_type=True)}


def fmt(v: float | None) -> str:
    """Format a number so that it reads back exactly ('-' for None)."""
    if v is None:
        return "-"
    return repr(float(v))


def worst_errors(results: list[dict[str, fm.Num] | None]) -> dict[str, dict[str, float]]:
    """Return the largest mirror error (in eps * scale) of each key and type."""
    worst: dict[str, dict[str, float]] = {"64": {}, "32": {}}
    for spec, res in zip(SPECS, results, strict=True):
        if res is None:
            continue
        for ty, eps in (("64", EPS64), ("32", EPS32)):
            m = res[f"m{ty}"]
            if not all(math.isfinite(v) for v in m):
                continue
            for ov, mv in zip(res["o"], m, strict=True):
                sc = scale_of(spec[0], ov)
                e = abs(mv - ov) / (eps * sc) if sc > 0 else (0.0 if mv == ov else math.inf)
                if not math.isfinite(e):
                    msg = f"mirror of an exact {ov} is {mv}: {spec}"
                    raise SystemExit(msg)
                worst[ty][spec[0]] = max(worst[ty].get(spec[0], 0.0), e)
    return worst


def build() -> tuple[list[list[str]], list[list[str]], dict[str, dict[str, int]]]:
    """Return the rows of both files and the k of each key and type."""
    results = [None if s[4] else one_spec(s) for s in SPECS]
    worst = worst_errors(results)
    ks = {ty: {fn: max(16, 2 ** math.ceil(math.log2(max(4 * v, 1.0)))) for fn, v in w.items()}
          for ty, w in worst.items()}
    out: dict[str, list[list[str]]] = {"64": [], "32": []}
    for spec, res in zip(SPECS, results, strict=True):
        fn, cid, t, x, code = spec
        head = [fn, str(cid), fmt(t), ",".join(fmt(v) for v in x) or "-"]
        for ty in ("64", "32"):
            if res is None or not all(math.isfinite(v) for v in res[f"m{ty}"]):
                out[ty].append([*head, "-", code or "NoValue", "-", "-", "-"])
                continue
            for i, ov in enumerate(res["o"]):
                sc = scale_of(fn, ov)
                out[ty].append([*head, str(i), "-", fmt(ov), fmt(sc), str(ks[ty][fn])])
    return out["64"], out["32"], ks


COLUMNS = ["function", "case", "t", "x", "i", "error", "o", "scale", "k"]


def header(date: str, ty: str, ks: dict[str, int]) -> list[str]:
    """Return the header lines of a values file."""
    eps = "2^-52" if ty == "float64" else "2^-23"
    kk = ", ".join(f"{fn} {k}" for fn, k in ks.items())
    versions = f"mpmath {mpmath.__version__}; numpy {np.__version__}"
    return [
        (
            f"# generator: tools/oracle/gen_fixtures.py {VERSION}; date {date}; python "
            f"{platform.python_version()}; {versions}"
        ),
        (
            f"# type: {ty}; case = a case of tests/fixtures/cases.tsv; t in K ('-': none); "
            "x = the composition (bubble_pressure: x, dew_pressure: y; binary models: x1)"
        ),
        (
            "# i: the output index: ln_gamma: component i; gibbs_excess: 0 (gE/RT); "
            "bubble_pressure: 0 = p (Pa), 1 + j = y_j; dew_pressure: 0 = p, 1 + j = x_j"
        ),
        (
            f"# route O: o = mpmath at {O_DPS} digits of tools/oracle/formulas.py, rounded to f64; "
            f"route S at {S_DPS} digits agrees within {S_TOL} * scale ({S_TOL_VLE} for pressures)"
        ),
        (
            f"# bound: |y - o| <= k * eps * scale, eps = {eps}; scale = max(|o|, 1), but |o| for "
            "bubble_pressure and dew_pressure (a row with scale 0 must give exactly o)"
        ),
        (
            "# k: the smallest power of two at least 4 times the largest error of the float mirror "
            "(numpy float64 in the operation order of the module docs; f32: its rounded value)"
        ),
        (
            "# error: InvalidInput:<argument>, or NoValue (the mirror gives a value that is not "
            "finite in the type); i is '-' on an error row"
        ),
        f"# k by key: {kk}",
    ]


INT_FIELDS = ("n", "m", "main", "pm", "work", "out")


def case_lines(date: str) -> list[str]:
    """Return the lines of cases.tsv."""
    out = [
        f"# generator: tools/oracle/gen_fixtures.py {VERSION}; date {date}; the cases of the rows",
        (
            "# test inputs, not property data; values are float32-exact; vectors comma-separated; "
            "matrices row-major (a, b, e, f: E = a + b/t + e ln t + f t; none: 0)"
        ),
        (
            "# n components; m main groups; R, Q, main: per subgroup; nu: n x g; pm: the size of "
            "psi; work, out: the length of the work or output slice of an error row"
        ),
        "case\tfield\tvalues",
    ]
    for cid in sorted(CASES):
        for field, vals in CASES[cid].items():
            text = [str(int(v)) if field in INT_FIELDS else fmt(v) for v in vals]
            out.append(f"{cid}\t{field}\t{','.join(text) or '-'}")
    return out


def main() -> int:
    """Write the fixture files and the MANIFEST."""
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--date", required=True)
    args = ap.parse_args()
    wilson_like("wilson", 0, no_extra)
    wilson_like("nrtl", 100, nrtl_extra)
    wilson_like("uniquac", 200, uniquac_extra)
    model_extras()
    unifac_cases()
    regular_cases()
    binary_cases()
    vle_cases()
    r64, r32_rows, ks = build()
    files = {
        "cases.tsv": case_lines(args.date),
        "values.tsv": [*header(args.date, "float64", ks["64"]), "\t".join(COLUMNS),
                       *("\t".join(r) for r in r64)],
        "values_f32.tsv": [*header(args.date, "float32", ks["32"]), "\t".join(COLUMNS),
                           *("\t".join(r) for r in r32_rows)],
    }
    FIX.mkdir(parents=True, exist_ok=True)
    manifest = ["# sha256 data-rows path (written by tools/oracle/gen_fixtures.py)"]
    for name, lines in files.items():
        path = FIX / name
        path.write_text("\n".join(lines) + "\n", encoding="utf-8")
        body = [ln for ln in lines if not ln.startswith("#")]
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        manifest.append(f"{digest} {len(body) - 1} tests/fixtures/{name}")
    for src in ("formulas.py", "gen_fixtures.py"):
        path = ROOT / "tools" / "oracle" / src
        manifest.append(f"{hashlib.sha256(path.read_bytes()).hexdigest()} 0 tools/oracle/{src}")
    (FIX / "MANIFEST").write_text("\n".join(manifest) + "\n", encoding="utf-8")
    print(f"rows f64 {len(r64)}, f32 {len(r32_rows)}, specs {len(SPECS)}, cases {len(CASES)}")
    print("k f64:", ks["64"])
    print("k f32:", ks["32"])
    return 0


if __name__ == "__main__":
    sys.exit(main())
