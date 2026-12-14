"""Check the user pages: docs/pages/functions.md and every page with the user-page line.

Standard library only. Run: python3 -I tools/check_pages.py [--self-test]
"""

import pathlib
import re
import sys

B = "https://github.com/ricemath/ricemath-activity/blob/main/"
U = B + "docs/pages/under-construction.md#"
LANGUAGES = (
    f"**Languages:** [Rust]({B}README.md) | [Go]({B}go/README.md) | [Python]({B}python/README.md)"
    f" | [JavaScript and TypeScript]({B}wasm/js/README.md) | [C]({B}docs/c-api.md)"
    f" | [R (under construction)]({U}r) | [Perl]({B}docs/perl.md)"
    f" | [Java (under construction)]({U}java) | [Ada (under construction)]({U}ada)"
    f" | [Kotlin (under construction)]({U}kotlin) | [Fortran (under construction)]({U}fortran)"
    f" | [MATLAB and Octave]({B}docs/matlab.md) | [C# and .NET (under construction)]({U}csharp)"
    f" | [Excel]({B}docs/excel.md) | [PHP (under construction)]({U}php)"
    f" | [Swift (under construction)]({U}swift) | [Visual Basic (under construction)]({U}vb)"
)
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice,"
    " who makes this library.\n\n"
    f"Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence]({B}LICENSE-MIT)"
    f" or the [Apache Licence 2.0]({B}LICENSE-APACHE), at your option.\n\n<!-- user-page -->"
)
MARK = "<!-- user-page -->"
BANNED = (
    "factory-progress",
    "dev-0",
    "PLAN.md",
    "mutants",
    "lint standard",
    "fixture",
    "route O",
    "route X",
    "not yet published",
    "names no overlap",
)
PARTS = ("**In plain words:**", "**Inputs:**", "**Result:**", "**It fails when:**", "**Method:**")
SKIP = ("functions.md", "under-construction.md")
EXTRA_PAGES = ("README.md", "python/README.md", "wasm/js/README.md", "go/README.md")


def norm(name: str) -> str:
    """Compare names without case, `_`, backticks and brackets."""
    return name.replace("_", "").replace("`", "").replace("()", "").strip().lower()


def root_functions(lib: str) -> set[str]:
    """Return the snake_case names in the `pub use` lines of the crate root."""
    names = set()
    for block in re.findall(r"pub use [^;]*;", lib):
        for word in re.findall(r"[A-Za-z_]\w*", block):
            if re.fullmatch(r"[a-z][a-z0-9]*(_[a-z0-9]+)+", word):
                names.add(word)
    return names - {"no_std"}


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
    if base in SKIP:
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
    names = root_functions((root / "src/lib.rs").read_text(encoding="utf-8"))
    ftext = (root / "docs/pages/functions.md").read_text(encoding="utf-8")
    faults = {"docs/pages/functions.md": check_functions(ftext, names)}
    sec = sections(ftext)
    words = {norm(n): plain(sec.get(norm(n), "")) for n in names}
    pages = [root / p for p in EXTRA_PAGES]
    pages += sorted((root / "docs").glob("*.md")) + sorted((root / "docs/pages").glob("*.md"))
    for path in pages:
        if not path.exists():
            continue
        text = path.read_text(encoding="utf-8")
        if MARK in text:
            rel = path.relative_to(root).as_posix()
            faults.setdefault(rel, []).extend(check_page(text, path.name, names, words))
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
    cases = [
        ("good functions page", check_functions(fn, names) == []),
        ("missing section fails", bool(check_functions("# T\n", names))),
        (
            "no plain words fails",
            bool(check_functions(fn.replace("**In plain words:** x", ""), names)),
        ),
        ("good page", check_page(ok, "go.md", names, words) == []),
        (
            "New prefix",
            check_page(ok.replace("rafter_length", "NewRafterLength"), "go.md", names, words) == [],
        ),
        (
            "case",
            check_page(ok.replace("rafter_length", "RafterLength"), "x.md", names, words) == [],
        ),
        ("missing function", bool(check_page(missing, "x.md", names, words))),
        (
            "excused",
            check_page(missing + "\nNot in this language: rafterLength\n", "x.md", names, words)
            == [],
        ),
        (
            "changed words",
            bool(check_page(ok.replace("words:** x", "words:** y"), "x.md", names, words)),
        ),
        ("footer", bool(check_page(ok.replace("---\n**[just", "**[just"), "x.md", names, words))),
        (
            "languages",
            bool(check_page(ok.replace("**Languages:**", "Languages:"), "x.md", names, words)),
        ),
        (
            "release notes",
            bool(check_page(ok.replace("## Release notes", "## Other"), "x.md", names, words)),
        ),
        (
            "banned text",
            bool(check_page(ok.replace("# T", "# T\n\nSee PLAN.md"), "x.md", names, words)),
        ),
        ("banned in technical notes", check_page(tech, "x.md", names, words) == []),
        ("functions.md needs no notes", check_page(ok, "functions.md", set(), {}) == []),
        (
            "root functions",
            root_functions(lib) == {"nrtl_ln_gamma", "wilson_gibbs", "bubble_pressure"},
        ),
    ]
    return [name for name, passed in cases if not passed]


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        failed = self_test()
        for case in failed:
            print(f"check_pages self-test failed: {case}")
        if not failed:
            print("check_pages self-test: ok")
        sys.exit(1 if failed else 0)
    sys.exit(run(pathlib.Path(__file__).resolve().parent.parent))
