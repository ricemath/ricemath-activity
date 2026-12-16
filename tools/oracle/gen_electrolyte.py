"""Generate tests/data/electrolyte.tsv with mpmath from invented inputs.

The Pitzer values are numerical derivatives of the excess Gibbs energy of one kg of
solvent, not the closed forms of the crate.
"""

from __future__ import annotations

import argparse
import pathlib
import platform
from typing import Any

import mpmath

ROOT = pathlib.Path(__file__).resolve().parents[2]
MOLALITIES = ("0", "0.000001", "0.001", "0.1", "1", "3", "6")
NAMES = ("a_phi", "beta0", "beta1", "c_phi", "alpha", "b", "z_m", "z_x", "nu_m", "nu_x")
SALTS = (
    "0.3915 0.08 0.27 0.001 2 1.2 1 1 1 1",
    "0.3915 0.35 1.6 -0.003 2 1.2 2 1 1 2",
    "0.3915 0.02 1.1 0.01 2 1.2 1 2 2 1",
    "0.3915 0.6 5.5 -0.02 2 1.2 3 1 1 3",
)


def gibbs(m: Any, p: dict[str, Any]) -> Any:
    """Pitzer excess Gibbs energy / (kg of solvent * R t) of one salt at molality m."""
    ionic = m * (p["nu_m"] * p["z_m"] ** 2 + p["nu_x"] * p["z_x"] ** 2) / 2
    if ionic == 0:
        return mpmath.mpf(0)
    x = p["alpha"] * mpmath.sqrt(ionic)
    long_range = -p["a_phi"] * (4 * ionic / p["b"]) * mpmath.log(1 + p["b"] * mpmath.sqrt(ionic))
    second = p["beta0"] + 2 * p["beta1"] * (1 - (1 + x) * mpmath.exp(-x)) / x**2
    third = p["c_phi"] / (2 * mpmath.sqrt(p["z_m"] * p["z_x"]))
    pairs = p["nu_m"] * p["nu_x"]
    return long_range + 2 * m**2 * pairs * (second + m * p["nu_m"] * p["z_m"] * third)


def pitzer(m: Any, p: dict[str, Any]) -> tuple[Any, Any]:
    """Return ln of the mean activity coefficient and the osmotic coefficient."""
    if m == 0:
        return mpmath.mpf(0), mpmath.mpf(1)
    nu = p["nu_m"] + p["nu_x"]
    slope = mpmath.diff(lambda v: gibbs(v, p), m)
    return slope / nu, 1 + (m * slope - gibbs(m, p)) / (m * nu)


def rows() -> list[str]:
    """Build every row: function, inputs, reference value."""
    out: list[str] = []

    def add(name: str, args: list[str], value: Any) -> None:
        out.append("\t".join([name, ",".join(args), str(mpmath.nstr(value, 17))]))

    a = "1.1743"
    for z_plus, z_minus in ((1, 1), (2, 1), (2, 2), (3, 1)):
        for ionic in MOLALITIES:
            limit = -mpmath.mpf(a) * z_plus * z_minus
            root = mpmath.sqrt(mpmath.mpf(ionic))
            head = [a, str(z_plus), str(z_minus), ionic]
            add("dhll_ln_gamma", head, limit * root)
            for ba in ("0", "1.5"):
                add("edh_ln_gamma", [a, ba, *head[1:]], limit * root / (1 + mpmath.mpf(ba) * root))
            linear = mpmath.mpf("0.3") * mpmath.mpf(ionic)
            add("davies_ln_gamma", head, limit * (root / (1 + root) - linear))
    for text in SALTS:
        salt = text.split()
        p = {k: mpmath.mpf(v) for k, v in zip(NAMES, salt, strict=True)}
        for m in MOLALITIES:
            ln_gamma, phi = pitzer(mpmath.mpf(m), p)
            add("pitzer_ln_gamma", [*salt, m], ln_gamma)
            add("pitzer_osmotic_coefficient", [*salt, m], phi)
    return out


def generate(date: str) -> None:
    """Write the table."""
    head = [
        (f"# generator: tools/oracle/gen_electrolyte.py 1.0; date {date}; "
         f"python {platform.python_version()}; mpmath {mpmath.__version__}"),
        "# source: mpmath at 50 digits; Pitzer: derivatives of the excess Gibbs energy",
        "# inputs are invented; Pitzer args: a_phi,beta0,beta1,c_phi,alpha,b,z_m,z_x,nu_m,nu_x,m",
        "function\targs\tvalue",
    ]
    with mpmath.workdps(50):
        body = rows()
    dest = ROOT / "tests/data"
    dest.mkdir(exist_ok=True)
    (dest / "electrolyte.tsv").write_text("\n".join(head + body) + "\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    generate(parser.parse_args().date)
