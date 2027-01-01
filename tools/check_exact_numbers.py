# Rule: in the Rust files of tools/exact_scope.txt an exact number is a fraction of two integers
# (`1.0 / 3.0`), never rounded decimal text (`0.3333333333333333`). A decimal literal passes when
# its value is an integer or has a power of two as denominator, or when it has a mark in a `//`
# comment that starts with the mark word:
#   `cited: <source>`       a measured, fitted or chosen number, as the source prints it
#                           (also `cited-begin: <source>` ... `cited-end` for a block of lines);
#   `exact-ok: <reason>`    a tolerance or a limit of an algorithm (also `exact-ok-begin: <reason>`
#                           ... `exact-ok-end` for a table of constants; the reason gives the
#                           formula or the generator).
# Only the code before a line `#[cfg(test)]` is read; not comments, strings or character literals.
# Run: python3 -I tools/check_exact_numbers.py [--self-test]  (paths: top folder)
"""Check that the numbers of the files in tools/exact_scope.txt are exact or marked."""

from __future__ import annotations

import re
import sys
from fractions import Fraction
from pathlib import Path

SCOPE = "tools/exact_scope.txt"
MARK = re.compile(r"^(cited|exact-ok)(-begin)?:(.*)$")
MARK_END = re.compile(r"^(cited|exact-ok)-end\b")
NUMBER_SUFFIX = re.compile(r"[A-Za-z][A-Za-z0-9_]*")
RADIX_PREFIXES = ("0x", "0o", "0b")
RAW_WORDS = ("r", "br", "cr")
PLAIN_WORDS = ("b", "c")


class Scanner:
    """Reads Rust code and collects decimal literals and line comments."""

    def __init__(self, text: str) -> None:
        """Start at the first character of the text."""
        self.src = text
        self.i = 0
        self.line = 1
        self.literals: list[tuple[int, str]] = []
        self.comments: list[tuple[int, str]] = []

    def peek(self, offset: int = 0) -> str:
        """Return the character at the offset, or an empty text at the end."""
        j = self.i + offset
        return self.src[j] if j < len(self.src) else ""

    def run(self) -> None:
        """Scan the whole text."""
        while self.i < len(self.src):
            self.step()

    def step(self) -> None:
        """Read one token or skip one character."""
        c = self.peek()
        if c == "\n":
            self.line += 1
            self.i += 1
        elif self.src.startswith("//", self.i):
            self.line_comment()
        elif self.src.startswith("/*", self.i):
            self.block_comment()
        elif c == '"':
            self.string()
        elif c == "'":
            self.quote()
        elif c.isalpha() or c == "_":
            self.ident()
        elif c.isdigit():
            self.number()
        else:
            self.i += 1

    def line_comment(self) -> None:
        """Record a line comment."""
        end = self.src.find("\n", self.i)
        end = len(self.src) if end < 0 else end
        self.comments.append((self.line, self.src[self.i + 2 : end]))
        self.i = end

    def block_comment(self) -> None:
        """Skip a block comment; block comments nest."""
        depth = 0
        while self.i < len(self.src):
            if self.src.startswith("/*", self.i):
                depth += 1
                self.i += 2
            elif self.src.startswith("*/", self.i):
                depth -= 1
                self.i += 2
                if depth == 0:
                    return
            else:
                self.line += self.peek() == "\n"
                self.i += 1

    def string(self) -> None:
        """Skip a string that starts at a double quote."""
        self.i += 1
        while self.i < len(self.src):
            c = self.peek()
            self.line += c == "\n"
            self.i += 1
            if c == "\\":
                self.line += self.peek() == "\n"
                self.i += 1
            elif c == '"':
                return

    def raw_string(self, start: int) -> bool:
        """Skip a raw string whose hashes start at the index; return False when there is none."""
        j = start
        while j < len(self.src) and self.src[j] == "#":
            j += 1
        if self.src[j : j + 1] != '"':
            return False
        closing = '"' + "#" * (j - start)
        end = self.src.find(closing, j + 1)
        end = len(self.src) if end < 0 else end + len(closing)
        self.line += self.src.count("\n", self.i, end)
        self.i = end
        return True

    def quote(self) -> None:
        """Skip a character literal; a lifetime is not one."""
        if self.peek(1) == "\\":
            end = self.src.find("'", self.i + 2)
            self.i = len(self.src) if end < 0 else end + 1
        elif self.peek(2) == "'":
            self.i += 3
        else:
            self.i += 1

    def ident(self) -> None:
        """Skip an identifier; a prefix of a string or character literal starts that literal."""
        j = self.i
        while j < len(self.src) and (self.src[j].isalnum() or self.src[j] == "_"):
            j += 1
        word = self.src[self.i : j]
        follow = self.src[j : j + 1]
        self.i = j
        if word in RAW_WORDS and follow in ('"', "#"):
            self.raw_string(j)
        elif word in PLAIN_WORDS and follow == '"':
            self.string()
        elif word == "b" and follow == "'":
            self.quote()

    def digits(self) -> str:
        """Read digits and underscores."""
        j = self.i
        while j < len(self.src) and (self.src[j].isdigit() or self.src[j] == "_"):
            j += 1
        text = self.src[self.i : j]
        self.i = j
        return text

    def exponent(self) -> str:
        """Read an exponent such as `e-7` if there is one."""
        sign = 1 if self.peek(1) in ("+", "-") else 0
        after = self.peek(1 + sign)
        if self.peek() not in ("e", "E") or not (after.isdigit() or (sign == 0 and after == "_")):
            return ""
        start = self.i
        self.i += 1 + sign
        self.digits()
        return self.src[start : self.i]

    def number(self) -> None:
        """Read a number token and record it when it is a decimal literal."""
        start = self.i
        if self.src[start - 1 : start] == "." and self.src[start - 2 : start - 1] != ".":
            self.digits()  # a tuple index
            return
        if self.src.startswith(RADIX_PREFIXES, start):
            self.i += 2
            while self.peek().isalnum() or self.peek() == "_":
                self.i += 1
            return
        self.digits()
        decimal = False
        nxt = self.peek(1)
        if self.peek() == "." and nxt != "." and not (nxt.isalpha() or nxt == "_"):
            self.i += 1
            self.digits()
            decimal = True
        decimal = bool(self.exponent()) or decimal
        suffix = NUMBER_SUFFIX.match(self.src, self.i)
        if suffix:
            self.i = suffix.end()
            decimal = decimal or suffix.group() in ("f32", "f64")
        if decimal:
            self.literals.append((self.line, self.src[start : self.i]))


def literal_value(literal: str) -> Fraction:
    """Return the exact decimal value of a decimal literal."""
    text = re.sub(r"(f32|f64)$", "", literal).replace("_", "").lower()
    mantissa, _, exp = text.partition("e")
    return Fraction(mantissa.rstrip(".") or "0") * Fraction(10) ** int(exp or "0")


def is_exact(literal: str) -> bool:
    """Tell whether the denominator of the literal is a power of two."""
    den = literal_value(literal).denominator
    return den & (den - 1) == 0


Comment = tuple[int, str]


def covered_lines(comments: list[Comment], last: int) -> tuple[set[int], list[Comment]]:
    """Return the lines that a mark covers and the list of faults of the marks."""
    lines: set[int] = set()
    faults: list[tuple[int, str]] = []
    begin: int | None = None
    for line, raw in comments:
        text = raw.lstrip("/!").strip()
        found = MARK.match(text)
        if MARK_END.match(text):
            if begin is not None:
                lines.update(range(begin, line + 1))
            begin = None
        elif found:
            if not found.group(3).strip():
                faults.append((line, f"mark {found.group(1)}{found.group(2) or ''}: has no text"))
            elif found.group(2):
                begin = line if begin is None else begin
            else:
                lines.add(line)
    if begin is not None:
        faults.append((begin, "mark begin has no end"))
        lines.update(range(begin, last + 1))
    return lines, faults


def code_part(text: str) -> str:
    """Return the text before the first line `#[cfg(test)]`."""
    lines = text.split("\n")
    for index, line in enumerate(lines):
        if line.strip() == "#[cfg(test)]":
            return "\n".join(lines[:index])
    return text


def check_text(name: str, text: str) -> list[str]:
    """Return the error messages for the text of one file."""
    code = code_part(text)
    scanner = Scanner(code)
    scanner.run()
    covered, faults = covered_lines(scanner.comments, scanner.line)
    errors = [f"{name}:{line}: {message}" for line, message in faults]
    for line, literal in scanner.literals:
        if line not in covered and not is_exact(literal):
            errors.append(f"{name}:{line}: literal {literal} is not exact; use a fraction or mark")
    return errors


def read_scope() -> list[str]:
    """Return the paths of the scope file; a path that is not a file stops the check."""
    paths = [p.strip() for p in Path(SCOPE).read_text(encoding="utf-8").splitlines() if p.strip()]
    missing = [p for p in paths if not Path(p).is_file()]
    if missing:
        print(f"check_exact_numbers: {SCOPE} names a path that is not a file: {missing[0]}")
        sys.exit(1)
    return paths


def check_scope() -> int:
    """Check each file of the scope and return the exit code."""
    errors: list[str] = []
    for path in read_scope():
        errors += check_text(path, Path(path).read_text(encoding="utf-8"))
    if errors:
        print("\n".join(errors))
        return 1
    print("check_exact_numbers: ok")
    return 0


PASS_CASES = [
    "let a = 1.0 / 3.0;",
    "let a = 0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1;",
    "let a = 0.1; // cited: Smith 1990",
    "// cited-begin: Smith 1990\nlet a = 0.1;\nlet b = 0.2;\n// cited-end",
    "let a = 1e-18; // exact-ok: stop limit",
    "// exact-ok-begin: formula 4/405\nlet a = 0.3;\n// exact-ok-end",
    "let a = 7 + 0xFF + 0b1 + 0o7 + 1_000;",
    "let a = pair.0 + pair.1.0 + (1..2).len() + 1.max(2) + 3u8;",
    'let a = "0.1"; // 0.1 in a comment\n/* 0.1 /* 0.2 */ 0.3 */\nlet b = r#"0.3"#;',
    "let a = 3f64 + 2_f32 + 1_000.5;",
    "fn f() {}\n#[cfg(test)]\nlet a = 0.3;",
    "fn f<'a>(x: &'a f64) {}",
    "let a = '0'; let b = '\\''; let c = 0.5;",
]
FAIL_CASES = [
    (
        "let a = 0.3333333333333333;",
        "t.rs:1: literal 0.3333333333333333 is not exact; use a fraction or mark",
    ),
    ("let a = 0.1_f64;", "literal 0.1_f64 is not exact"),
    ("let a = 0.1f32;", "literal 0.1f32 is not exact"),
    ("let a = 1e-7;", "literal 1e-7 is not exact"),
    ("let a = 2.5e-3;", "literal 2.5e-3 is not exact"),
    ("let a = 3.1_41;", "literal 3.1_41 is not exact"),
    ("let a = 1_000.1;", "literal 1_000.1 is not exact"),
    ("let a = 1.1e0;", "literal 1.1e0 is not exact"),
    ("let a = 0.1; // cited:", "has no text"),
    ("let a = 0.1; // exact-ok:", "has no text"),
    ("// cited-begin:\nlet a = 0.5;\n// cited-end", "t.rs:1: mark cited-begin: has no text"),
    ("// cited-end\nlet a = 0.1;", "t.rs:2: literal 0.1 is not exact"),
    ("let a = 0.1; // note: cited: x", "t.rs:1: literal 0.1 is not exact"),
    ("let a = 1.0;\nlet b = 0.7;", "t.rs:2: literal 0.7 is not exact"),
]


def self_test() -> int:
    """Run the cases in memory and return the exit code."""
    bad = []
    for case in PASS_CASES:
        got = check_text("t.rs", case)
        if got:
            bad.append(f"pass case fails: {case!r}: {got}")
    for text, expected in FAIL_CASES:
        got = "\n".join(check_text("t.rs", text))
        if expected not in got:
            bad.append(f"fail case does not fail as expected: {text!r}: {got!r}")
    if bad:
        print("\n".join(bad))
        return 1
    print("check_exact_numbers self-test: ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test or the check of the scope."""
    if argv == ["--self-test"]:
        return self_test()
    if argv:
        print("usage: check_exact_numbers.py [--self-test]")
        return 2
    return check_scope()


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
