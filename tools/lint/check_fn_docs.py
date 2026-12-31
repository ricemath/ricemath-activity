"""Require Usage, Examples, See also and Result Errors sections on public functions."""

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TOKEN = re.compile(
    r'//[^\n]*|/\*|r(?P<hashes>\#*)".*?"(?P=hashes)|"(?:\\.|[^"\\])*"'
    r"|'(?:\\.|[^'\\\n])'",
    re.DOTALL,
)
FUNCTION = re.compile(r"\bpub\s+(?:(?:const|async|unsafe|extern)\s+)*fn\s+(\w+)")
RESULT = re.compile(r"\s*->\s*(?:(?:core|std)\s*::\s*result\s*::\s*)?Result\s*<")
REQUIRED = ("# Usage", "# Examples", "# See also")


def blank(text: str) -> str:
    """Hide non-code text while preserving offsets and line numbers."""
    return re.sub(r"[^\n]", " ", text)


def code_only(source: str) -> str:
    """Mask comments, literals and attributes, retaining all other Rust text."""
    pieces = []
    position = 0
    while match := TOKEN.search(source, position):
        pieces.append(source[position : match.start()])
        end = match.end()
        if match.group() == "/*":
            depth = 1
            end = len(source)
            for delimiter in re.finditer(r"/\*|\*/", source[match.end() :]):
                depth += 1 if delimiter.group() == "/*" else -1
                if depth == 0:
                    end = match.end() + delimiter.end()
                    break
        pieces.append(blank(source[match.start() : end]))
        position = end
    pieces.append(source[position:])
    code = "".join(pieces)
    pieces = []
    position = 0
    while match := re.search(r"#!?\s*\[", code[position:]):
        start = position + match.start()
        end = position + match.end()
        depth = 1
        while end < len(code) and depth:
            depth += (code[end] == "[") - (code[end] == "]")
            end += 1
        pieces.extend((code[position:start], blank(code[start:end])))
        position = end
    pieces.append(code[position:])
    return "".join(pieces)


def sections(documentation: str) -> set[str]:
    """Read exact level-one headings outside fenced and indented code blocks."""
    found = set()
    fence = ""
    for line in documentation.splitlines():
        match = re.match(r"\s*///(?!/)(.*)$", line)
        if not match:
            continue
        content = match[1].removeprefix(" ")
        if content.startswith(("    ", "\t")):
            continue
        content = content.strip()
        marker = re.match(r"(`{3,}|~{3,})", content)
        if marker:
            if not fence:
                fence = marker[1]
            elif marker[1][0] == fence[0] and len(marker[1]) >= len(fence):
                fence = ""
        elif not fence:
            found.add(content)
    return found


def returns_result(signature: str) -> bool:
    """Locate the return type after the function's own parameter list."""
    angles = 0
    parens = 0
    for index, char in enumerate(signature):
        if char == "<":
            angles += 1
        elif char == ">" and signature[index - 1] != "-" and angles:
            angles -= 1
        elif char == "(" and (parens or not angles):
            parens += 1
        elif char == ")" and parens:
            parens -= 1
            if not parens:
                return RESULT.match(signature[index + 1 :]) is not None
    return False


def check_source(source: str, name: str) -> list[str]:
    """Return path:line diagnostics for public functions missing required sections."""
    code = code_only(source)
    faults = []
    generated = Path(name).parts[:2] == ("src", "generated")
    for match in FUNCTION.finditer(code):
        if generated and match[1].endswith(("_f32", "_ratio")):
            continue
        prefix = code[: match.start()].rstrip()
        documentation = source[len(prefix) : match.start()]
        headings = sections(documentation)
        required = (*REQUIRED, "# Errors") if returns_result(code[match.end() :]) else REQUIRED
        missing = [heading for heading in required if heading not in headings]
        if missing:
            line = source.count("\n", 0, match.start()) + 1
            faults.append(f"{name}:{line}: {match[1]}: missing {', '.join(missing)}")
    return faults


def check(root: Path) -> int:
    """Check every Rust source below the core crate's src directory."""
    faults = []
    for path in sorted((root / "src").rglob("*.rs")):
        name = path.relative_to(root).as_posix()
        faults.extend(check_source(path.read_text(encoding="utf-8"), name))
    for fault in faults:
        print(fault)
    if not faults:
        print("Public function rustdoc sections OK")
    return int(bool(faults))


if __name__ == "__main__":
    raise SystemExit(check(ROOT))
