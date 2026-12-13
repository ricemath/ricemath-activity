"""Check the user pages: docs/pages/functions.md and every page with the user-page line.

Standard library only. Run: python3 -I tools/check_pages.py [--self-test]
"""
import glob
import os
import re
import sys

B = "https://github.com/ricemath/ricemath-activity/blob/main/"
U = B + "docs/pages/under-construction.md#"
LANGUAGES = (
    "**Languages:** [Rust](" + B + "README.md) | [Go](" + B + "go/README.md) | [Python](" + B
    + "python/README.md) | [JavaScript and TypeScript](" + B + "wasm/js/README.md) | [C](" + B
    + "docs/c-api.md) | [R (under construction)](" + U + "r) | [Perl](" + B
    + "docs/perl.md) | [Java (under construction)](" + U + "java) | [Ada (under construction)]("
    + U + "ada) | [Kotlin (under construction)](" + U + "kotlin) | [Fortran (under construction)]("
    + U + "fortran) | [MATLAB and Octave](" + B + "docs/matlab.md) | [C# and .NET (under construction)]("
    + U + "csharp) | [Excel](" + B + "docs/excel.md) | [PHP (under construction)](" + U
    + "php) | [Swift (under construction)](" + U + "swift) | [Visual Basic (under construction)](" + U + "vb)"
)
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](" + B + "LICENSE-MIT) or the [Apache Licence 2.0]("
    + B + "LICENSE-APACHE), at your option.\n\n<!-- user-page -->"
)
MARK = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture", "route O",
          "route X", "not yet published", "names no overlap"]
PARTS = ["**In plain words:**", "**Inputs:**", "**Result:**", "**It fails when:**", "**Method:**"]
SKIP = ("functions.md", "under-construction.md")


def norm(name):
    return name.replace("_", "").replace("`", "").replace("()", "").strip().lower()


def root_functions(lib):
    """Lower-case names in the `pub use` lines of the crate root."""
    names = set()
    for block in re.findall(r"pub use [^;]*;", lib):
        for word in re.findall(r"[A-Za-z_][A-Za-z0-9_]*", block):
            if re.fullmatch(r"[a-z][a-z0-9]*(_[a-z0-9]+)+", word) and not word.startswith("pub"):
                names.add(word)
    return names - {"no_std"}


def sections(text):
    """Map the normalised header text of each header to its body."""
    out, head, body = {}, None, []
    for line in text.split("\n"):
        m = re.match(r"#{2,6} (.*)", line)
        if m:
            if head is not None:
                out[head] = "\n".join(body)
            head, body = norm(m.group(1)), []
        elif head is not None:
            body.append(line)
    if head is not None:
        out[head] = "\n".join(body)
    return out


def plain(body):
    m = re.search(r"\*\*In plain words:\*\*(.*?)(\n\s*\n|$)", body, re.S)
    return " ".join(m.group(1).split()) if m else None


def match(head, fset):
    if head in fset:
        return head
    if head.startswith("new") and head[3:] in fset:
        return head[3:]
    return None


def check_functions(text, names):
    faults, sec = [], sections(text)
    for n in sorted(names):
        body = sec.get(norm(n))
        if body is None:
            faults.append("no ### header for " + n)
            continue
        if not plain(body):
            faults.append("no In plain words paragraph for " + n)
        for part in PARTS:
            if part not in body:
                faults.append("missing " + part + " for " + n)
    return faults


def check_page(text, base, names, words):
    """Faults of one page that has the user-page line; words maps name to its plain paragraph."""
    faults = []
    if LANGUAGES not in text:
        faults.append("the Languages line is missing or changed")
    if FOOTER not in text:
        faults.append("the footer is missing or changed")
    if base not in SKIP and "## Release notes" not in text:
        faults.append("## Release notes is missing")
    head, sep, _ = text.partition("\n## Technical notes")
    for word in BANNED:
        if word in head:
            faults.append("banned text: " + word)
    if base in SKIP:
        return faults
    fset = {norm(n) for n in names}
    seen = set()
    for h, body in sections(head).items():
        f = match(h, fset)
        if f:
            seen.add(f)
            if plain(body) != words.get(f):
                faults.append("the In plain words paragraph of " + h + " differs from functions.md")
    skipped = set()
    for line in re.findall(r"^Not in this language: (.*)$", head, re.M):
        skipped |= {match(norm(w), fset) for w in line.split(",")}
    for f in sorted(fset - seen - skipped):
        faults.append("function " + f + " is neither documented nor in a Not in this language line")
    return faults


def run(root):
    names = root_functions(open(os.path.join(root, "src/lib.rs")).read())
    ftext = open(os.path.join(root, "docs/pages/functions.md")).read()
    faults = {"docs/pages/functions.md": check_functions(ftext, names)}
    sec = sections(ftext)
    words = {norm(n): plain(sec.get(norm(n), "")) for n in names}
    pages = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
    pages += sorted(glob.glob(os.path.join(root, "docs/*.md")) + glob.glob(os.path.join(root, "docs/pages/*.md")))
    for p in pages:
        path = p if os.path.isabs(p) else os.path.join(root, p)
        rel = os.path.relpath(path, root)
        if not os.path.exists(path):
            continue
        text = open(path).read()
        if MARK not in text:
            continue
        faults.setdefault(rel, []).extend(check_page(text, os.path.basename(rel), names, words))
    bad = [(p, f) for p, fs in faults.items() for f in fs]
    for p, f in bad:
        print("check_pages: " + p + ": " + f)
    return 1 if bad else 0


def self_test():
    names = {"rafter_length"}
    fn = "### rafter_length\n\n" + "\n\n".join(p + " x" for p in PARTS) + "\n\n"
    ok = "# T\n\n" + LANGUAGES + "\n\n" + fn + "## Release notes\n\nx\n\n" + FOOTER + "\n"
    words = {"rafterlength": plain(sections(fn)["rafterlength"])}
    assert check_functions(fn, names) == [], "good functions page"
    assert check_functions("# T\n", names), "missing section must fail"
    assert check_functions(fn.replace("**In plain words:** x", "**Inputs:**"), names), "no plain words"
    assert check_page(ok, "go.md", names, words) == [], "good page"
    go = ok.replace("### rafter_length", "### NewRafterLength")
    assert check_page(go, "go.md", names, words) == [], "New prefix"
    assert check_page(ok.replace("rafter_length", "RafterLength"), "x.md", names, words) == [], "case"
    assert check_page(ok.replace("### rafter_length\n", "### other\n"), "x.md", names, words), "missing function"
    excused = ok.replace("### rafter_length\n", "### other\n") + "\nNot in this language: rafterLength\n"
    assert check_page(excused, "x.md", names, words) == [], "excused function"
    assert check_page(ok.replace("In plain words:** x", "In plain words:** y"), "x.md", names, words), "changed words"
    assert check_page(ok.replace("---\n**[justanyone", "**[justanyone"), "x.md", names, words), "footer"
    assert check_page(ok.replace("**Languages:**", "Languages:"), "x.md", names, words), "languages"
    assert check_page(ok.replace("## Release notes", "## Other"), "x.md", names, words), "release notes"
    assert check_page(ok.replace("# T", "# T\n\nSee PLAN.md"), "x.md", names, words), "banned text"
    tech = ok.replace("## Release notes\n\nx\n\n" + FOOTER, "## Release notes\n\nx\n\n## Technical notes\n\nSee PLAN.md\n\n" + FOOTER)
    assert check_page(tech, "x.md", names, words) == [], "banned text is allowed in Technical notes"
    assert check_page(ok, "functions.md", set(), {}) == [], "functions.md needs no Release notes"
    lib = "pub use a::{NRTL_WORK, Foo, nrtl_ln_gamma, bubble_pressure};\npub use b::wilson_gibbs_excess;"
    assert root_functions(lib) == {"nrtl_ln_gamma", "wilson_gibbs_excess", "bubble_pressure"}
    print("check_pages self-test: ok")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        self_test()
        sys.exit(0)
    sys.exit(run(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")))
