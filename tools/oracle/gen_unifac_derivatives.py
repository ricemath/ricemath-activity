"""Generate UNIFAC and Dortmund UNIFAC temperature and composition references at 60 digits."""

from __future__ import annotations

import argparse
import hashlib
import pathlib
import platform
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import formulas as fm

mp = fm.mpmath
ROOT = pathlib.Path(__file__).resolve().parents[2]
MODELS = ("unifac", "unifac_dortmund")
CASE_IDS = (301, 302, 305, 306)


def cases() -> dict[int, fm.Case]:
    """Read the invented UNIFAC inputs without changing the release fixtures."""
    result: dict[int, fm.Case] = {}
    for line in (ROOT / "tests/fixtures/cases.tsv").read_text().splitlines():
        if line.startswith(("#", "case")):
            continue
        cid, field, values = line.split("\t")
        result.setdefault(int(cid), {})[field] = [float(v) for v in values.split(",") if v != "-"]
    return result


def temperature(model: str, c: fm.Case, t: int, x: list[int]) -> tuple[list[fm.Num], fm.Num]:
    """O: differentiate activities in T; S: differentiate the Gibbs energy, compare both."""
    lng = getattr(fm, f"{model}_ln_gamma")
    gibbs = getattr(fm, f"{model}_gibbs_excess")
    xs = [mp.mpf(v) for v in x]
    derivatives = [mp.diff(lambda temp, i=i: lng(fm.Mp(), c, temp, xs)[i], t)
                   for i in range(len(x))]
    dg = mp.diff(lambda temp: gibbs(fm.Mp(), c, temp, xs)[0], t)
    weighted = sum(a * b for a, b in zip(xs, derivatives, strict=True)) / sum(xs)
    if abs(dg - weighted) > mp.mpf("1e-45") * max(1, abs(dg)):
        msg = f"O/S disagreement for {model}"
        raise ValueError(msg)
    return derivatives, -fm.Mp().gas() * t * t * dg


def composition(model: str, c: fm.Case, t: int, x: list[int]) -> list[fm.Num]:
    """Central differences of ln gamma in the mole amounts at 250 digits, times the sum."""
    lng = getattr(fm, f"{model}_ln_gamma")
    with mp.workdps(250):
        h, xs = mp.mpf("1e-120"), [mp.mpf(v) for v in x]
        tot, n = sum(xs), len(x)
        diffs = []
        for k in range(n):
            up = lng(fm.Mp(), c, t, [v + (h if j == k else 0) for j, v in enumerate(xs)])
            dn = lng(fm.Mp(), c, t, [v - (h if j == k else 0) for j, v in enumerate(xs)])
            diffs.append([tot * (u - d) / (2 * h) for u, d in zip(up, dn, strict=True)])
        return [mp.mpf(+diffs[k][i]) for i in range(n) for k in range(n)]


def row(name: str, cid: int, t: int, x: list[int], values: list[fm.Num]) -> str:
    """Serialize generated values and the rounding tolerance of the replay."""
    return "\t".join([name, str(cid), str(t), ",".join(map(str, x)),
                      ",".join(repr(float(v)) for v in values),
                      repr(float(max(1, *map(abs, values)))), "512"])


def generate(date: str) -> None:
    """Write the reference file and its manifest."""
    lines = [(f"# generator: tools/oracle/gen_unifac_derivatives.py 1.0; date {date}; "
              f"python {platform.python_version()}; mpmath {mp.__version__}"),
             "# O: mpmath differentiation of ln gamma, 60 digits; S: Gibbs derivative, 60 digits",
             "# dn: central difference step 1e-120 at 250 digits, times sum(x), row-major",
             "# invented inputs; |y-o|<=512 eps max(1,max|o|)",
             "function\tcase\tt\tx\to\tscale\tk"]
    all_cases = cases()
    for model in MODELS:
        for cid in CASE_IDS:
            c = all_cases[cid]
            n = int(c["n"][0])
            for x in ([*range(1, n + 1)], [0] * (n - 1) + [1], [0] + [1] * (n - 1)):
                if n == 2 and x == [0, 1] and cid != CASE_IDS[0]:
                    continue
                with mp.workdps(60):
                    derivatives, enthalpy = temperature(model, c, 320, x)
                lines += [row(f"{model}_ln_gamma_dt", cid, 320, x, derivatives),
                          row(f"{model}_excess_enthalpy", cid, 320, x, [enthalpy])]
                matrix = composition(model, c, 330, x)
                with mp.workdps(60):
                    lines.append(row(f"{model}_ln_gamma_dn", cid, 330, x, matrix))
    dest = ROOT / "tests/data/unifac_derivatives.tsv"
    dest.write_text("\n".join(lines) + "\n")
    paths = ["tools/oracle/gen_unifac_derivatives.py", "tests/data/unifac_derivatives.tsv"]
    manifest = [f"{hashlib.sha256((ROOT / p).read_bytes()).hexdigest()} 0 {p}" for p in paths]
    (ROOT / "tests/data/unifac_derivatives.MANIFEST").write_text("\n".join(manifest) + "\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    generate(parser.parse_args().date)
