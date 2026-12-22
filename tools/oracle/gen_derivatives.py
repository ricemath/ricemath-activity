"""Generate temperature and Wilson amount derivatives, independently of Rust, at 50 digits."""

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


def cases() -> dict[int, fm.Case]:
    """Read invented inputs without changing the release fixtures."""
    result: dict[int, fm.Case] = {}
    for line in (ROOT / "tests/fixtures/cases.tsv").read_text().splitlines():
        if line.startswith(("#", "case")):
            continue
        cid, field, values = line.split("\t")
        result.setdefault(int(cid), {})[field] = [float(v) for v in values.split(",") if v != "-"]
    return result


def reference(model: str, c: fm.Case, t: int, x: list[int]) -> tuple[list[fm.Num], fm.Num]:
    """O: differentiate activities; S: differentiate closed molar Gibbs energy."""
    lng = getattr(fm, f"{model}_ln_gamma")
    gibbs = getattr(fm, f"{model}_gibbs_excess")
    xs = [mp.mpf(v) for v in x]

    def parameters(temp: fm.Num) -> fm.Case:
        cc = c.copy()
        if model == "nrtl":
            cc["alpha"] = [mp.mpf(a) * (1 + (temp - t) / 1024) for a in c["alpha"]]
        return cc

    derivatives = [mp.diff(lambda temp, i=i: lng(fm.Mp(), parameters(temp), temp, xs)[i], t)
                   for i in range(len(x))]
    dg = mp.diff(lambda temp: gibbs(fm.Mp(), parameters(temp), temp, xs)[0], t)
    weighted = sum(a * b for a, b in zip(xs, derivatives, strict=True)) / sum(xs)
    if abs(dg - weighted) > mp.mpf("1e-45") * max(1, abs(dg)):
        msg = f"O/S disagreement for {model}"
        raise ValueError(msg)
    return derivatives, -fm.Mp().gas() * t * t * dg


def row(name: str, cid: int, x: list[int], values: list[fm.Num]) -> str:
    """Serialize generated values and a conservative rounding tolerance."""
    return "\t".join([name, str(cid), "320", ",".join(map(str, x)),
                      ",".join(repr(float(v)) for v in values),
                      repr(float(max(1, *map(abs, values)))), "512"])


def matrix_reference(c: fm.Case, x: list[int]) -> list[fm.Num]:
    """Compare activity derivatives to the extensive Gibbs Hessian."""
    xs = [mp.mpf(v) for v in x]
    matrix = []
    for i in range(len(x)):
        for j in range(len(x)):
            def activity(h: fm.Num, i: int = i, j: int = j) -> fm.Num:
                yy = [v + (h if k == j else 0) for k, v in enumerate(xs)]
                return fm.wilson_ln_gamma(fm.Mp(), c, 320, yy)[i]

            def extensive(u: fm.Num, v: fm.Num, i: int = i, j: int = j) -> fm.Num:
                yy = [a + (u if k == i else 0) + (v if k == j else 0)
                      for k, a in enumerate(xs)]
                return sum(yy) * fm.wilson_gibbs_excess(fm.Mp(), c, 320, yy)[0]

            value = sum(xs) * mp.diff(activity, 0)
            second = sum(xs) * mp.diff(extensive, (0, 0), (1, 1))
            if abs(value - second) > mp.mpf("1e-45") * max(1, abs(value)):
                msg = "Wilson amount O/S disagreement"
                raise ValueError(msg)
            matrix.append(value)
    return matrix


def generate(date: str) -> None:
    """Write generated references; compare independent thermodynamic routes first."""
    header = [(f"# generator: tools/oracle/gen_derivatives.py 1.0; date {date}; "
              f"python {platform.python_version()}; mpmath {mp.__version__}"),
              "# O: mpmath differentiation, 50 digits; S: Gibbs derivative, 50 digits",
              "# invented inputs; alpha_dt=alpha/1024; |y-o|<=512 eps max(1,max|o|)",
              "function\tcase\tt\tx\to\tscale\tk"]
    temp, amount = header.copy(), header.copy()
    all_cases = cases()
    with mp.workdps(50):
        for model, ids in (("wilson", (1, 2, 3, 4, 5)), ("nrtl", (101, 102, 103, 104, 105)),
                           ("uniquac", (201, 202, 203, 204, 205))):
            for cid in ids:
                c = all_cases[cid]
                n = int(c["n"][0])
                points = [list(range(1, n + 1)), [0] * (n - 1) + [1]]
                for x in points:
                    derivatives, enthalpy = reference(model, c, 320, x)
                    temp += [row(f"{model}_ln_gamma_dt", cid, x, derivatives),
                             row(f"{model}_excess_enthalpy", cid, x, [enthalpy])]
                    if model != "wilson":
                        continue
                    amount.append(row("wilson_ln_gamma_dn", cid, x, matrix_reference(c, x)))
    for name, lines in (("t", temp), ("n", amount)):
        (ROOT / f"tests/data/derivatives_{name}.tsv").write_text("\n".join(lines) + "\n")
    paths = ["tools/oracle/gen_derivatives.py", "tests/data/derivatives_t.tsv",
             "tests/data/derivatives_n.tsv"]
    manifest = [f"{hashlib.sha256((ROOT / path).read_bytes()).hexdigest()} 0 {path}"
                for path in paths]
    (ROOT / "tests/data/derivatives.MANIFEST").write_text("\n".join(manifest) + "\n")



if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    generate(parser.parse_args().date)
