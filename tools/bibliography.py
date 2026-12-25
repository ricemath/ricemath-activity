"""Source register of the public functions: check it, or write the files made from it.

python3 -I tools/bibliography.py --check   fail, with the name and what to write, when it is wrong
python3 -I tools/bibliography.py --write   write works.bib, the bibliography page, the rustdoc
                                           `# References` parts, the Sources lines of functions.md
                                           and the README line
Option --root DIR uses another tree (the tests use small samples).
Input files: docs/bibliography/works.toml, functions.toml, first-gaps.txt,
docs/missing-citations.txt,
docs/methods/<module>.md. Standard library only.
"""

from __future__ import annotations

import argparse
import pathlib
import re
import sys
import tomllib

KINDS = ("published", "textbook", "derived", "definition", "algorithm", "constants", "same-as")
READS = ("direct", "via", "none")
RANK = {"none": 0, "via": 1, "direct": 2}
ROLES = ("formula", "algorithm", "constants", "range", "see-also")
PART = [
    "batch",
    "binary",
    "derivatives_n",
    "derivatives_t",
    "electrolyte",
    "groups",
    "interaction",
    "nrtl",
    "regular",
    "uncertain",
    "unifac",
    "unifac_derivatives",
    "unifac_dortmund",
]
BASE = "https://github.com/ricemath/ricemath-activity/blob/main/"
WORDS = {
    "none": "no source text was read; the equations were written from memory",
    "via": "read through another work",
    "direct": "read directly",
}


def slug(heading: str) -> str:
    """Return the anchor of a heading: lower case, no punctuation but - and _, spaces to -."""
    return re.sub(r"[^\w\- ]", "", heading.strip().lower()).replace(" ", "-")


def discover(root: pathlib.Path) -> dict[str, list[tuple[str, int]]]:
    """Return each public function name with its places (file name, line index) in src/*.rs."""
    found: dict[str, list[tuple[str, int]]] = {}
    for path in sorted((root / "src").glob("*.rs")):
        cur = None
        for i, line in enumerate(path.read_text(encoding="utf-8").splitlines()):
            if line.startswith("#[cfg(test)]"):
                break
            if line.startswith("impl"):
                m = re.match(r"impl(?:<.*?>)?\s+([A-Za-z_]\w*)", line)
                cur = None if " for " in line or not m else m.group(1)
            elif line.startswith("}"):
                cur = None
            m = re.match(r"^(\s*)pub (?:const )?fn (\w+)", line)
            if not m:
                continue
            if not m.group(1):
                name = m.group(2)
            elif cur:
                name = f"{cur}::{m.group(2)}"
            else:
                continue
            found.setdefault(name, []).append((path.name, i))
    return found


class Register:
    """The register files of one tree."""

    def __init__(self, root: pathlib.Path) -> None:
        """Read the register files of the tree at root."""
        self.root = root
        bib = root / "docs" / "bibliography"
        self.works = tomllib.loads((bib / "works.toml").read_text(encoding="utf-8"))
        self.funcs = tomllib.loads((bib / "functions.toml").read_text(encoding="utf-8"))
        self.first = self.names(bib / "first-gaps.txt")
        self.gaps = self.names(root / "docs" / "missing-citations.txt")
        self.found = discover(root)
        self.errors: list[str] = []

    @staticmethod
    def names(path: pathlib.Path) -> dict[str, str]:
        """Do the step named names."""
        out: dict[str, str] = {}
        if path.exists():
            for line in path.read_text(encoding="utf-8").splitlines():
                if line.strip():
                    name, _, reason = line.partition("\t")
                    out[name] = reason
        return out

    def entry(self, name: str) -> dict | None:
        """Do the step named entry."""
        if name in self.funcs:
            return self.funcs[name]
        if "::" in name:
            return self.funcs.get(name.split("::", maxsplit=1)[0] + "::*")
        return None

    def headings(self, module: str) -> set[str]:
        """Do the step named headings."""
        path = self.root / "docs" / "methods" / f"{module}.md"
        if not path.exists():
            return set()
        text = path.read_text(encoding="utf-8")
        return {slug(m.group(1)) for m in re.finditer(r"^#+\s+(.*)$", text, re.MULTILINE)}

    def method_ok(self, entry: dict) -> bool:
        """Do the step named method ok."""
        m = re.fullmatch(r"docs/methods/(\w+)\.md#(\S+)", entry.get("method", ""))
        return bool(m) and m.group(2) in self.headings(m.group(1))

    def complete(self, name: str, depth: int = 0) -> bool:
        """Do the step named complete."""
        entry = self.entry(name)
        if entry is None or depth > 5:
            return False
        kind = entry.get("kind")
        if kind == "same-as":
            return self.complete(entry.get("of", ""), depth + 1)
        if kind in ("definition", "derived"):
            return self.method_ok(entry) and all(
                self.complete(s, depth + 1) for s in entry.get("starts", [])
            )
        return any(
            r.get("locator", "missing") not in ("", "missing")
            and r.get("read") in ("direct", "via")
            for r in entry.get("refs", [])
        )

    def work_read(self, key: str) -> str:
        """Do the step named work read."""
        best = "none"
        for entry in self.funcs.values():
            for r in entry.get("refs", []):
                if r.get("work") == key and RANK.get(r.get("read"), 0) > RANK[best]:
                    best = r["read"]
        return best

    def check(self) -> list[str]:
        """Return every fault of the register, with the name and what to write."""
        err = self.errors
        for name in sorted(self.found):
            err.extend(self.check_function(name))
        err.extend(self.check_gap_lists())
        for name, entry in sorted(self.funcs.items()):
            err.extend(self.check_entry(name, entry))
        for key, work in sorted(self.works.items()):
            missing = [f for f in ("kind", "authors", "title", "year", "checked") if f not in work]
            err.extend(f"work {key}: field {f} is missing" for f in missing)
        err.extend(self.check_specs())
        err.extend(self.check_files())
        return err

    def check_function(self, name: str) -> list[str]:
        """Return the faults of one public function against the register and the gap list."""
        entry = self.entry(name)
        done = self.complete(name)
        gap = name in self.gaps
        if entry is None and not gap:
            text = (
                f'{name}: no entry. Write ["{name}"] in docs/bibliography/functions.toml '
                "and a section in docs/methods/, or add it with a reason to "
                "docs/missing-citations.txt"
            )
            return [text]
        if entry is not None and not done and not gap:
            text = (
                f"{name}: not complete. Add a locator with read direct or via, a full "
                "derivation, or list it in docs/missing-citations.txt"
            )
            return [text]
        if done and gap:
            return [f"{name}: complete, so remove it from docs/missing-citations.txt"]
        return []

    def check_gap_lists(self) -> list[str]:
        """Return the faults of the gap list and of the first gap list."""
        err = []
        for name in self.gaps:
            if name not in self.first:
                err.append(
                    f"{name}: in docs/missing-citations.txt but not in first-gaps.txt "
                    "(the list only gets shorter)"
                )
            if name not in self.found:
                err.append(
                    f"{name}: in docs/missing-citations.txt but no such public function in src/"
                )
        err.extend(
            f"{name}: in first-gaps.txt but no such public function in src/"
            for name in self.first
            if name not in self.found
        )
        return err

    def check_entry(self, name: str, entry: dict) -> list[str]:
        """Return the faults of one entry of functions.toml."""
        err = []
        if name.endswith("::*"):
            if not any(n.startswith(name[:-1]) for n in self.found):
                err.append(f"{name}: no such type with public methods in src/")
        elif name not in self.found:
            err.append(f"{name}: no such public function in src/")
        kind = entry.get("kind")
        if kind not in KINDS:
            err.append(f"{name}: kind must be one of {', '.join(KINDS)}")
        if kind == "same-as":
            if entry.get("of") not in self.found:
                err.append(f"{name}: same-as needs of = a public function that exists")
            return err
        if "method" not in entry or not self.method_ok(entry):
            err.append(
                f"{name}: method heading is missing. Write the section in "
                'docs/methods/<module>.md and set method = "docs/methods/<module>.md#<heading>"'
            )
        err.extend(
            f"{name}: starts names {s}, which is not a public function in src/"
            for s in entry.get("starts", [])
            if s not in self.found
        )
        for ref in entry.get("refs", []):
            err.extend(self.check_ref(name, ref))
        return err

    def check_ref(self, name: str, ref: dict) -> list[str]:
        """Return the faults of one ref of an entry."""
        err = []
        work, read = ref.get("work"), ref.get("read")
        if work not in self.works:
            err.append(f"{name}: ref names work {work!r} that is not in works.toml")
        if read not in READS:
            err.append(f"{name}: ref read must be direct, via or none")
        if ref.get("role") not in ROLES:
            err.append(f"{name}: ref role must be one of {', '.join(ROLES)}")
        if read == "via" and ref.get("via") not in self.works:
            err.append(f"{name}: a via ref needs via = the key of the work that was read")
        if read in ("direct", "via") and ref.get("locator", "missing") in ("", "missing"):
            err.append(
                f"{name}: a {read} ref to {work} needs a locator "
                "(page, section or equation that was read)"
            )
        if read == "none" and ref.get("locator") != "missing":
            err.append(f'{name}: a ref with read none has locator "missing"')
        return err

    def check_specs(self) -> list[str]:
        """Do the step named check specs."""
        err = []
        for path in sorted((self.root / "spec").glob("*.yaml")):
            work, read = None, None
            lines = path.read_text(encoding="utf-8").splitlines()
            lines.append("  - source: end")
            for line in lines:
                m = re.match(r"\s+(?:- )?(work|read|source):\s*(.*)", line)
                if not m:
                    continue
                if m.group(1) == "source" and work:
                    for key in (k.strip() for k in work.split(",")):
                        if key not in self.works:
                            err.append(f"{path.name}: citation work {key!r} is not in works.toml")
                        elif RANK.get(read or "none", 0) > RANK[self.work_read(key)]:
                            err.append(
                                f"{path.name}: citation of {key} says read {read}, "
                                f"the register says {self.work_read(key)}"
                            )
                if m.group(1) == "source":
                    work, read = None, None
                elif m.group(1) == "work":
                    work = m.group(2).strip().strip('"')
                else:
                    read = m.group(2).strip()
        return err

    # ---- generated files

    def authors(self, work: dict) -> str:
        """Do the step named authors."""
        return "; ".join(work.get("authors", []))

    def cite(self, key: str, *, brief: bool = False) -> str:
        """Do the step named cite."""
        w = self.works.get(key)
        if w is None:
            return key
        first = w["authors"][0].split(",")[0] if w.get("authors") else key
        more = " and others" if len(w.get("authors", [])) > 2 else ""
        if len(w.get("authors", [])) == 2:
            more = " and " + w["authors"][1].split(",")[0]
        where = f", {w['container']}" if "container" in w and not brief else ""
        doi = f", DOI {w['doi']}" if "doi" in w else ""
        return f"{first}{more} ({w['year']}), {w['title']}{where}{doi}"

    def bib(self) -> str:
        """Do the step named bib."""
        out = ["% Made by tools/bibliography.py --write from docs/bibliography/works.toml.\n"]
        for key in sorted(self.works):
            w = self.works[key]
            typ = {"paper": "article", "book": "book"}.get(w["kind"], "misc")
            fields = [
                ("author", " and ".join(w.get("authors", []))),
                ("title", w["title"]),
                ("year", str(w["year"])),
            ]
            for src, dst in (
                ("container", "journal"),
                ("volume", "volume"),
                ("issue", "number"),
                ("pages", "pages"),
                ("publisher", "publisher"),
                ("edition", "edition"),
                ("doi", "doi"),
                ("url", "url"),
            ):
                if src in w:
                    fields.append((dst, str(w[src])))
            fields.append(("note", f"checked: {w['checked']}"))
            body = ",\n".join(f"  {k} = {{{v}}}" for k, v in fields)
            out.append(f"@{typ}{{{key},\n{body}\n}}\n")
        return "\n".join(out)

    def users(self, key: str) -> list[str]:
        """Do the step named users."""
        return sorted(
            n for n, e in self.funcs.items() if any(r.get("work") == key for r in e.get("refs", []))
        )

    def counts(self) -> tuple[int, int, int]:
        """Do the step named counts."""
        total = len(self.found)
        gaps = len([n for n in self.found if n in self.gaps])
        return total, total - gaps, gaps

    def page(self) -> str:
        """Do the step named page."""
        total, done, gaps = self.counts()
        out = [
            "# Sources of the public functions",
            "",
            "This page is made by `tools/bibliography.py --write`. Do not edit it by hand.",
            "",
            (
                f"The crate has {total} public functions. {done} are complete: each has a "
                "definition, a full derivation or a source that was read. "
                f"{gaps} are in the gap list `docs/missing-citations.txt`, "
                "each with its reason. A gap stays visible until it is closed."
            ),
            "",
            "A DOI here proves the publication data only, not that the work was read.",
            "",
        ]
        for key in sorted(self.works):
            w = self.works[key]
            out += [
                f"## {key}",
                "",
                f"- Authors: {self.authors(w)}",
                f"- Year: {w['year']}",
                f"- Title: {w['title']}",
            ]
            if "container" in w:
                bits = [w["container"]] + [
                    f"{n} {w[n]}" for n in ("volume", "issue", "pages") if n in w
                ]
                out.append(f"- Published in: {', '.join(bits)}")
            if "doi" in w:
                out.append(f"- DOI: {w['doi']}")
            out.extend(
                (
                    f"- Publication data checked: {w['checked']}",
                    f"- Read state: {WORDS[self.work_read(key)]}",
                )
            )
            users = self.users(key)
            out.extend(
                (
                    "- Functions that use it: "
                    + (", ".join(f"`{u}`" for u in users) if users else "none"),
                    "",
                )
            )
        return "\n".join(out)

    def sources_text(self, name: str, *, brief: bool = False) -> str:
        """Do the step named sources text."""
        entry = self.entry(name)
        if entry is None:
            return ""
        parts = []
        if entry.get("kind") == "same-as":
            parts.append(f"Same method as `{entry['of']}`.")
        else:
            m = entry.get("method", "")
            parts.append(f"Method: `{m}`.")
            parts.extend(
                f"{self.cite(r.get('work', '?'), brief=brief)}: {r.get('role')}, "
                f"read {r.get('read')}, "
                f"locator {r.get('locator', 'missing')}."
                for r in entry.get("refs", [])
            )
        if name in self.gaps:
            parts.append(f"Not complete: {self.gaps[name]}.")
        elif self.complete(name):
            parts.append("Complete.")
        return " ".join(parts)

    def rustdoc(self, name: str) -> list[str]:
        """Do the step named rustdoc."""
        text = self.sources_text(name, brief=True)
        words = re.sub(r"\[|\]", "", text)
        return ["# References", "", words]

    def generate(self) -> dict[str, str]:
        """Do the step named generate."""
        root = self.root
        out = {
            "docs/bibliography/works.bib": self.bib(),
            "docs/pages/bibliography.md": self.page(),
        }
        for path in sorted((root / "src").glob("*.rs")):
            if path.stem not in PART:
                continue
            lines = path.read_text(encoding="utf-8").splitlines()
            places = sorted(
                (
                    (i, n)
                    for n, ps in self.found.items()
                    for f, i in ps
                    if f == path.name and self.entry(n)
                ),
                reverse=True,
            )
            for i, name in places:
                lines = self.put_refs(lines, i, name)
            text = "\n".join(lines) + "\n"
            out[f"src/{path.name}"] = text
        fpath = root / "docs" / "pages" / "functions.md"
        if fpath.exists():
            out["docs/pages/functions.md"] = self.functions_page(fpath.read_text(encoding="utf-8"))
        readme = root / "README.md"
        if readme.exists():
            out["README.md"] = self.readme(readme.read_text(encoding="utf-8"))
        return out

    def put_refs(self, lines: list[str], i: int, name: str) -> list[str]:
        """Do the step named put refs."""
        j = i - 1
        while j >= 0 and lines[j].lstrip().startswith("#["):
            j -= 1
        k = j
        while k >= 0 and lines[k].lstrip().startswith("///"):
            k -= 1
        if k == j:
            return lines
        indent = lines[j][: len(lines[j]) - len(lines[j].lstrip())]
        block = lines[k + 1 : j + 1]
        marker = f"{indent}/// # References"
        if marker in block:
            cut = block.index(marker)
            while cut > 0 and block[cut - 1].strip() == "///":
                cut -= 1
            block = block[:cut]
        add = [f"{indent}///"] + [
            f"{indent}///" + (f" {t}" if t else "") for t in self.rustdoc(name)
        ]
        return lines[: k + 1] + block + add + lines[j + 1 :]

    def functions_page(self, text: str) -> str:
        """Do the step named functions page."""
        lines = text.split("\n")
        for name in sorted(self.found):
            if not self.entry(name):
                continue
            head = f"### {name}"
            if head not in lines:
                continue
            a = lines.index(head)
            b = next((n for n in range(a + 1, len(lines)) if lines[n].startswith("#")), len(lines))
            body = [ln for ln in lines[a:b] if not ln.startswith("**Sources:**")]
            while body and not body[-1].strip():
                body.pop()
            body += ["", f"**Sources:** {self.sources_text(name)}", ""]
            lines = lines[:a] + body + lines[b:]
        return "\n".join(lines)

    def readme(self, text: str) -> str:
        """Do the step named readme."""
        total, done, gaps = self.counts()
        line = (
            f"Source register: the crate has {total} public functions; "
            f"{done} are complete and {gaps} are in the gap list. "
            f"See [the source page]({BASE}docs/pages/bibliography.md)."
        )
        lines = text.split("\n")
        while any(ln.startswith("Source register:") for ln in lines):
            at = next(n for n, ln in enumerate(lines) if ln.startswith("Source register:"))
            del lines[at : at + 2]
        anchor = next(
            (
                n
                for n, ln in enumerate(lines)
                if ln.startswith("The crate has no table of published")
            ),
            None,
        )
        if anchor is None:
            return "\n".join(lines)
        lines[anchor:anchor] = [line, ""]
        return "\n".join(lines)

    def check_files(self) -> list[str]:
        """Do the step named check files."""
        err = []
        for rel, text in self.generate().items():
            path = self.root / rel
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                err.append(
                    f"{rel}: differs from what --write gives. "
                    "Run python3 -I tools/bibliography.py --write"
                )
        return err


def main() -> int:
    """Run the command line."""
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--root", default=str(pathlib.Path(__file__).resolve().parent.parent))
    args = ap.parse_args()
    reg = Register(pathlib.Path(args.root))
    if args.write:
        for rel, text in reg.generate().items():
            path = reg.root / rel
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        print("bibliography: written")
        return 0
    errors = reg.check()
    for e in errors:
        print(f"bibliography: {e}", file=sys.stderr)
    if errors:
        return 1
    total, done, gaps = reg.counts()
    print(f"bibliography: ok ({total} functions, {done} complete, {gaps} in the gap list)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
