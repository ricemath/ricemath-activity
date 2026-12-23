"""Reference gradients of the `_u` functions, calculated with mpmath at 50 digits.

Run: python3 -I tools/oracle/uncertain_reference.py > tests/data/uncertain_reference.tsv
The formulas are the ones of the module docs of src/binary.rs and src/electrolyte.rs. The
derivatives come from numerical differentiation of those formulas at 50 digits (`mpmath.diff`);
the script shares no code with the Rust derivatives and did not read them.

Each line: function, output index, integer parameters, the point, the output value and the
gradient of the output with respect to the point (comma separated).
"""

from __future__ import annotations

from typing import TYPE_CHECKING, Any

from mpmath import diff, exp, expm1, log1p, mp, mpf, sqrt, workdps

if TYPE_CHECKING:
    from collections.abc import Callable

Num = Any
Row = tuple[str, int, str, list[Num], Num, list[Num]]


def margules(a12: Num, a21: Num, x1: Num) -> tuple[Num, Num, Num]:
    """Return (ln gamma 1, ln gamma 2, gE / (R t))."""
    x2 = 1 - x1
    return (
        x2 * x2 * (a12 + 2 * (a21 - a12) * x1),
        x1 * x1 * (a21 + 2 * (a12 - a21) * x2),
        x1 * x2 * (a21 * x1 + a12 * x2),
    )


def van_laar(a12: Num, a21: Num, x1: Num) -> tuple[Num, Num, Num]:
    """Return (ln gamma 1, ln gamma 2, gE / (R t)); the parameters are not both 0."""
    x2 = 1 - x1
    d = a12 * x1 + a21 * x2
    u = a21 * x2 / d
    w = a12 * x1 / d
    return (a12 * u * u, a21 * w * w, a12 * a21 * x1 * x2 / d)


def gradient(f: Callable[..., Num], x: list[Num]) -> list[Num]:
    """Return the gradient of f at x."""
    n = len(x)
    return [diff(f, tuple(x), tuple(int(j == i) for j in range(n))) for i in range(n)]


def partial(f: Callable[..., Num], x: list[Num], order: tuple[int, ...]) -> Num:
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

            def out(k: int, model: Callable[..., tuple[Num, ...]] = model) -> Callable[..., Num]:
                def f(a: Num, b: Num, x: Num) -> Num:
                    return model(a, b, x)[k]

                return f

            rows.extend(
                (f"{name}_ln_gamma", k, "", pt, out(k)(*pt), gradient(out(k), pt)) for k in (0, 1)
            )
            rows.append((f"{name}_gibbs_excess", 0, "", pt, out(2)(*pt), gradient(out(2), pt)))
            d = [partial(out(k), pt, (0, 0, 1)) for k in (0, 1)]
            for k in (0, 1):
                g = [partial(out(k), pt, o) for o in ((1, 0, 1), (0, 1, 1), (0, 0, 2))]
                rows.append((f"{name}_ln_gamma_dx", k, "", pt, d[k], g))
            g = [pt[2] * partial(out(0), pt, o) for o in ((1, 0, 1), (0, 1, 1), (0, 0, 2))]
            g[2] += d[0]
            rows.append((f"{name}_stability", 0, "", pt, 1 + pt[2] * d[0], g))
    return rows


def dh(kind: str, zz: int, a: Num, ba: Num, i: Num) -> Num:
    """Debye-Hueckel limiting law, extended form and Davies form of ln gamma."""
    root = sqrt(i)
    if kind == "dhll":
        return -a * zz * root
    if kind == "edh":
        return -a * zz * (root / (1 + ba * root))
    return -a * zz * (root / (1 + root) - mpf("0.3") * i)


def pitzer(salt: tuple[int, int, int, int], p: tuple[Num, ...]) -> tuple[Num, Num]:
    """One-salt Pitzer: (ln gamma, osmotic coefficient) for six real inputs `p`."""
    z_m, z_x, nu_m, nu_x = salt
    a_phi, beta0, beta1, c_phi, alpha, m = p
    pitzer_b = mpf("1.2")
    root = sqrt(m * (nu_m * z_m * z_m + nu_x * z_x * z_x) / 2)
    pairs, nu = nu_m * nu_x, nu_m + nu_x
    second = m * 2 * pairs / nu
    third = m * m * 2 * pairs * sqrt(pairs) / nu
    x = alpha * root
    dhv = root / (1 + pitzer_b * root)
    f = -a_phi * (dhv + (2 / pitzer_b) * log1p(pitzer_b * root))
    h = (-expm1(-x) - (x - x * x / 2) * exp(-x)) / (x * x)
    ln_gamma = z_m * z_x * f + second * (2 * beta0 + 2 * beta1 * h) + third * (mpf("1.5") * c_phi)
    phi = 1 + z_m * z_x * (-a_phi * dhv) + second * (beta0 + beta1 * exp(-x)) + third * c_phi
    return ln_gamma, phi


def pitzer_output(salt: tuple[int, int, int, int], which: int) -> Callable[..., Num]:
    """Return the Pitzer output `which` of the salt as a function of its six real inputs."""

    def f(*p: Num) -> Num:
        return pitzer(salt, p)[which]

    return f


def electrolyte_rows() -> list[Row]:
    """Rows of the Debye-Hueckel, Davies and Pitzer functions."""
    rows: list[Row] = []
    for zp, zm in ((1, 1), (2, 1)):
        zz = zp * zm
        ints = f"{zp},{zm}"
        pt2 = [mpf("1.17"), mpf("0.3")]
        for kind in ("dhll", "davies"):

            def f2(a: Num, i: Num, kind: str = kind, zz: int = zz) -> Num:
                return dh(kind, zz, a, mpf(0), i)

            rows.append((f"{kind}_ln_gamma", 0, ints, pt2, f2(*pt2), gradient(f2, pt2)))
        pt3 = [mpf("1.17"), mpf("1.5"), mpf("0.3")]

        def f3(a: Num, ba: Num, i: Num, zz: int = zz) -> Num:
            return dh("edh", zz, a, ba, i)

        rows.append(("edh_ln_gamma", 0, ints, pt3, f3(*pt3), gradient(f3, pt3)))
    for salt, mol in [(s, m) for s in ((1, 1, 1, 1), (2, 1, 1, 2)) for m in ("0.5", "1.7")]:
        pt = [mpf(v) for v in ("0.39", "0.0765", "0.2664", "0.00127", "2.0", mol)]
        for which, name in enumerate(("pitzer_ln_gamma", "pitzer_osmotic_coefficient")):
            fp = pitzer_output(salt, which)
            ints = ",".join(str(v) for v in salt)
            rows.append((name, 0, ints, pt, fp(*pt), gradient(fp, pt)))
    return rows


def main() -> None:
    """Print the table."""
    with workdps(50):
        emit()


def emit() -> None:
    """Print the rows."""
    print("# function\toutput\tints\tpoint\tvalue\tgradient")
    for name, k, ints, pt, val, grad in binary_rows() + electrolyte_rows():
        cells = [
            name,
            str(k),
            ints,
            ",".join(str(mp.nstr(v, 45)) for v in pt),
            str(mp.nstr(val, 45)),
            ",".join(str(mp.nstr(g, 40)) for g in grad),
        ]
        print("\t".join(cells))


if __name__ == "__main__":
    main()
