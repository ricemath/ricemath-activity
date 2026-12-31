"""Check the user pages: docs/pages/functions.md and every page with the user-page line.

Standard library only. Run: python3 -I tools/check_pages.py [--self-test]
"""

import pathlib
import re
import sys

B = "https://github.com/ricemath/ricemath-activity/blob/main/"
LANGUAGES = (
    f"**Languages:** [Rust]({B}README.md) | [Go]({B}go/README.md) | [Python]({B}python/README.md)"
    f" | [JavaScript and TypeScript]({B}wasm/js/README.md) | [C]({B}docs/c-api.md)"
    f" | [R]({B}r/README.md) | [Perl]({B}docs/perl.md)"
    f" | [Java]({B}java/README.md) | [Ada]({B}docs/ada.md)"
    f" | [Kotlin]({B}kotlin/README.md)"
    f" | [Fortran]({B}fortran/README.md)"
    f" | [MATLAB and Octave]({B}docs/matlab.md) | [C# and .NET]({B}csharp/README.md)"
    f" | [Excel]({B}docs/excel.md) | [PHP]({B}php/README.md)"
    f" | [Swift]({B}swift/README.md) | [Visual Basic]({B}vb/README.md)"
    f" | [COBOL]({B}cobol/README.md)"
)
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice,"
    " who makes this library.\n\n"
    f"Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence]({B}LICENSE-MIT)"
    f" or the [Apache Licence 2.0]({B}LICENSE-APACHE), at your option.\n\n<!-- user-page -->"
)
MARK = "<!-- user-page -->"
BAD = "factory-progress|dev-0|PLAN.md|mutants|lint standard|fixture|route O|route X"
BAD += "|not yet published|names no overlap"
BANNED = BAD.split("|")
PARTS = ("**In plain words:**", "**Inputs:**", "**Result:**", "**It fails when:**", "**Method:**")
SKIP = ("functions.md", "under-construction.md", "numbers-with-an-uncertainty.md")
EXTRA_PAGES = ("README.md", "python/README.md", "wasm/js/README.md", "go/README.md")
EXTRA_PAGES += ("r/README.md", "fortran/README.md", "java/README.md", "csharp/README.md")
EXTRA_PAGES += ("cobol/README.md",)
EXTRA_PAGES += ("kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md")
PREP = "<!-- package: in preparation -->"
EXTRA_PAGES += ("docs/guide/numbers-with-an-uncertainty.md",)
# These pages must also name each function that functions.md has in a module, for example
# the temperature functions: a section, or the line "Not in this language".
STRICT_PAGES = ("fortran/README.md", "cobol/README.md", "docs/ada.md")


def norm(name: str) -> str:
    """Compare names without case, `_`, backticks and brackets."""
    return name.replace("_", "").replace("`", "").replace("()", "").strip().lower()


def root_functions(lib: str, generated: set[str] | None = None) -> set[str]:
    """Return root exports, omitting only number wrappers found in generated sources."""
    names = set()
    for block in re.findall(r"pub use [^;]*;", lib):
        for word in re.findall(r"[A-Za-z_]\w*", re.sub(r"\w+::", "", block)):
            if re.fullmatch(r"[a-z][a-z0-9]*(_[a-z0-9]+)+", word):
                names.add(word)
    wrappers = {name for name in generated or () if name.endswith(("_f32", "_ratio"))}
    return names - {"no_std"} - wrappers


def doc_functions(text: str) -> set[str]:
    """Return the snake_case function names that have a ### header in functions.md."""
    return set(re.findall(r"^### ([a-z][a-z0-9]*(?:_[a-z0-9]+)+)\s*$", text, re.MULTILINE))


def sections(text: str) -> dict[str, str]:
    """Map the normalised text of each header to its body."""
    out: dict[str, str] = {}
    head: str | None = None
    body: list[str] = []
    for line in text.split("\n"):
        found = re.match(r"#{2,6} (.*)", line)
        if found:
            if head is not None:
                out[head] = "\n".join(body)
            head, body = norm(found.group(1)), []
        elif head is not None:
            body.append(line)
    if head is not None:
        out[head] = "\n".join(body)
    return out


def plain(body: str) -> str | None:
    """Return the In plain words paragraph of a section body, or None."""
    found = re.search(r"\*\*In plain words:\*\*(.*?)(\n\s*\n|$)", body, re.DOTALL)
    return " ".join(found.group(1).split()) if found else None


def match(head: str, fset: set[str]) -> str | None:
    """Return the function that a header names, allowing a `New` prefix."""
    if head in fset:
        return head
    if head.startswith("new") and head[3:] in fset:
        return head[3:]
    return None


def check_functions(text: str, names: set[str]) -> list[str]:
    """Return the faults of functions.md."""
    faults = []
    sec = sections(text)
    for name in sorted(names):
        body = sec.get(norm(name))
        if body is None:
            faults.append(f"no ### header for {name}")
            continue
        if not plain(body):
            faults.append(f"no In plain words paragraph for {name}")
        faults.extend(f"missing {part} for {name}" for part in PARTS if part not in body)
    return faults


def check_page(text: str, base: str, names: set[str], words: dict[str, str | None]) -> list[str]:
    """Return the faults of one page that has the user-page line."""
    faults = []
    if LANGUAGES not in text:
        faults.append("the Languages line is missing or changed")
    if FOOTER not in text:
        faults.append("the footer is missing or changed")
    if base not in SKIP and "## Release notes" not in text:
        faults.append("## Release notes is missing")
    head = text.partition("\n## Technical notes")[0]
    faults.extend(f"banned text: {word}" for word in BANNED if word in head)
    if base in SKIP or PREP in text:
        return faults
    fset = {norm(n) for n in names}
    seen = set()
    for header, body in sections(head).items():
        found = match(header, fset)
        if found:
            seen.add(found)
            if plain(body) != words.get(found):
                faults.append(f"the In plain words paragraph of {header} differs from functions.md")
    skipped = set()
    for line in re.findall(r"^Not in this language: (.*)$", head, re.MULTILINE):
        skipped |= {match(norm(w), fset) for w in line.split(",")}
    faults.extend(
        f"function {f} is neither documented nor in a Not in this language line"
        for f in sorted(fset - seen - skipped)
    )
    return faults


def run(root: pathlib.Path) -> int:
    """Check all pages under root and print each fault."""
    generated = set()
    for path in (root / "src/generated").glob("*.rs"):
        generated.update(re.findall(r"\bpub fn (\w+)\b", path.read_text(encoding="utf-8")))
    names = root_functions((root / "src/lib.rs").read_text(encoding="utf-8"), generated)
    ftext = (root / "docs/pages/functions.md").read_text(encoding="utf-8")
    faults = {"docs/pages/functions.md": check_functions(ftext, names)}
    sec = sections(ftext)
    doc_names = doc_functions(ftext)
    words = {norm(n): plain(sec.get(norm(n), "")) for n in names | doc_names}
    pages = [root / p for p in EXTRA_PAGES]
    pages += sorted((root / "docs").glob("*.md")) + sorted((root / "docs/pages").glob("*.md"))
    for path in pages:
        if not path.exists():
            continue
        text = path.read_text(encoding="utf-8")
        if MARK in text:
            rel = path.relative_to(root).as_posix()
            page_names = names | doc_names if rel in STRICT_PAGES else names
            faults.setdefault(rel, []).extend(check_page(text, path.name, page_names, words))
    bad = [(p, f) for p, fs in faults.items() for f in fs]
    for page, fault in bad:
        print(f"check_pages: {page}: {fault}")
    return 1 if bad else 0


def self_test() -> list[str]:
    """Return the failed expectations of the self-test; an empty list means success."""
    names = {"rafter_length"}
    fn = "### rafter_length\n\n" + "\n\n".join(p + " x" for p in PARTS) + "\n\n"
    ok = f"# T\n\n{LANGUAGES}\n\n{fn}## Release notes\n\nx\n\n{FOOTER}\n"
    words = {"rafterlength": plain(sections(fn)["rafterlength"])}
    tech = ok.replace(f"x\n\n{FOOTER}", f"x\n\n## Technical notes\n\nSee PLAN.md\n\n{FOOTER}")
    lib = "pub use a::{NRTL_WORK, Foo, nrtl_ln_gamma, bubble_pressure};\npub use b::wilson_gibbs;"
    missing = ok.replace("### rafter_length\n", "### other\n")
    strict = names | {"foo_bar"}

    def faults(text: str, base: str = "x.md") -> bool:
        return bool(check_page(text, base, names, words))

    cases = [
        ("good functions page", not check_functions(fn, names)),
        ("missing section fails", bool(check_functions("# T\n", names))),
        (
            "no plain words fails",
            bool(check_functions(fn.replace("**In plain words:** x", ""), names)),
        ),
        ("good page", not faults(ok)),
        ("New prefix", not faults(ok.replace("rafter_length", "NewRafterLength"))),
        ("case", not faults(ok.replace("rafter_length", "RafterLength"))),
        ("missing function", faults(missing)),
        ("excused", not faults(missing + "\nNot in this language: rafterLength\n")),
        ("changed words", faults(ok.replace("words:** x", "words:** y"))),
        ("footer", faults(ok.replace("---\n**[just", "**[just"))),
        ("languages", faults(ok.replace("**Languages:**", "Languages:"))),
        ("release notes", faults(ok.replace("## Release notes", "## Other"))),
        ("banned text", faults(ok.replace("# T", "# T\n\nSee PLAN.md"))),
        (
            "in preparation page needs no functions",
            not faults(missing.replace("# T\n", f"# T\n\n{PREP}\n", 1)),
        ),
        ("no preparation line and no functions fails", faults(missing)),
        ("preparation page keeps banned words", faults(f"{ok}\n{PREP}\nSee PLAN.md")),
        ("banned in technical notes", not faults(tech)),
        ("functions.md needs no notes", not faults(ok, "functions.md")),
        ("doc functions", doc_functions("### a_b\n\n### New\n### c_d_e \n") == {"a_b", "c_d_e"}),
        (
            "strict page needs a doc function",
            bool(check_page(ok, "x.md", strict, words)),
        ),
        (
            "strict page accepts the Not in this language line",
            not check_page(ok + "\nNot in this language: foo_bar\n", "x.md", strict, words),
        ),
        (
            "root functions",
            root_functions(lib) == {"nrtl_ln_gamma", "wilson_gibbs", "bubble_pressure"},
        ),
    ]
    return [name for name, passed in cases if not passed]


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        failed = self_test()
        print(f"check_pages self-test failed: {failed}" if failed else "check_pages self-test: ok")
        sys.exit(1 if failed else 0)
    sys.exit(run(pathlib.Path(__file__).resolve().parent.parent))
