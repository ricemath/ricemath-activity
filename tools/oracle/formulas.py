"""The formulas of every function, written once for two number backends.

`Mp` evaluates in mpmath at the working precision (route O and route S). `F64` evaluates in
numpy float64 in the operation order of the module docs of the crate: it is the float mirror
that sets the tolerance factor `k` of each fixture key (it is not code under test, and the
crate does not use it). A case is a dict of lists of Python floats (exact float32 values).

Every formula is written from the mathematics of the models; no code of another activity
coefficient library was read or copied.
"""

from __future__ import annotations

from typing import TYPE_CHECKING, Any, Protocol

import mpmath
import numpy as np

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

Num = Any
Case = dict[str, list[float]]

# The molar gas constant in J/(mol K): the exact product of the SI 2019 values of the Avogadro
# and Boltzmann constants.
R_TEXT = "8.31446261815324"


class Backend(Protocol):
    """The number operations that a formula uses."""

    def num(self, v: float) -> Num:
        """Return `v` as a number of the backend."""

    def exp(self, v: Num) -> Num:
        """Return e^v."""

    def log(self, v: Num) -> Num:
        """Return the natural logarithm of v."""

    def pow(self, v: Num, p: float) -> Num:
        """Return v^p."""

    def gas(self) -> Num:
        """Return the gas constant in J/(mol K)."""


class Mp:
    """mpmath at the current working precision."""

    def num(self, v: float) -> Num:
        """Return `v` as an mpf (exact)."""
        return mpmath.mpf(v)

    def exp(self, v: Num) -> Num:
        """Return e^v."""
        return mpmath.exp(v)

    def log(self, v: Num) -> Num:
        """Return ln v."""
        return mpmath.log(v)

    def pow(self, v: Num, p: float) -> Num:
        """Return v^p."""
        return mpmath.power(v, mpmath.mpf(p))

    def gas(self) -> Num:
        """Return the gas constant as an mpf (exact decimal)."""
        return mpmath.mpf(R_TEXT)


class F64:
    """numpy float64, one rounding per operation."""

    def num(self, v: float) -> Num:
        """Return `v` as a float64."""
        return np.float64(v)

    def exp(self, v: Num) -> Num:
        """Return e^v."""
        return np.exp(v)

    def log(self, v: Num) -> Num:
        """Return ln v."""
        return np.log(v)

    def pow(self, v: Num, p: float) -> Num:
        """Return v^p."""
        return np.power(v, np.float64(p))

    def gas(self) -> Num:
        """Return the gas constant as the nearest float64."""
        return np.float64(float(R_TEXT))


def total(b: Backend, x: Sequence[Num]) -> Num:
    """Sum of the composition, in order."""
    s = b.num(0.0)
    for v in x:
        s = s + v
    return s


def interaction(b: Backend, c: Case, size: int, t: Num) -> Callable[[int, int], Num]:
    """Return E(i, j) = ((a + b / t) + e ln t) + f t of the case matrices (missing: 0)."""
    lnt = b.log(t)
    mats = {name: c.get(name, []) for name in ("a", "b", "e", "f")}

    def get(name: str, i: int, j: int) -> Num:
        m = mats[name]
        return b.num(m[i * size + j]) if m else b.num(0.0)

    def e(i: int, j: int) -> Num:
        return ((get("a", i, j) + get("b", i, j) / t) + get("e", i, j) * lnt) + get("f", i, j) * t

    return e


def wilson_s(b: Backend, c: Case, t: float, x: Sequence[float]) -> tuple[list[Num], list[Num]]:
    """Return the normalized composition and S_i = sum_j xn_j exp(E_ij)."""
    n = len(x)
    tt = b.num(t)
    e = interaction(b, c, n, tt)
    xs = [b.num(v) for v in x]
    s = total(b, xs)
    xn = [v / s for v in xs]
    big_s = []
    for i in range(n):
        acc = b.num(0.0)
        for j in range(n):
            acc = acc + xn[j] * b.exp(e(i, j))
        big_s.append(acc)
    return xn, big_s


def wilson_ln_gamma(b: Backend, c: Case, t: float, x: Sequence[float]) -> list[Num]:
    """Wilson: ln g_i = (1 - ln S_i) - sum_k (xn_k L_ki) / S_k, ln L = E."""
    n = len(x)
    e = interaction(b, c, n, b.num(t))
    xn, big_s = wilson_s(b, c, t, x)
    out = []
    for i in range(n):
        acc = b.num(0.0)
        for k in range(n):
            acc = acc + (xn[k] * b.exp(e(k, i))) / big_s[k]
        out.append((b.num(1.0) - b.log(big_s[i])) - acc)
    return out


def wilson_gibbs_excess(b: Backend, c: Case, t: float, x: Sequence[float]) -> list[Num]:
    """Wilson: gE/RT = -sum_i xn_i ln S_i."""
    xn, big_s = wilson_s(b, c, t, x)
    acc = b.num(0.0)
    for xi, si in zip(xn, big_s, strict=True):
        acc = acc + xi * b.log(si)
    return [-acc]


def nrtl_sums(b: Backend, c: Case, t: float, x: Sequence[float]) -> tuple[Any, ...]:
    """Return xn, tau(i, j), G(i, j), S_j and C_j of NRTL."""
    n = len(x)
    e = interaction(b, c, n, b.num(t))
    alpha = c["alpha"]
    xs = [b.num(v) for v in x]
    s = total(b, xs)
    xn = [v / s for v in xs]

    def g(i: int, j: int) -> Num:
        return b.exp(-(b.num(alpha[i * n + j]) * e(i, j)))

    big_s, big_c = [], []
    for j in range(n):
        acc_s, acc_c = b.num(0.0), b.num(0.0)
        for k in range(n):
            acc_s = acc_s + xn[k] * g(k, j)
            acc_c = acc_c + (xn[k] * e(k, j)) * g(k, j)
        big_s.append(acc_s)
        big_c.append(acc_c)
    return xn, e, g, big_s, big_c


def nrtl_ln_gamma(b: Backend, c: Case, t: float, x: Sequence[float]) -> list[Num]:
    """NRTL: ln g_i = C_i / S_i + sum_j ((xn_j G_ij) / S_j) (tau_ij - C_j / S_j)."""
    xn, e, g, big_s, big_c = nrtl_sums(b, c, t, x)
    n = len(x)
    out = []
    for i in range(n):
        acc = big_c[i] / big_s[i]
        for j in range(n):
            acc = acc + ((xn[j] * g(i, j)) / big_s[j]) * (e(i, j) - big_c[j] / big_s[j])
        out.append(acc)
    return out


def nrtl_gibbs_excess(b: Backend, c: Case, t: float, x: Sequence[float]) -> list[Num]:
    """NRTL: gE/RT = sum_i (xn_i C_i) / S_i."""
    xn, _, _, big_s, big_c = nrtl_sums(b, c, t, x)
    acc = b.num(0.0)
    for xi, si, ci in zip(xn, big_s, big_c, strict=True):
        acc = acc + (xi * ci) / si
    return [acc]


def uniquac_parts(b: Backend, c: Case, t: float, x: Sequence[float]) -> tuple[Any, ...]:
    """Return xn, r, q, phi_i = r_i / rbar, th_i = q_i / qbar, theta, tau(i, j) and T_i."""
    n = len(x)
    e = interaction(b, c, n, b.num(t))
    r = [b.num(v) for v in c["r"]]
    q = [b.num(v) for v in c["q"]]
    xs = [b.num(v) for v in x]
    s = total(b, xs)
    xn = [v / s for v in xs]
    rbar, qbar = b.num(0.0), b.num(0.0)
    for j in range(n):
        rbar = rbar + xn[j] * r[j]
        qbar = qbar + xn[j] * q[j]
    theta = [(xn[j] * q[j]) / qbar for j in range(n)]

    def tau(i: int, j: int) -> Num:
        return b.exp(e(i, j))

    big_t = []
    for i in range(n):
        acc = b.num(0.0)
        for j in range(n):
            acc = acc + theta[j] * tau(j, i)
        big_t.append(acc)
    phi = [r[i] / rbar for i in range(n)]
    th = [q[i] / qbar for i in range(n)]
    return xn, r, q, phi, th, theta, tau, big_t


def uniquac_ln_gamma(b: Backend, c: Case, t: float, x: Sequence[float]) -> list[Num]:
    """UNIQUAC (z = 10): combinatorial plus residual part."""
    xn, r, q, phi, th, theta, tau, big_t = uniquac_parts(b, c, t, x)
    n = len(x)
    one, five = b.num(1.0), b.num(5.0)
    ell = [five * (r[i] - q[i]) - (r[i] - one) for i in range(n)]
    big_l = b.num(0.0)
    for j in range(n):
        big_l = big_l + xn[j] * ell[j]
    out = []
    for i in range(n):
        comb = ((b.log(phi[i]) + (five * q[i]) * b.log(th[i] / phi[i])) + ell[i]) - phi[i] * big_l
        acc = b.num(0.0)
        for j in range(n):
            acc = acc + (theta[j] * tau(i, j)) / big_t[j]
        res = q[i] * ((one - b.log(big_t[i])) - acc)
        out.append(comb + res)
    return out


def uniquac_gibbs_excess(b: Backend, c: Case, t: float, x: Sequence[float]) -> list[Num]:
    """UNIQUAC: gE/RT = sum xn_i (ln phi_i + 5 q_i ln(th_i / phi_i)) - sum q_i xn_i ln T_i."""
    xn, _, q, phi, th, _, _, big_t = uniquac_parts(b, c, t, x)
    five = b.num(5.0)
    acc_c, acc_r = b.num(0.0), b.num(0.0)
    for i in range(len(x)):
        acc_c = acc_c + xn[i] * (b.log(phi[i]) + (five * q[i]) * b.log(th[i] / phi[i]))
        acc_r = acc_r + (q[i] * xn[i]) * b.log(big_t[i])
    return [acc_c - acc_r]


class Unifac:
    """The group quantities of one UNIFAC case."""

    def __init__(self, b: Backend, c: Case, t: float) -> None:
        """Read the groups of the case."""
        self.b = b
        self.n = int(c["n"][0])
        self.m = int(c["m"][0])
        self.big_r = [b.num(v) for v in c["R"]]
        self.big_q = [b.num(v) for v in c["Q"]]
        self.main = [int(v) for v in c["main"]]
        self.g = len(self.big_r)
        self.nu = [[b.num(c["nu"][i * self.g + k]) for k in range(self.g)] for i in range(self.n)]
        self.e = interaction(b, c, self.m, b.num(t))
        self.r, self.q = [], []
        for i in range(self.n):
            ri, qi = b.num(0.0), b.num(0.0)
            for k in range(self.g):
                ri = ri + self.nu[i][k] * self.big_r[k]
                qi = qi + self.nu[i][k] * self.big_q[k]
            self.r.append(ri)
            self.q.append(qi)

    def psi(self, m: int, k: int) -> Num:
        """Return psi_mk = exp(E(main_m, main_k))."""
        return self.b.exp(self.e(self.main[m], self.main[k]))

    def theta_d(self, big_n: Sequence[Num]) -> tuple[list[Num], list[Num]]:
        """Return Theta_k and D_k = sum_m Theta_m psi_mk for group amounts N_k."""
        b = self.b
        den = b.num(0.0)
        for k in range(self.g):
            den = den + self.big_q[k] * big_n[k]
        theta = [(self.big_q[k] * big_n[k]) / den for k in range(self.g)]
        d = []
        for k in range(self.g):
            acc = b.num(0.0)
            for m in range(self.g):
                acc = acc + theta[m] * self.psi(m, k)
            d.append(acc)
        return theta, d

    def ln_big_gamma(self, big_n: Sequence[Num]) -> list[Num]:
        """Return ln Gamma_k = Q_k ((1 - ln D_k) - sum_m (Theta_m psi_km) / D_m)."""
        b = self.b
        theta, d = self.theta_d(big_n)
        out = []
        for k in range(self.g):
            acc = b.num(0.0)
            for m in range(self.g):
                acc = acc + (theta[m] * self.psi(k, m)) / d[m]
            out.append(self.big_q[k] * ((b.num(1.0) - b.log(d[k])) - acc))
        return out

    def mixture_n(self, xn: Sequence[Num]) -> list[Num]:
        """Return N_k = sum_j xn_j nu_jk."""
        out = []
        for k in range(self.g):
            acc = self.b.num(0.0)
            for j in range(self.n):
                acc = acc + xn[j] * self.nu[j][k]
            out.append(acc)
        return out

    def residual(self, xn: Sequence[Num]) -> list[Num]:
        """Return ln g_i^R = sum_k nu_ik (ln Gamma_k - ln Gamma_k^(i))."""
        mix = self.ln_big_gamma(self.mixture_n(xn))
        out = []
        for i in range(self.n):
            pure = self.ln_big_gamma(self.nu[i])
            acc = self.b.num(0.0)
            for k in range(self.g):
                acc = acc + self.nu[i][k] * (mix[k] - pure[k])
            out.append(acc)
        return out

    def vf(self, xn: Sequence[Num], *, dortmund: bool) -> tuple[list[Num], list[Num], list[Num]]:
        """Return V_i, F_i and the V of the first term (V'_i for Dortmund)."""
        b = self.b
        rs, qs, r34s = b.num(0.0), b.num(0.0), b.num(0.0)
        r34 = [b.pow(ri, 0.75) for ri in self.r]
        for j in range(self.n):
            rs = rs + xn[j] * self.r[j]
            qs = qs + xn[j] * self.q[j]
            r34s = r34s + xn[j] * r34[j]
        v = [self.r[i] / rs for i in range(self.n)]
        f = [self.q[i] / qs for i in range(self.n)]
        first = [r34[i] / r34s for i in range(self.n)] if dortmund else v
        return v, f, first

    def combinatorial(self, xn: Sequence[Num], *, dortmund: bool) -> list[Num]:
        """Return ln g_i^C = ((1 - V1_i) + ln V1_i) - (5 q_i)((1 - V_i/F_i) + ln(V_i/F_i))."""
        b = self.b
        one, five = b.num(1.0), b.num(5.0)
        v, f, first = self.vf(xn, dortmund=dortmund)
        return [
            ((one - first[i]) + b.log(first[i]))
            - (five * self.q[i]) * ((one - v[i] / f[i]) + b.log(v[i] / f[i]))
            for i in range(self.n)
        ]

    def gibbs_closed(self, xn: Sequence[Num], *, dortmund: bool) -> Num:
        """Return gE/RT in the closed group form (route O of gibbs_excess)."""
        b = self.b
        five = b.num(5.0)
        v, f, first = self.vf(xn, dortmund=dortmund)
        g = b.num(0.0)
        for i in range(self.n):
            g = g + xn[i] * b.log(first[i]) + five * self.q[i] * xn[i] * b.log(f[i] / v[i])
        big_n = self.mixture_n(xn)
        _, d = self.theta_d(big_n)
        for k in range(self.g):
            g = g - self.big_q[k] * big_n[k] * b.log(d[k])
        for i in range(self.n):
            _, di = self.theta_d(self.nu[i])
            for k in range(self.g):
                g = g + xn[i] * self.big_q[k] * self.nu[i][k] * b.log(di[k])
        return g


def unifac_any(b: Backend, c: Case, t: float, x: Sequence[float], *, dortmund: bool) -> list[Num]:
    """UNIFAC ln g_i = combinatorial + residual."""
    u = Unifac(b, c, t)
    xs = [b.num(v) for v in x]
    s = total(b, xs)
    xn = [v / s for v in xs]
    res = u.residual(xn)
    comb = u.combinatorial(xn, dortmund=dortmund)
    return [ci + ri for ci, ri in zip(comb, res, strict=True)]


def unifac_ln_gamma(b: Backend, c: Case, t: float, x: Sequence[float]) -> list[Num]:
    """Return ln g of the original UNIFAC."""
    return unifac_any(b, c, t, x, dortmund=False)


def unifac_dortmund_ln_gamma(b: Backend, c: Case, t: float, x: Sequence[float]) -> list[Num]:
    """Return ln g of the modified UNIFAC (Dortmund)."""
    return unifac_any(b, c, t, x, dortmund=True)


def sum_x_ln_gamma(b: Backend, x: Sequence[float], lg: Sequence[Num]) -> list[Num]:
    """gE/RT = sum_i xn_i ln g_i (the method of the crate for UNIFAC)."""
    xs = [b.num(v) for v in x]
    s = total(b, xs)
    acc = b.num(0.0)
    for xi, gi in zip(xs, lg, strict=True):
        acc = acc + (xi / s) * gi
    return [acc]


def unifac_gibbs_excess(b: Backend, c: Case, t: float, x: Sequence[float]) -> list[Num]:
    """Original UNIFAC gE/RT by the method of the crate (sum of xn_i ln g_i)."""
    return sum_x_ln_gamma(b, x, unifac_ln_gamma(b, c, t, x))


def unifac_dortmund_gibbs_excess(
    b: Backend, c: Case, t: float, x: Sequence[float]
) -> list[Num]:
    """Dortmund UNIFAC gE/RT by the method of the crate (sum of xn_i ln g_i)."""
    return sum_x_ln_gamma(b, x, unifac_dortmund_ln_gamma(b, c, t, x))


def regular_parts(b: Backend, c: Case, t: float, x: Sequence[float]) -> tuple[Any, ...]:
    """Return xn, v, delta, vbar = sum xn v, dbar = sum (xn v) delta / vbar and R t."""
    v = [b.num(w) for w in c["v"]]
    d = [b.num(w) for w in c["delta"]]
    xs = [b.num(w) for w in x]
    s = total(b, xs)
    xn = [w / s for w in xs]
    vbar, vd = b.num(0.0), b.num(0.0)
    for j in range(len(x)):
        vbar = vbar + xn[j] * v[j]
        vd = vd + (xn[j] * v[j]) * d[j]
    rt = b.gas() * b.num(t)
    return xn, v, d, vbar, vd / vbar, rt


def regular_any(b: Backend, c: Case, t: float, x: Sequence[float], *, fh: bool) -> list[Num]:
    """Scatchard-Hildebrand ln g_i = v_i (delta_i - dbar)^2 / (R t) (+ Flory-Huggins)."""
    _, v, d, vbar, dbar, rt = regular_parts(b, c, t, x)
    out = []
    for i in range(len(x)):
        dd = d[i] - dbar
        lg = (v[i] * (dd * dd)) / rt
        if fh:
            ratio = v[i] / vbar
            lg = lg + ((b.log(ratio) + b.num(1.0)) - ratio)
        out.append(lg)
    return out


def regular_gibbs_any(b: Backend, c: Case, t: float, x: Sequence[float], *, fh: bool) -> Num:
    """gE/RT = sum_i (xn_i v_i)(delta_i - dbar)^2 / (R t) (+ sum_i xn_i ln(v_i / vbar))."""
    xn, v, d, vbar, dbar, rt = regular_parts(b, c, t, x)
    acc = b.num(0.0)
    for i in range(len(x)):
        dd = d[i] - dbar
        acc = acc + (xn[i] * v[i]) * (dd * dd)
    g = acc / rt
    if fh:
        acc2 = b.num(0.0)
        for i in range(len(x)):
            acc2 = acc2 + xn[i] * b.log(v[i] / vbar)
        g = g + acc2
    return g


def regular_ln_gamma(b: Backend, c: Case, t: float, x: Sequence[float]) -> list[Num]:
    """Regular solution (Scatchard-Hildebrand)."""
    return regular_any(b, c, t, x, fh=False)


def regular_gibbs_excess(b: Backend, c: Case, t: float, x: Sequence[float]) -> list[Num]:
    """Regular solution gE/RT."""
    return [regular_gibbs_any(b, c, t, x, fh=False)]


def regular_flory_huggins_ln_gamma(
    b: Backend, c: Case, t: float, x: Sequence[float]
) -> list[Num]:
    """Regular solution with the Flory-Huggins combinatorial term."""
    return regular_any(b, c, t, x, fh=True)


def regular_flory_huggins_gibbs_excess(
    b: Backend, c: Case, t: float, x: Sequence[float]
) -> list[Num]:
    """Regular solution with the Flory-Huggins term, gE/RT."""
    return [regular_gibbs_any(b, c, t, x, fh=True)]


def binary_ab(b: Backend, c: Case, x: Sequence[float]) -> tuple[Num, Num, Num, Num]:
    """Return a12, a21, x1 and x2 = 1 - x1."""
    x1 = b.num(x[0])
    return b.num(c["a12"][0]), b.num(c["a21"][0]), x1, b.num(1.0) - x1


def margules_ln_gamma(b: Backend, c: Case, _t: float, x: Sequence[float]) -> list[Num]:
    """Two-parameter Margules: ln g1 = x2^2 (a12 + 2 (a21 - a12) x1), and the mirror."""
    a12, a21, x1, x2 = binary_ab(b, c, x)
    two = b.num(2.0)
    return [
        (x2 * x2) * (a12 + (two * (a21 - a12)) * x1),
        (x1 * x1) * (a21 + (two * (a12 - a21)) * x2),
    ]


def margules_gibbs_excess(b: Backend, c: Case, _t: float, x: Sequence[float]) -> list[Num]:
    """Margules gE/RT = (x1 x2)(a21 x1 + a12 x2)."""
    a12, a21, x1, x2 = binary_ab(b, c, x)
    return [(x1 * x2) * (a21 * x1 + a12 * x2)]


def van_laar_ln_gamma(b: Backend, c: Case, _t: float, x: Sequence[float]) -> list[Num]:
    """Van Laar: ln g1 = a12 ((a21 x2) / d)^2, ln g2 = a21 ((a12 x1) / d)^2, d = a12 x1 + a21 x2."""
    a12, a21, x1, x2 = binary_ab(b, c, x)
    if a12 == 0 and a21 == 0:
        return [b.num(0.0), b.num(0.0)]
    d = a12 * x1 + a21 * x2
    u = (a21 * x2) / d
    w = (a12 * x1) / d
    return [a12 * (u * u), a21 * (w * w)]


def van_laar_gibbs_excess(b: Backend, c: Case, _t: float, x: Sequence[float]) -> list[Num]:
    """Van Laar gE/RT = ((a12 a21)(x1 x2)) / d."""
    a12, a21, x1, x2 = binary_ab(b, c, x)
    if a12 == 0 and a21 == 0:
        return [b.num(0.0)]
    d = a12 * x1 + a21 * x2
    return [((a12 * a21) * (x1 * x2)) / d]


def keep(v: Num) -> Num:
    """Return v (the store of the oracle and of the f64 mirror: no rounding)."""
    return v


class Mode:
    """How an iteration stores its values and when it stops."""

    def __init__(self, store: Callable[[Num], Num] = keep, eps: float = 0.0) -> None:
        """Keep `store` (rounds a stored value) and `eps` (of the type; 0: oracle)."""
        self.store = store
        self.eps = eps


ORACLE = Mode()


def bubble_pressure(
    b: Backend,
    c: Case,
    t: float,
    x: Sequence[float],
    mode: Mode = ORACLE,
) -> list[Num]:
    """Return [p, y_1 .. y_n] of the modified Raoult bubble point with Wilson ln g."""
    store = mode.store
    xs = [b.num(v) for v in x]
    s = total(b, xs)
    lg = [store(v) for v in wilson_ln_gamma(b, c, t, x)]
    psat = [b.num(v) for v in c["psat"]]
    p = b.num(0.0)
    for i in range(len(x)):
        p = p + ((xs[i] / s) * b.exp(lg[i])) * psat[i]
    y = [store((((xs[i] / s) * b.exp(lg[i])) * psat[i]) / p) for i in range(len(x))]
    return [p, *y]


def dew_pressure(
    b: Backend,
    c: Case,
    t: float,
    y: Sequence[float],
    mode: Mode = ORACLE,
) -> list[Num]:
    """Return [p, x_1 .. x_n] of the modified Raoult dew point (Wilson ln g).

    The method is successive substitution.

    Stops when |p_new - p| <= 16 eps p_new and max_i |x_new_i - x_i| <= 16 eps (eps 0: the
    oracle, with 1e-55 in place of 16 eps). Returns [] when it does not converge in 200 steps
    (oracle: 5000).
    """
    store, eps = mode.store, mode.eps
    max_iter = 200 if eps > 0 else 5000
    n = len(y)
    ys = [b.num(v) for v in y]
    s = total(b, ys)
    yn = [v / s for v in ys]
    psat = [b.num(v) for v in c["psat"]]
    acc = b.num(0.0)
    for i in range(n):
        acc = acc + yn[i] / psat[i]
    p = b.num(1.0) / acc
    x = [store((yn[i] * p) / psat[i]) for i in range(n)]
    tol = b.num(16.0 * eps) if eps > 0 else b.num(1e-55)
    for _ in range(max_iter):
        lg = [store(v) for v in wilson_ln_gamma(b, c, t, x)]
        acc = b.num(0.0)
        for i in range(n):
            acc = acc + yn[i] / (b.exp(lg[i]) * psat[i])
        p_new = b.num(1.0) / acc
        x_new = [store((yn[i] * p_new) / (b.exp(lg[i]) * psat[i])) for i in range(n)]
        dx = b.num(0.0)
        for i in range(n):
            dx = max(dx, abs(x_new[i] - x[i]))
        x = x_new
        if abs(p_new - p) <= tol * p_new and dx <= tol:
            return [p_new, *x]
        p = p_new
    return []
