"""Seam numbers for docs/uncertainty-scope.md, calculated with mpmath at 50 digits.

Run: python3 -I tools/oracle/scope_seams.py
Each line: seam, step of the value, and the slopes on both sides. The formulas are the ones of
the module docs of src/binary.rs and src/electrolyte.rs; the script shares no code with the crate.
"""

from mpmath import exp, log1p, mp, mpf, sqrt

mp.dps = 50
B = mpf("1.2")


def van_laar(a12: mpf, a21: mpf, x1: mpf) -> tuple[mpf, mpf, mpf, mpf, mpf]:
    """Return (ln gamma 1, ln gamma 2, gE/RT, d ln gamma 1 / dx1, stability)."""
    x2 = 1 - x1
    if a12 == 0 and a21 == 0:
        return (mpf(0), mpf(0), mpf(0), mpf(0), mpf(1))
    d = a12 * x1 + a21 * x2
    u = a21 * x2 / d
    w = a12 * x1 / d
    dd = a12 - a21
    du = (-a21 - u * dd) / d
    d1 = 2 * a12 * u * du
    return (a12 * u * u, a21 * w * w, a12 * a21 * x1 * x2 / d, d1, 1 + x1 * d1)


A_PHI, B0, B1, C, ALPHA = mpf("0.39"), mpf("0.0765"), mpf("0.2664"), mpf("0.00127"), 2


def pitzer(m: mpf) -> tuple[mpf, mpf]:
    """One 1:1 salt. Return (ln gamma, osmotic coefficient)."""
    a_phi, b0, b1, c, alpha = A_PHI, B0, B1, C, ALPHA
    if m == 0:
        return (mpf(0), mpf(1))
    root = sqrt(m)
    x = alpha * root
    dh = root / (1 + B * root)
    f = -a_phi * (dh + (2 / B) * log1p(B * root))
    h = (1 - (1 + x - x * x / 2) * exp(-x)) / (x * x)
    lg = f + m * (2 * b0 + 2 * b1 * h) + m * m * mpf("1.5") * c
    phi = 1 - a_phi * dh + m * (b0 + b1 * exp(-x)) + m * m * c
    return (lg, phi)


def van_laar_seam() -> None:
    """Origin of the van Laar parameters: the two branches meet along each ray."""
    h = mpf("1e-20")
    names = ["ln_gamma_1", "gibbs_excess", "ln_gamma_dx", "stability"]
    for ray in ((1, 2), (3, 1)):
        for name, i in zip(names, [0, 2, 3, 4], strict=True):
            f0 = van_laar(0, 0, mpf("0.5"))[i]
            fr = van_laar(h * ray[0], h * ray[1], mpf("0.5"))[i]
            fl = van_laar(-h * ray[0], -h * ray[1], mpf("0.5"))[i]
            print(
                f"van_laar {name} a=(0,0) x1=0.5 ray {ray}: step {mp.nstr(fr - f0, 5)};"
                f" slope right {mp.nstr((fr - f0) / h, 12)};"
                f" slope left {mp.nstr((f0 - fl) / h, 12)}"
            )


def zero_molality_seam() -> None:
    """Zero ionic strength: the value at 0 and the slope of the formula just above 0."""
    for name, i in (("ln_gamma", 0), ("osmotic_coefficient", 1)):
        f0 = pitzer(mpf(0))[i]
        for m in (mpf("1e-40"), mpf("1e-20")):
            step = pitzer(m)[i] - f0
            print(
                f"pitzer {name} m=0 vs m={mp.nstr(m, 2)}: step {mp.nstr(step, 8)};"
                f" slope right {mp.nstr(step / m, 8)}; slope left outside the domain"
            )
    for m in (mpf("1e-40"), mpf("1e-20")):
        print(
            f"dhll I=0 vs I={mp.nstr(m, 2)} (a=1, z=1): step {mp.nstr(-sqrt(m), 8)};"
            f" slope right {mp.nstr(-1 / sqrt(m), 8)}; slope left outside the domain"
        )


van_laar_seam()
zero_molality_seam()
