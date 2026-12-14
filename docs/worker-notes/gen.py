"""Make python/README.md. Example outputs come from running the examples."""

import json
import os
import re
import subprocess
import sys

B = "https://github.com/ricemath/ricemath-activity/blob/main/"
chk = open("tools/check_pages.py").read()
ns: dict = {}
exec(chk.split("MARK =")[0].split("import re\nimport sys\n")[1], ns)
LANG, FOOT = ns["LANGUAGES"], ns["FOOTER"]

# plain words from functions.md
ft = open("docs/pages/functions.md").read()
PLAIN = {}
for m in re.finditer(r"^### (\S+)\n\n\*\*In plain words:\*\*(.*?)\n\n", ft, re.M | re.S):
    PLAIN[m.group(1)] = " ".join(m.group(2).split())
METHOD = {}
for m in re.finditer(r"^### (\S+)\n.*?\*\*Method:\*\* (.*?)\n", ft, re.M | re.S):
    METHOD[m.group(1)] = m.group(2).strip()


def run(code: str) -> str:
    env = dict(os.environ, PYTHONPATH="python")
    r = subprocess.run([sys.executable, "-c", code], capture_output=True, text=True, env=env)
    assert r.returncode == 0, (code, r.stderr)
    return r.stdout


def block(code: str) -> str:
    out = run(code)
    return f"```python\n{code}```\n\nOutput:\n\n```text\n{out}```\n"


IMP = "import pyrmathactivity as activity\n\n"
T = ("t", "float", "K", "Temperature.", "Finite and above 0. Do not use degrees Celsius.")
X = ("x", "Sequence[float]", "one amount unit, for example mol", "Amount of each component. The function turns the amounts into fractions.", "Each finite and at least 0. The sum is above 0. Length n.")
OUT = ("out", "MutableSequence[float]", "none", "List that gets the answers. The function writes into it.", "Exactly one entry for each component.")


def WORK(text):
    return ("work", "MutableSequence[float]", "none", "Spare list for the calculation. The function changes it.", text)


XY = ("x", "Sequence[float]", "one amount unit", "Amount of each component.", "Each finite and at least 0. The sum is above 0.")

IL = ("lambda_", "Interaction", "none", "Interaction table. Each entry is the natural logarithm of the Wilson number.", "Its size sets n, the number of components.")
IT = ("tau", "Interaction", "none", "Interaction table. Each entry is the number `tau`.", "Its size sets n.")
IA = ("alpha", "Sequence[float]", "none", "Non-randness numbers, n times n entries, row by row.", "Each finite and at least 0.")
IU = ("tau", "Interaction", "none", "Interaction table. Each entry is the natural logarithm of the UNIQUAC number.", "Its size sets n.")
RQ = [
    ("r", "Sequence[float]", "none", "Size number of each component.", "Each finite and above 0."),
    ("q", "Sequence[float]", "none", "Surface number of each component.", "Same length as `r`. Each finite and above 0."),
]
UG = ("groups", "Groups", "none", "The groups of the mixture.", "See `Groups`.")
UP = ("psi", "Interaction", "none", "Interaction table over the main groups. Each entry is the natural logarithm of the UNIFAC number.", "Its size equals the number of main groups (`m`).")
RV = [
    ("v", "Sequence[float]", "m^3/mol", "Molar volume of each component.", "At least one entry. Each finite and above 0."),
    ("delta", "Sequence[float]", "Pa^(1/2)", "Solubility parameter of each component.", "Same length as `v`. Each finite and at least 0."),
]
BIN = [
    ("a12", "float", "none", "First parameter of the model.", "Finite."),
    ("a21", "float", "none", "Second parameter of the model.", "Finite."),
    ("x1", "float", "none", "Mole fraction of component 1.", "Finite, from 0 to 1."),
]
LNG = "Returns a `tuple[float, ...]` with one entry for each component: the natural logarithm of its activity coefficient. It has no unit. Zero means ideal behaviour. The function also writes the same numbers into `out`."
GE = "Returns a `float` with no unit: the excess Gibbs energy of the mixture divided by `R T`."
ERR_ORDER = "`InvalidInputError` (also a `ValueError`): an input breaks its rules. The attribute `name` names the input. The function checks the inputs in this order: {order}. Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type. Use smaller or less extreme inputs."
SETS = "set"

MIX = IMP + "interaction = activity.Interaction(2, [0, -0.3, 0.2, 0], [0, -150, -420, 0])\nx = [0.4, 0.6]  # mole amounts\n"
NR = IMP + "tau = activity.Interaction(2, [0, 0.5, 0.8, 0])\nalpha = [0, 0.3, 0.3, 0]\nx = [0.4, 0.6]\n"
UQ = IMP + "tau = activity.Interaction(2, [0, -0.2, 0.3, 0])\nr, q = [0.92, 2.11], [1.4, 1.97]\nx = [0.4, 0.6]\n"
UF = (IMP + "groups = activity.Groups(n=2, m=2, r=[0.9, 1.1, 1.6], q=[0.85, 1.0, 1.4], main=[0, 0, 1], nu=[1, 1, 0, 0, 0, 1])\n"
      "psi = activity.Interaction(2, [0, 0.4, -0.2, 0])\nx = [0.4, 0.6]\nwork = [0.0] * activity.unifac_work_len(2, 3)\n")
RG = IMP + "v = [1.0e-4, 5.0e-5]\ndelta = [15000.0, 22000.0]\nx = [0.4, 0.6]\n"
BN = IMP + "result = activity.{f}(0.5, 0.8, 0.3)\n"
VLE = (IMP + "interaction = activity.Interaction(2, [0, -0.3, 0.2, 0], [0, -150, -420, 0])\npsat = [1.0e5, 5.0e4]  # Pa\n\n\n"
       "def ln_gamma(x, out):\n    activity.wilson_ln_gamma(interaction, 350, x, [0.0, 0.0], out)\n\n\n")


def pr_vec(v):
    return f'print(" ".join(f"{{value:.6f}}" for value in {v}))\n'


FUNCS = []


def add(name, call, inputs, result, errors, example, method=None, plain=None, kind="model"):
    FUNCS.append(dict(name=name, call=call, inputs=inputs, result=result, errors=errors, example=example, method=method, plain=plain))


def vecex(pre, call, extra=""):
    return pre + extra + f"out = [0.0, 0.0]\nresult = activity.{call}\n" + pr_vec("result")


# Wilson
add("wilson_ln_gamma", "(lambda_: Interaction, t: float, x: Sequence[float], work: MutableSequence[float], out: MutableSequence[float]) -> tuple[float, ...]",
    [IL, T, X, WORK("At least `n` entries."), OUT], LNG, ERR_ORDER.format(order="`t`, `x`, `work`, `out`"),
    MIX + "work, out = [0.0, 0.0], [0.0, 0.0]\nresult = activity.wilson_ln_gamma(interaction, 350, x, work, out)\n" + pr_vec("result"))
add("wilson_gibbs_excess", "(lambda_: Interaction, t: float, x: Sequence[float]) -> float",
    [IL, T, X], GE, ERR_ORDER.format(order="`t`, `x`"),
    MIX + "print(f\"{activity.wilson_gibbs_excess(interaction, 350, x):.6f}\")\n")
# NRTL
add("nrtl_ln_gamma", "(tau: Interaction, alpha: Sequence[float], t: float, x: Sequence[float], work: MutableSequence[float], out: MutableSequence[float]) -> tuple[float, ...]",
    [IT, IA, T, X, WORK("At least `2 * n` entries."), OUT], LNG, ERR_ORDER.format(order="`alpha`, `t`, `x`, `work`, `out`"),
    NR + "work, out = [0.0] * 4, [0.0, 0.0]\nresult = activity.nrtl_ln_gamma(tau, alpha, 330, x, work, out)\n" + pr_vec("result"))
add("nrtl_gibbs_excess", "(tau: Interaction, alpha: Sequence[float], t: float, x: Sequence[float]) -> float",
    [IT, IA, T, X], GE, ERR_ORDER.format(order="`alpha`, `t`, `x`"),
    NR + "print(f\"{activity.nrtl_gibbs_excess(tau, alpha, 330, x):.6f}\")\n")
add("nrtl_ln_gamma_dn", "(tau: Interaction, alpha: Sequence[float], t: float, x: Sequence[float], work: MutableSequence[float], out: MutableSequence[float]) -> tuple[float, ...]",
    [IT, IA, T, X, WORK("At least `2 * n` entries."), ("out", "MutableSequence[float]", "none", "List that gets the answers.", "Exactly `n * n` entries.")],
    "Returns a `tuple[float, ...]` with `n * n` entries, row by row. Entry `[i * n + j]` is the sum of the amounts times the change of `ln gamma` of component `i` when the amount of component `j` changes, at constant temperature. It has no unit. The function also writes the numbers into `out`.",
    ERR_ORDER.format(order="`alpha`, `t`, `x`, `work`, `out`"),
    NR + "work, out = [0.0] * 4, [0.0] * 4\nresult = activity.nrtl_ln_gamma_dn(tau, alpha, 330, x, work, out)\n" + pr_vec("result"),
    method="It differentiates the NRTL equations with the chain rule, in f64.",
    plain="Tells you how the activity numbers of the NRTL model change when you add a little of one component. You need it for stability and phase-split work.")
# UNIQUAC
add("uniquac_ln_gamma", "(r: Sequence[float], q: Sequence[float], tau: Interaction, t: float, x: Sequence[float], work: MutableSequence[float], out: MutableSequence[float]) -> tuple[float, ...]",
    RQ + [IU, T, X, WORK("At least `n` entries."), OUT], LNG, ERR_ORDER.format(order="`r`, `q`, `t`, `x`, `work`, `out`"),
    UQ + "work, out = [0.0, 0.0], [0.0, 0.0]\nresult = activity.uniquac_ln_gamma(r, q, tau, 300, x, work, out)\n" + pr_vec("result"))
add("uniquac_gibbs_excess", "(r: Sequence[float], q: Sequence[float], tau: Interaction, t: float, x: Sequence[float]) -> float",
    RQ + [IU, T, X], GE, ERR_ORDER.format(order="`r`, `q`, `t`, `x`"),
    UQ + "print(f\"{activity.uniquac_gibbs_excess(r, q, tau, 300, x):.6f}\")\n")
add("uniquac_ln_gamma_dn", "(r: Sequence[float], q: Sequence[float], tau: Interaction, t: float, x: Sequence[float], work: MutableSequence[float], out: MutableSequence[float]) -> tuple[float, ...]",
    RQ + [IU, T, X, WORK("Use at least `4 * n` entries to be safe."), ("out", "MutableSequence[float]", "none", "List that gets the answers.", "Exactly `n * n` entries.")],
    "Returns a `tuple[float, ...]` with `n * n` entries, row by row. Entry `[i * n + j]` is the sum of the amounts times the change of `ln gamma` of component `i` when the amount of component `j` changes, at constant temperature. It has no unit. The function also writes the numbers into `out`.",
    ERR_ORDER.format(order="`r`, `q`, `t`, `x`, `work`, `out`"),
    UQ + "work, out = [0.0] * 8, [0.0] * 4\nresult = activity.uniquac_ln_gamma_dn(r, q, tau, 300, x, work, out)\n" + pr_vec("result"),
    method="It differentiates the UNIQUAC equations, in f64.",
    plain="Tells you how the activity numbers of the UNIQUAC model change when you add a little of one component. You need it for stability and phase-split work.")
# UNIFAC
add("unifac_work_len", "(n: int, g: int) -> int",
    [("n", "int", "none", "Number of components.", "Whole number above 0."), ("g", "int", "none", "Number of subgroups.", "Whole number above 0.")],
    "Returns an `int`: the length `3 * g + n`, the number of f64 entries of the work list.", "This function raises no error for normal inputs.",
    IMP + "print(activity.unifac_work_len(2, 3))\n")
for nm, fn in (("unifac", ""), ("unifac_dortmund", "")):
    label = "original UNIFAC" if nm == "unifac" else "Dortmund UNIFAC"
    add(f"{nm}_ln_gamma", f"(groups: Groups, psi: Interaction, t: float, x: Sequence[float], work: MutableSequence[float], out: MutableSequence[float]) -> tuple[float, ...]",
        [UG, UP, T, X, WORK("At least `unifac_work_len(n, g)` entries. `g` is the number of subgroups."), OUT], LNG, ERR_ORDER.format(order="`psi`, `t`, `x`, `work`, `out`"),
        UF + f"out = [0.0, 0.0]\nresult = activity.{nm}_ln_gamma(groups, psi, 330, x, work, out)\n" + pr_vec("result"))
    add(f"{nm}_gibbs_excess", "(groups: Groups, psi: Interaction, t: float, x: Sequence[float], work: MutableSequence[float]) -> float",
        [UG, UP, T, X, WORK("At least `unifac_work_len(n, g)` entries.")], GE, ERR_ORDER.format(order="`psi`, `t`, `x`, `work`"),
        UF + f"print(f\"{{activity.{nm}_gibbs_excess(groups, psi, 330, x, work):.6f}}\")\n")
# Regular
for nm in ("regular", "regular_flory_huggins"):
    add(f"{nm}_ln_gamma", "(v: Sequence[float], delta: Sequence[float], t: float, x: Sequence[float], out: MutableSequence[float]) -> tuple[float, ...]",
        RV + [T, X, OUT], LNG, ERR_ORDER.format(order="`v`, `delta`, `t`, `x`, `out`"),
        RG + f"out = [0.0, 0.0]\nresult = activity.{nm}_ln_gamma(v, delta, 300, x, out)\n" + pr_vec("result"))
    add(f"{nm}_gibbs_excess", "(v: Sequence[float], delta: Sequence[float], t: float, x: Sequence[float]) -> float",
        RV + [T, X], GE, ERR_ORDER.format(order="`v`, `delta`, `t`, `x`"),
        RG + f"print(f\"{{activity.{nm}_gibbs_excess(v, delta, 300, x):.6f}}\")\n")
    sz = "" if nm == "regular" else " with the Flory-Huggins size term"
    add(f"{nm}_ln_gamma_dn", "(v: Sequence[float], delta: Sequence[float], t: float, x: Sequence[float], out: MutableSequence[float]) -> tuple[float, ...]",
        RV + [T, X, ("out", "MutableSequence[float]", "none", "List that gets the answers.", "Exactly `n * n` entries.")],
        "Returns a `tuple[float, ...]` with `n * n` entries, row by row. Entry `[i * n + j]` is the sum of the amounts times the change of `ln gamma` of component `i` when the amount of component `j` changes, at constant temperature. It has no unit. The function also writes the numbers into `out`.",
        ERR_ORDER.format(order="`v`, `delta`, `t`, `x`, `out`"),
        RG + f"out = [0.0] * 4\nresult = activity.{nm}_ln_gamma_dn(v, delta, 300, x, out)\n" + pr_vec("result"),
        method="It differentiates the " + ("energy term alone." if nm == "regular" else "energy term and the size term."),
        plain=f"Tells you how the activity numbers of the regular solution model{sz} change when you add a little of one component. You need it for stability and phase-split work.")
# Binary
for nm, lab in (("margules", "Margules"), ("van_laar", "Van Laar")):
    extra = " " + ("The parameters `a12` and `a21` must be both 0, both above 0, or both below 0." if nm == "van_laar" else "")
    berr = "`InvalidInputError` (also a `ValueError`): `a12`, `a21` or `x1` is not finite, or `x1` is outside 0 to 1." + extra + " Correct the input that `name` shows. `NoValueError` (also an `ArithmeticError`): the result is not finite or does not fit the output type."
    sig = "(a12: float, a21: float, x1: float)"
    add(f"{nm}_ln_gamma", sig + " -> tuple[float, float]", BIN, "Returns a `tuple` of two floats: the natural logarithm of the activity coefficient of component 1 and of component 2. They have no unit.", berr,
        BN.format(f=f"{nm}_ln_gamma") + pr_vec("result"))
    add(f"{nm}_gibbs_excess", sig + " -> float", BIN, GE, berr, BN.format(f=f"{nm}_gibbs_excess") + 'print(f"{result:.6f}")\n')
    add(f"{nm}_ln_gamma_dx", sig + " -> tuple[float, float]", BIN,
        "Returns a `tuple` of two floats: the change of `ln gamma` of component 1 and of component 2 when `x1` changes. They have no unit.", berr,
        BN.format(f=f"{nm}_ln_gamma_dx") + pr_vec("result"),
        method=f"It differentiates the closed {lab} equations by `x1`.",
        plain=f"Tells you how the activity numbers of two liquids change when the share of component 1 changes, with the {lab} equation. You need it for stability work.")
    add(f"{nm}_stability", sig + " -> float", BIN,
        "Returns a `float` with no unit: the stability number `D = 1 + x1 * d(ln gamma 1) / d(x1)`. A value below 0 means that the mixture is unstable and can split into two liquids.", berr,
        BN.format(f=f"{nm}_stability") + 'print(f"{result:.6f}")\n',
        method=f"It computes `D = 1 + x1 * d(ln gamma 1) / d(x1)` from the closed {lab} equations.",
        plain=f"Tells you if a mixture of two liquids is stable, with the {lab} equation. You need it to find out if the mixture can split into two liquid layers.")
# VLE
PS = ("psat", "Sequence[float]", "pressure unit, for example Pa", "Saturation pressure of each pure component at the temperature of the model.", "At least one entry. Each finite and above 0.")
LG = ("ln_gamma", "Callable[[Sequence[float], MutableSequence[float]], None]", "none", "Your function `ln_gamma(x, out)`. It gets the liquid composition and writes `ln gamma` of each component into `out`. It returns `None`.", "Minus infinity is allowed. Plus infinity and NaN are not.")
add("bubble_pressure", "(psat: Sequence[float], x: Sequence[float], ln_gamma: Callable[[Sequence[float], MutableSequence[float]], None], y: MutableSequence[float]) -> float",
    [PS, ("x", "Sequence[float]", "one amount unit", "Amount of each component in the liquid.", "Same length as `psat`. Each finite and at least 0. The sum is above 0."), LG,
     ("y", "MutableSequence[float]", "none", "List that gets the vapour fractions.", "Exactly one entry for each component.")],
    "Returns a `float`: the bubble pressure, in the unit of `psat`. The function also writes the vapour fractions into `y`.",
    "`InvalidInputError` (also a `ValueError`): `psat` is empty or has an entry that is not above 0, or `x` has the wrong length or a bad number, or `y` has the wrong length. The function checks them in this order. Correct the input that `name` shows. `NoValueError`: the pressure or a fraction is not finite. Your `ln_gamma` function can also raise an exception. Python raises it again after the call.",
    VLE + "y = [0.0, 0.0]\npressure = activity.bubble_pressure(psat, [0.4, 0.6], ln_gamma, y)\nprint(f\"{pressure:.2f} \" + \" \".join(f\"{v:.6f}\" for v in y))\n")
add("dew_pressure", "(psat: Sequence[float], y: Sequence[float], ln_gamma: Callable[[Sequence[float], MutableSequence[float]], None], work: MutableSequence[float], x: MutableSequence[float]) -> float",
    [PS, ("y", "Sequence[float]", "one amount unit", "Amount of each component in the vapour.", "Same length as `psat`. Each finite and at least 0. The sum is above 0."), LG,
     WORK("At least as long as `psat`."), ("x", "MutableSequence[float]", "none", "List that gets the liquid fractions.", "Exactly one entry for each component.")],
    "Returns a `float`: the dew pressure, in the unit of `psat`. The function also writes the liquid fractions into `x`.",
    "`InvalidInputError` (also a `ValueError`): `psat` is empty or has an entry that is not above 0, or `y` has the wrong length or a bad number, or `work` is too short, or `x` has the wrong length. The function checks them in this order. Correct the input that `name` shows. `NoValueError`: the pressure or a fraction is not finite. `NotConvergedError` (also an `ArithmeticError`): the search does not settle in 200 steps. Check `psat` and the model parameters. Your `ln_gamma` function can also raise an exception. Python raises it again after the call.",
    VLE + "x = [0.0, 0.0]\npressure = activity.dew_pressure(psat, [0.5, 0.5], ln_gamma, [0.0, 0.0], x)\nprint(f\"{pressure:.2f} \" + \" \".join(f\"{v:.6f}\" for v in x))\n")

ORDER = [f["name"] for f in FUNCS]

# release notes and accuracy
rep = json.load(open("docs/validation-report.json"))
w = max(rep, key=lambda r: r["worst"])
w64 = max((r for r in rep if r["type"] == "f64"), key=lambda r: r["worst"])
TEXT = {}

parts = []
parts.append("# pyrmathactivity\n\n" + LANG + "\n\n")
INTRO = ft.split("## In plain words\n\n",1)[1].split("\n\n",1)[0]
parts.append(
    "`pyrmathactivity` is a Python package for the thermodynamics of liquid mixtures.\n\n"
    + INTRO + "\n\n"
    "The package also gives the excess Gibbs energy of a mixture, and the bubble and dew pressures by the modified Raoult law.\n"
    "The models are Wilson, NRTL, UNIQUAC, original and Dortmund UNIFAC, regular solution, Margules and Van Laar.\n"
    "You supply all model and group parameters, because the package has no parameter tables.\n"
    "You do not need to know Rust. The package has type hints and no runtime dependency.\n\n"
)
parts.append(
    "## Install\n\n```sh\npip install pyrmathactivity\n```\n\n"
    "Then import the package:\n\n```python\nimport pyrmathactivity as activity\n```\n\n"
    "- You need Python 3.11 or newer.\n- Release 0.1.1 is on PyPI.\n- There are wheels for Linux x86_64 and aarch64 (manylinux and musllinux), macOS x86_64 and arm64, and Windows x64.\n"
    "- A wheel has no runtime dependency.\n\n"
    f"Read the [install guide]({B}docs/python-install.md), the [wheel notes]({B}docs/python-wheels.md) and the [Python notes]({B}docs/python-notes.md).\n"
    f"For a build from source, and for details of the binding, read the [Python guide]({B}docs/python.md).\n\n"
)
q1 = block(MIX + "work, out = [0.0, 0.0], [0.0, 0.0]\nln_gamma = activity.wilson_ln_gamma(interaction, 350, x, work, out)\n"
           "print(f\"ln gamma: {ln_gamma[0]:.6f} {ln_gamma[1]:.6f}\")\nge = activity.wilson_gibbs_excess(interaction, 350, x)\nprint(f\"gE/(R T): {ge:.6f}\")\n")
q2 = block(IMP + "try:\n    activity.margules_ln_gamma(0.5, 0.8, 2.0)\nexcept activity.InvalidInputError as error:\n"
           "    print(f\"{error.kind_name}: {error.name}: {error.reason}\")\n    print(f\"position {error.position}\")\n")
parts.append(
    "## Quick start\n\nThis program uses the Wilson model at 350 K. The parameters are examples only. Use parameters that fit your mixture.\n"
    "The list `x` holds the amounts of the two components. The lists `work` and `out` are lists that the function fills.\n\n" + q1 +
    "\nThis program shows an error. The mole fraction `x1` must be from 0 to 1, so the call raises `InvalidInputError`.\n\n" + q2 + "\n")
# index
idx = ["## Functions\n\n"
       "Each function has its own section below. `ln gamma` is the natural logarithm of the activity coefficient. "
       "`gE/(R T)` is the excess Gibbs energy divided by the gas constant `R` and the temperature `T`. Temperature is in K.\n"
       "Each function also has an `_f32` form, for example `wilson_ln_gamma_f32`. It has the same arguments and result. "
       "It narrows the inputs to f32, calculates in f64 and rounds the outputs to f32. Python shows both as `float`.\n\n"
       "Input classes: [`Interaction`](#interaction), [`Groups`](#groups).\n\n"]
fam = [("Wilson", "wilson"), ("NRTL", "nrtl"), ("UNIQUAC", "uniquac"), ("Original UNIFAC", "unifac_"), ("Dortmund UNIFAC", "unifac_dortmund"),
       ("Regular solution", "regular_ln|regular_gibbs|regular_ln_gamma_dn"), ("Regular solution with Flory-Huggins term", "regular_flory"),
       ("Binary Margules", "margules"), ("Binary Van Laar", "van_laar"), ("Bubble and dew pressure", "bubble|dew")]


def link(n):
    return f"[`{n}`](#{n})"


def anchor(n):
    return n.replace("_", "")


def fam_of(n):
    if n.startswith("unifac_dortmund"):
        return "Dortmund UNIFAC"
    if n.startswith("unifac"):
        return "Original UNIFAC"
    if n.startswith("regular_flory"):
        return "Regular solution with Flory-Huggins term"
    if n.startswith("regular"):
        return "Regular solution"
    for lab, key in (("Wilson", "wilson"), ("NRTL", "nrtl"), ("UNIQUAC", "uniquac"), ("Binary Margules", "margules"), ("Binary Van Laar", "van_laar")):
        if n.startswith(key):
            return lab
    return "Bubble and dew pressure"


groups_ = {}
for n in ORDER:
    groups_.setdefault(fam_of(n), []).append(n)
for lab, ns_ in groups_.items():
    idx.append(f"- {lab}: " + ", ".join(link(n) for n in ns_) + "\n")
parts.append("".join(idx) + "\n")

# classes
ic = block(IMP + "interaction = activity.Interaction(2, [0, -0.3, 0.2, 0], [0, -150, -420, 0])\nprint(interaction.n)\n")
parts.append(
    "### Interaction\n\n- **In plain words:** " + PLAIN["Interaction::new"] + "\n\n"
    "- **Call:** `Interaction(n: int, a=(), b=(), e=(), f=())`\n"
    "- **Fields:** `n`, `a`, `b`, `e`, `f`. The class keeps the values that you give. The functions check them when you call a model.\n"
    "- **Inputs:**\n\n"
    "| Name | Type | Unit | Meaning | Limits |\n|---|---|---|---|---|\n"
    "| `n` | `int` | none | Number of rows and columns. | Whole number above 0. |\n"
    "| `a`, `b`, `e`, `f` | `Sequence[float]` | `a`, `e`: none. `b`: K. `f`: 1/K | Four tables of `n * n` numbers, row by row. The model uses `a + b/T + e ln T + f T`. | Empty (all 0) or `n * n` entries. Each finite. The diagonal is 0. |\n\n"
    "- **Errors:** The class raises no error. A model function raises `InvalidInputError` for a table that breaks the limits.\n"
    "- **Example:**\n\n" + ic + "\n"
    "- **Method:** It stores the inputs. The sum `a + b/T + e ln T + f T` gives each entry at the temperature `T`.\n\n"
)
gc = block(IMP + "groups = activity.Groups(n=2, m=2, r=[0.9, 1.1, 1.6], q=[0.85, 1.0, 1.4], main=[0, 0, 1], nu=[1, 1, 0, 0, 0, 1])\nprint(groups.n, groups.m)\n")
parts.append(
    "### Groups\n\n- **In plain words:** " + PLAIN["Groups::new"] + "\n\n"
    "- **Call:** `Groups(n: int, m: int, r: Sequence[float], q: Sequence[float], main: Sequence[int], nu: Sequence[float])`\n"
    "- **Fields:** `n`, `m`, `r`, `q`, `main`, `nu`. The class keeps the values that you give.\n"
    "- **Inputs:**\n\n"
    "| Name | Type | Unit | Meaning | Limits |\n|---|---|---|---|---|\n"
    "| `n` | `int` | none | Number of components. | Whole number above 0. |\n"
    "| `m` | `int` | none | Number of main groups. | Whole number above 0. |\n"
    "| `r` | `Sequence[float]` | none | Size number of each subgroup. | At least one entry. Each finite and above 0. |\n"
    "| `q` | `Sequence[float]` | none | Surface number of each subgroup. | Same length as `r`. Each finite and above 0. |\n"
    "| `main` | `Sequence[int]` | none | Main group of each subgroup, as an index. | Same length as `r`. Each below `m`. |\n"
    "| `nu` | `Sequence[float]` | none | How many times each subgroup is in each component, one component after the other. | `n` times the length of `r` entries. Each a finite whole number, 0 or more. Each component has a group. |\n\n"
    "- **Errors:** The class raises no error. A UNIFAC function raises `InvalidInputError` for groups that break the limits.\n"
    "- **Example:** The numbers are examples only.\n\n" + gc + "\n"
    "- **Method:** It stores the inputs. The UNIFAC functions check them.\n\n"
)

for f in FUNCS:
    n = f["name"]
    plain = f["plain"] or PLAIN[n]
    method = f["method"] or METHOD[n]
    s = f"### `{n}`\n\n- **In plain words:** {plain}\n\n"
    s += f"- **Call:** `{n}{f['call']}`\n  - The `_f32` form is `{n}_f32`. It has the same arguments and result.\n"
    s += "- **Inputs:**\n\n| Name | Type | Unit | Meaning | Limits |\n|---|---|---|---|---|\n"
    for r in f["inputs"]:
        s += "| " + " | ".join(f"`{c}`" if i < 2 and i != 1 else (f"`{c}`" if i == 1 else c) for i, c in enumerate(r)) + " |\n"
    s += f"\n- **Result:** {f['result']}\n"
    s += f"- **Errors:** {f['errors']}\n"
    s += "- **Example:**\n\n" + block(f["example"]) + "\n"
    s += f"- **Method:** {method}\n\n"
    parts.append(s)

errcode = block(IMP + "try:\n    activity.margules_ln_gamma(0.5, 0.8, 2.0)\nexcept activity.ActivityError as error:\n"
                "    print(type(error).__name__, isinstance(error, ValueError))\n    print(error.status, error.kind_name, error.name, error.position)\n    print(error.reason)\n")
parts.append(
    "## Errors\n\nEach numerical error is a subclass of `ActivityError`. Catch `ActivityError` to catch all of them.\n\n"
    "- `InvalidInputError` (also a `ValueError`): an input breaks its rules.\n"
    "- `NoValueError` (also an `ArithmeticError`): a value is not finite.\n"
    "- `NotConvergedError` (also an `ArithmeticError`): `dew_pressure` does not converge in 200 iterations.\n"
    "- `NullPointerError` (also a `ValueError`): the native library got a null pointer.\n"
    "- `PanicError`: the native code stopped with a panic.\n"
    "- `UnknownError`: the error kind is unknown.\n"
    "- `LibraryNotFoundError` (also an `OSError`): the native library did not load.\n\n"
    "An error has these attributes:\n\n"
    "- `status`: the full status code, a whole number.\n- `kind`: the kind of error, an `ErrorKind` value.\n- `kind_name`: the name of the kind, for example `invalid_input`.\n"
    "- `name`: the name of the input that caused the error.\n- `reason`: a sentence that tells the cause.\n- `position`: the zero-based position of the argument, or `None`.\n\n"
    "Read the attributes in an `except` block:\n\n" + errcode + "\n"
    f"The [Python guide]({B}docs/python.md) has more details of the binding.\n\n"
    "## Number types\n\n"
    "Pass numbers as Python `float` or `int` values.\n"
    "Plain functions use f64 inputs and results.\n"
    "`_f32` functions narrow the inputs to f32, calculate in f64 and round the outputs to f32.\n"
    "Python shows both as `float`. Pass mutable lists for the `out` and `work` arguments.\n\n"
)
parts.append(
    "## Accuracy\n\n"
    f"The [validation report]({B}docs/validation-report.json) covers 20 numerical functions for the two float types.\n"
    "It has 2,651 f64 rows (292 error rows) and 2,643 f32 rows (296 error rows).\n"
    "The tests compare the results with a 60-digit mpmath oracle and check thermodynamic identities.\n"
    "The `worst` values are the largest measured errors, in units of `eps * scale`. `eps` is the rounding step of the float type.\n"
    f"The largest value is {w['worst']} for `{w['key']}` with {w['type']}. The largest f64 value is {w64['worst']} for `{w64['key']}`.\n"
    "These values are measured errors, not bounds for all inputs. No test compares with an independent library.\n\n"
)
parts.append(
    "## Release notes\n\nNewest first. The full list is in the [changelog](" + B + "CHANGELOG.md).\n\n"
    "### 0.1.1 (2026-12-10)\n\n"
    "- First release on PyPI.\n"
    "- Functions for the Wilson, NRTL, UNIQUAC, original UNIFAC, Dortmund UNIFAC, regular solution (with and without the Flory-Huggins term), Margules and Van Laar models.\n"
    "- Mole number derivatives (`nrtl_ln_gamma_dn`, `uniquac_ln_gamma_dn`, `regular_ln_gamma_dn`, `regular_flory_huggins_ln_gamma_dn`).\n"
    "- Composition derivatives and stability numbers for the binary models.\n"
    "- Bubble and dew pressure by the modified Raoult law.\n"
    "- An `_f32` form of each numerical function. Type hints. No runtime dependency.\n\n"
    "## Help\n\n"
    "If you find a fault or have a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-activity/issues).\n\n"
)
parts.append(FOOT + "\n")
open("python/README.md", "w").write("".join(parts))
print("ok", len(FUNCS))
