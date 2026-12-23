"""Reference gradients of the `_u` functions, calculated with mpmath at 50 digits.

Run: python3 -I tools/oracle/uncertain_reference.py > tests/data/uncertain_reference.tsv
The formulas are the ones of the module docs of src/binary.rs and src/electrolyte.rs. The
derivatives come from numerical differentiation of those formulas at 50 digits (`mpmath.diff`);
the script shares no code with the Rust derivatives and did not read them.

Each line: function, output index, integer parameters, the point, the output value and the
gradient of the output with respect to the point (comma separated).
"""

from __future__ import annotations

from itertools import product
from typing import TYPE_CHECKING

from mpmath import diff, exp, expm1, log1p, mp, mpf, sqrt

if TYPE_CHECKING:
    from collections.abc import Callable

mp.dps = 50
PITZER_B = mpf("1.2")
Row = tuple[str, int, str, list[mpf], mpf, list[mpf]]
Model = "Callable[[mpf, mpf, mpf], tuple[mpf, mpf, mpf]]"


def margules(a12: mpf, a21: mpf, x1: mpf) -> tuple[mpf, mpf, mpf]:
    """Return (ln gamma 1, ln gamma 2, gE / (R t))."""
    x2 = 1 - x1
    return (
        x2 * x2 * (a12 + 2 * (a21 - a12) * x1),
        x1 * x1 * (a21 + 2 * (a12 - a21) * x2),
        x1 * x2 * (a21 * x1 + a12 * x2),
    )


def van_laar(a12: mpf, a21: mpf, x1: mpf) -> tuple[mpf, mpf, mpf]:
    """Return (ln gamma 1, ln gamma 2, gE / (R t)); the parameters are not both 0."""
    x2 = 1 - x1
    d = a12 * x1 + a21 * x2
    u = a21 * x2 / d
    w = a12 * x1 / d
    return (a12 * u * u, a21 * w * w, a12 * a21 * x1 * x2 / d)


def gradient(f: Callable[..., mpf], x: list[mpf]) -> list[mpf]:
    """Return the gradient of f at x."""
    n = len(x)
    return [diff(f, tuple(x), tuple(int(j == i) for j in range(n))) for i in range(n)]


def partial(f: Callable[..., mpf], x: list[mpf], order: tuple[int, ...]) -> mpf:
    """Return the partial derivative of f of the given order at x."""
    return diff(f, tuple(x), order)


def binary_rows() -> list[Row]:
    """Rows of the eight binary functions."""
    rows: list[Row] = []
    points = [
        [mpf("1.3"), mpf("0.7"), mpf("0.35")],
        [mpf("0.9"), mpf("2.1"), mpf("0.8")],
    ]
    for name, model in (("margules", margules), ("van_laar", van_laar)):
        for pt in points:

            def out(k: int, model: Callable[..., tuple[mpf, ...]] = model) -> Callable[..., mpf]:
                def f(a: mpf, b: mpf, x: mpf) -> mpf:
                    return model(a, b, x)[k]

                return f

            for k in (0, 1):
                rows.append((f"{name}_ln_gamma", k, "", pt, out(k)(*pt), gradient(out(k), pt)))
            rows.append((f"{name}_gibbs_excess", 0, "", pt, out(2)(*pt), gradient(out(2), pt)))
            d = [partial(out(k), pt, (0, 0, 1)) for k in (0, 1)]
            for k in (0, 1):
                g = [partial(out(k), pt, o) for o in ((1, 0, 1), (0, 1, 1), (0, 0, 2))]
                rows.append((f"{name}_ln_gamma_dx", k, "", pt, d[k], g))
            g = [pt[2] * partial(out(0), pt, o) for o in ((1, 0, 1), (0, 1, 1), (0, 0, 2))]
            g[2] += d[0]
            rows.append((f"{name}_stability", 0, "", pt, 1 + pt[2] * d[0], g))
    return rows


def dh(kind: str, zz: int, a: mpf, ba: mpf, i: mpf) -> mpf:
    """Debye-Hueckel limiting law, extended form and Davies form of ln gamma."""
    root = sqrt(i)
    if kind == "dhll":
        return -a * zz * root
    if kind == "edh":
        return -a * zz * (root / (1 + ba * root))
    return -a * zz * (root / (1 + root) - mpf("0.3") * i)


def pitzer(
    salt: tuple[int, int, int, int],
    a_phi: mpf,
    beta0: mpf,
    beta1: mpf,
    c_phi: mpf,
    alpha: mpf,
    m: mpf,
) -> tuple[mpf, mpf]:
    """One-salt Pitzer: (ln gamma, osmotic coefficient)."""
    z_m, z_x, nu_m, nu_x = salt
    root = sqrt(m * (nu_m * z_m * z_m + nu_x * z_x * z_x) / 2)
    pairs, nu = nu_m * nu_x, nu_m + nu_x
    second = m * 2 * pairs / nu
    third = m * m * 2 * pairs * sqrt(pairs) / nu
    x = alpha * root
    dhv = root / (1 + PITZER_B * root)
    f = -a_phi * (dhv + (2 / PITZER_B) * log1p(PITZER_B * root))
    h = (-expm1(-x) - (x - x * x / 2) * exp(-x)) / (x * x)
    ln_gamma = z_m * z_x * f + second * (2 * beta0 + 2 * beta1 * h) + third * (mpf("1.5") * c_phi)
    phi = 1 + z_m * z_x * (-a_phi * dhv) + second * (beta0 + beta1 * exp(-x)) + third * c_phi
    return ln_gamma, phi


def electrolyte_rows() -> list[Row]:
    """Rows of the Debye-Hueckel, Davies and Pitzer functions."""
    rows: list[Row] = []
    for zp, zm in ((1, 1), (2, 1)):
        zz = zp * zm
        ints = f"{zp},{zm}"
        pt2 = [mpf("1.17"), mpf("0.3")]
        for kind in ("dhll", "davies"):

            def f2(a: mpf, i: mpf, kind: str = kind, zz: int = zz) -> mpf:
                return dh(kind, zz, a, mpf(0), i)

            rows.append((f"{kind}_ln_gamma", 0, ints, pt2, f2(*pt2), gradient(f2, pt2)))
        pt3 = [mpf("1.17"), mpf("1.5"), mpf("0.3")]

        def f3(a: mpf, ba: mpf, i: mpf, zz: int = zz) -> mpf:
            return dh("edh", zz, a, ba, i)

        rows.append(("edh_ln_gamma", 0, ints, pt3, f3(*pt3), gradient(f3, pt3)))
    for salt, mol in product(((1, 1, 1, 1), (2, 1, 1, 2)), ("0.5", "1.7")):
        pt = [mpf(v) for v in ("0.39", "0.0765", "0.2664", "0.00127", "2.0", mol)]
        for which, name in enumerate(("pitzer_ln_gamma", "pitzer_osmotic_coefficient")):

            def fp(
                ap: mpf,
                b0: mpf,
                b1: mpf,
                c: mpf,
                al: mpf,
                m: mpf,
                which: int = which,
                salt: tuple[int, int, int, int] = salt,
            ) -> mpf:
                return pitzer(salt, ap, b0, b1, c, al, m)[which]

            ints = ",".join(str(v) for v in salt)
            rows.append((name, 0, ints, pt, fp(*pt), gradient(fp, pt)))
    return rows


def main() -> None:
    """Print the table."""
    print("# function\toutput\tints\tpoint\tvalue\tgradient")
    for name, k, ints, pt, val, grad in binary_rows() + electrolyte_rows():
        cells = [
            name,
            str(k),
            ints,
            ",".join(mp.nstr(v, 45) for v in pt),
            mp.nstr(val, 45),
            ",".join(mp.nstr(g, 40) for g in grad),
        ]
        print("\t".join(cells))


if __name__ == "__main__":
    main()
