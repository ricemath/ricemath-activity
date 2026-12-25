"""Rewrite the UNIFAC derivative sections of docs/c-api.md in the full section form."""
import re, subprocess, sys, tempfile, os

path = "docs/c-api.md"
lines = open(path, encoding="utf8").read().split("\n")
text = "\n".join(lines)
shared = re.search(r"<!-- shared data of the examples -->\n```c\n(.*?)\n```", text, re.S).group(1)

start = next(i for i, l in enumerate(lines) if l == "### unifac_ln_gamma_dt")
stop = next(i for i, l in enumerate(lines) if i > start and l.startswith("**[justanyone.com]"))
old = lines[start:stop]
tech = next(i for i, l in enumerate(lines) if l == "## Technical notes")

def sections(block):
    out, cur = {}, None
    for l in block:
        if l.startswith("### "):
            cur = l[4:]; out[cur] = []
        elif cur:
            out[cur].append(l)
    return out

old_secs = sections(old)
HEAD = "const rm_activity_unifac *model, double t, const double *x, size_t x_len, double *work, size_t work_len, double *out, size_t out_len, rm_activity_error_detail *detail"
HEAD1 = HEAD.replace("double *out, size_t out_len", "double *out")
ROWS = [
 ("model", "const rm_activity_unifac *", "see structs", "UNIFAC model parameters. The caller owns it.", "Not null."),
 ("t", "double", "K", "Temperature.", "Finite and above 0."),
 ("x", "const double *", "mole amounts", "Amount of each component. The caller owns it.", "Not null. Each finite and 0 or more. Sum above 0."),
 ("x_len", "size_t", "entries", "Number of entries in `x`.", "Equals `n`."),
 ("work", "double *", "none", "Scratch memory that you own. It is always `double`.", "Not null. At least `work_len` entries."),
 ("work_len", "size_t", "entries", "Number of entries in `work`.", "At least the value of the work length function."),
]
def table(rows):
    t = ["| Name | Type | Unit | Meaning | Limits |", "|---|---|---|---|---|"]
    t += [f"| `{a}` | `{b}` | {c} | {d} | {e} |" for a, b, c, d, e in rows]
    return t
DET = ("detail", "rm_activity_error_detail *", "none", "Place for the error detail. The caller owns it.", "May be null. Then no detail is written.")

def func(name, plain, decl, outrows, result, method, example):
    s = old_secs[name]
    body = [f"### {name}", ""]
    body += s[1:]
    while body and body[-1] == "":
        body.pop()
    body += ["", f"**In plain words:** {plain}", "", "**Inputs:**", ""] + table(outrows + [DET])
    body += ["", f"**Result:** {result}", "",
             "**Errors:** Inputs or lengths are invalid, or calculations have no finite result. The status and detail identify the error.", "",
             f"**Method:** {method}", "",
             "Declaration (the `_f32` form uses float inputs and results, with double scratch):" if "work_len" not in name else "Declaration:", "",
             "```text", decl, "```", "", "**Example:**", "", "```c"] + example + ["```", "", "```text", "@@OUT@@", "```", ""]
    return body

def call(fn, k, n_out):
    return [f"double work[32] = {{0}};", f"double out[{n_out}] = {{0}};",
            f"int32_t code = rm_activity_{fn}(&unifac, 330, x, 2, work, 32, out, {k}, NULL);" if n_out != 1 else
            f"int32_t code = rm_activity_{fn}(&unifac, 330, x, 2, work, 32, out, NULL);",
            "printf(\"%d\", (int)code);" , "for (int i = 0; i < " + str(n_out) + "; i++) printf(\" %.15g\", out[i]);", "printf(\"\\n\");"]

new = []
specs = [
 ("unifac_ln_gamma_dt", "original", "Gives the change of each activity logarithm with temperature, for the original UNIFAC model.", 2, "dt"),
 ("unifac_excess_enthalpy", "original", "Gives the excess enthalpy of the mixture, for the original UNIFAC model.", 1, "h"),
 ("unifac_ln_gamma_dn", "original", "Gives how each activity logarithm changes with the amounts, for the original UNIFAC model.", 4, "dn"),
 ("unifac_dortmund_ln_gamma_dt", "Dortmund", "Gives the change of each activity logarithm with temperature, for the Dortmund UNIFAC model.", 2, "dt"),
 ("unifac_dortmund_excess_enthalpy", "Dortmund", "Gives the excess enthalpy of the mixture, for the Dortmund UNIFAC model.", 1, "h"),
 ("unifac_dortmund_ln_gamma_dn", "Dortmund", "Gives how each activity logarithm changes with the amounts, for the Dortmund UNIFAC model.", 4, "dn"),
]
for name, kind, plain, nout, k in specs:
    if k == "h":
        outrows = ROWS + [("out", "double *", "J/mol", "Place for the excess enthalpy. The caller owns it.", "Not null. One entry.")]
        decl = f"int32_t rm_activity_{name}({HEAD1});"
        res = "`*out` receives the molar excess enthalpy in J/mol. The function returns an `int32_t` status code. 0 means success."
        meth = "Analytic temperature derivative of the excess Gibbs energy: H = G - T dG/dT."
    else:
        unit = "1/K" if k == "dt" else "none"
        outrows = ROWS + [("out", "double *", unit, "Place for the result. The caller owns it.", f"Not null. `out_len` entries."),
                          ("out_len", "size_t", "entries", "Number of entries in `out`.", "Equals `n`." if k == "dt" else "Equals `n * n`.")]
        decl = f"int32_t rm_activity_{name}({HEAD});"
        res = ("`out` receives `n` derivatives in 1/K, with the amounts held fixed." if k == "dt" else "`out` receives `n * n` numbers, row by row. No unit.") + " The function returns an `int32_t` status code. 0 means success."
        meth = "Analytic differentiation of the UNIFAC model."
    new += func(name, plain, decl, outrows, res, meth, call(name.replace("unifac_", "unifac_", 1), nout, nout))
for name, plain, gexpr, fn in [
 ("unifac_dt_work_len", "Gives the scratch length for the UNIFAC temperature derivative functions and the excess enthalpy.", "7 * g", "unifac_dt_work_len"),
 ("unifac_dn_work_len", "Gives the scratch length for the UNIFAC composition derivative functions.", "6 * g", "unifac_dn_work_len")]:
    rows = [("g", "size_t", "count", "Number of subgroups.", "1 or more."),
            ("out", "size_t *", "entries", "Place for the count. The caller owns it.", "Not null.")]
    new += func(name, plain, f"int32_t rm_activity_{fn}(size_t g, size_t *out, rm_activity_error_detail *detail);", rows,
                f"`*out` receives a `size_t`: `{gexpr}` doubles. The function returns an `int32_t` status code. 0 means success.",
                "It multiplies the number of subgroups by a fixed factor.",
                ["size_t len = 0;", f"int32_t code = rm_activity_{fn}(3, &len, NULL);", 'printf("%d %zu\\n", (int)code, len);'])

# fill example outputs by running them
d = tempfile.mkdtemp(prefix="c-api-fill-")
res = []
i = 0
while i < len(new):
    if new[i] == "```c" and "@@OUT@@" in new[i + 4 : i + 12][-8:] or False:
        pass
    i += 1
out_lines, i = [], 0
while i < len(new):
    out_lines.append(new[i])
    if new[i] == "**Example:**":
        j = new.index("```c", i); k = new.index("```", j + 1)
        code = new[j + 1:k]
        prog = shared + "\n\nint main(void)\n{\n" + "\n".join("    " + c for c in code) + "\n    return 0;\n}\n"
        open(os.path.join(d, "e.c"), "w").write(prog)
        subprocess.check_call(["cc", "-std=c99", "-I", "capi/include", os.path.join(d, "e.c"), "target/release/libricemath_activity_capi.a", "-ldl", "-lpthread", "-lm", "-o", os.path.join(d, "e")])
        r = subprocess.check_output([os.path.join(d, "e")], text=True).rstrip("\n")
        seg = new[i + 1:]
        seg[seg.index("@@OUT@@")] = r
        new = new[:i + 1] + seg
    i += 1
new = out_lines[:0] + new
rest = lines[:start] + lines[stop:]
tech = next(i for i, l in enumerate(rest) if l == "## Technical notes")
final = rest[:tech] + new + rest[tech:]
open(path, "w", encoding="utf8").write("\n".join(final))
