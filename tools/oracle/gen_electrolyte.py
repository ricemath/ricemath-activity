"""Generate electrolyte reference values with mpmath: tests/data/electrolyte.tsv.

The Debye-Hueckel and Davies values are the formulas at 50 digits. The Pitzer values do
not use the closed forms of the crate: they are numerical derivatives of the excess Gibbs
energy of one kg of solvent. Inputs are invented test inputs, not data.
"""

from __future__ import annotations

import argparse
import pathlib
import platform

import mpmath as mp

ROOT = pathlib.Path(__file__).resolve().parents[2]
MOLALITIES = ("0", "0.000001", "0.001", "0.1", "1", "3", "6")


def gibbs(m: mp.mpf, p: dict[str, mp.mpf]) -> mp.mpf:
    """Pitzer excess Gibbs energy / (kg of solvent * R t) of one salt at molality m."""
    ionic = m * (p["nu_m"] * p["z_m"] ** 2 + p["nu_x"] * p["z_x"] ** 2) / 2
    if ionic == 0:
        return mp.mpf(0)
    x = p["alpha"] * mp.sqrt(ionic)
    long_range = -p["a_phi"] * (4 * ionic / p["b"]) * mp.log(1 + p["b"] * mp.sqrt(ionic))
    second = p["beta0"] + 2 * p["beta1"] * (1 - (1 + x) * mp.exp(-x)) / x**2
    third = p["c_phi"] / (2 * mp.sqrt(p["z_m"] * p["z_x"]))
    pairs = p["nu_m"] * p["nu_x"]
    return long_range + 2 * m**2 * pairs * (second + m * p["nu_m"] * p["z_m"] * third)


def pitzer(m: mp.mpf, p: dict[str, mp.mpf]) -> tuple[mp.mpf, mp.mpf]:
    """Return ln of the mean activity coefficient and the osmotic coefficient."""
    if m == 0:
        return mp.mpf(0), mp.mpf(1)
    nu = p["nu_m"] + p["nu_x"]
    slope = mp.diff(lambda v: gibbs(v, p), m)
    return slope / nu, 1 + (m * slope - gibbs(m, p)) / (m * nu)


def rows() -> list[str]:
    """Build every row: function, inputs, reference value."""
    out = []

    def add(name: str, args: list[str], value: mp.mpf) -> None:
        out.append("\t".join([name, ",".join(args), mp.nstr(value, 17)]))

    a = "1.1743"
    for z_plus, z_minus in ((1, 1), (2, 1), (2, 2), (3, 1)):
        for ionic in MOLALITIES:
            zz = z_plus * z_minus
            root = mp.sqrt(mp.mpf(ionic))
            head = [a, str(z_plus), str(z_minus), ionic]
            add("dhll_ln_gamma", head, -mp.mpf(a) * zz * root)
            for ba in ("0", "1.5"):
                add("edh_ln_gamma", [a, ba, *head[1:]],
                    -mp.mpf(a) * zz * root / (1 + mp.mpf(ba) * root))
            add("davies_ln_gamma", head,
                -mp.mpf(a) * zz * (root / (1 + root) - mp.mpf("0.3") * mp.mpf(ionic)))
    # a_phi, beta0, beta1, c_phi, alpha, b, z_m, z_x, nu_m, nu_x
    salts = (
        ("0.3915", "0.08", "0.27", "0.001", "2", "1.2", "1", "1", "1", "1"),
        ("0.3915", "0.35", "1.6", "-0.003", "2", "1.2", "2", "1", "1", "2"),
        ("0.3915", "0.02", "1.1", "0.01", "2", "1.2", "1", "2", "2", "1"),
        ("0.3915", "0.6", "5.5", "-0.02", "2", "1.2", "3", "1", "1", "3"),
    )
    names = ("a_phi", "beta0", "beta1", "c_phi", "alpha", "b", "z_m", "z_x", "nu_m", "nu_x")
    for salt in salts:
        p = {k: mp.mpf(v) for k, v in zip(names, salt, strict=True)}
        for m in MOLALITIES:
            ln_gamma, phi = pitzer(mp.mpf(m), p)
            add("pitzer_ln_gamma", [*salt, m], ln_gamma)
            add("pitzer_osmotic_coefficient", [*salt, m], phi)
    return out


def generate(date: str) -> None:
    """Write the table."""
    mp.mp.dps = 50
    head = [
        (f"# generator: tools/oracle/gen_electrolyte.py 1.0; date {date}; "
         f"python {platform.python_version()}; mpmath {mp.__version__}"),
        "# source: mpmath at 50 digits; Pitzer: derivatives of the excess Gibbs energy",
        "# inputs are invented; Pitzer args: a_phi,beta0,beta1,c_phi,alpha,b,z_m,z_x,nu_m,nu_x,m",
        "function\targs\tvalue",
    ]
    dest = ROOT / "tests/data"
    dest.mkdir(exist_ok=True)
    (dest / "electrolyte.tsv").write_text("\n".join(head + rows()) + "\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    generate(parser.parse_args().date)
