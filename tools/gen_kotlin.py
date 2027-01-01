"""Generate the Kotlin wrapper files and the function table of the Kotlin page.

Standard library only. Run: python3 -I tools/gen_kotlin.py [--check]
The wrapper is a thin layer over the Java class `Activity`. It has no calculation.
"""

import re
import sys
from dataclasses import dataclass, field
from itertools import starmap
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAVA = "java/src/main/java/com/ricemath/activity/Activity.java"
OUT_DIR = "kotlin/src/main/kotlin/com/ricemath/activity/kotlin"
OUT_FILE = f"{OUT_DIR}/ActivityFunctions.kt"
PAGE = "kotlin/README.md"
FUNCTIONS = "docs/pages/functions.md"
HEADER = (
    "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.\n"
    "// Copyright (c) 2026 Kevin J. Rice\n"
)
RECORDS = (
    "Pressure", "PressureF32", "Interaction", "InteractionF32", "Nrtl", "NrtlF32",
    "Uniquac", "UniquacF32", "Regular", "RegularF32", "Groups", "GroupsF32",
    "Unifac", "UnifacF32", "ActivityCallback", "ActivityCallbackF32",
)
SIMPLE = {
    "double": "Double", "float": "Float", "long": "Long", "int": "Int", "String": "String",
    "double[]": "DoubleArray", "float[]": "FloatArray", "long[]": "LongArray",
    "double[][]": "Array<DoubleArray>", "Measured": "Measured",
    "MeasuredResult": "MeasuredResult", "MeasuredResult[]": "Array<MeasuredResult>",
    "ActivityException.ErrorKind": "ErrorKind",
}
UNITS = {
    "a12": "no unit", "a21": "no unit", "x1": "mole fraction, no unit", "t": "K",
    "x": "mol (amounts)", "y": "mol (amounts)", "lambda": "table, see below",
    "model": "model record", "psat": "one pressure unit, for example Pa",
    "lnGamma": "callback, no unit", "a": "(kg/mol)^1/2", "ba": "(kg/mol)^1/2",
    "zPlus": "no unit", "zMinus": "no unit", "ionicStrength": "mol/kg",
    "aPhi": "(kg/mol)^1/2", "alpha": "(kg/mol)^1/2", "beta0": "kg/mol",
    "beta1": "kg/mol", "cPhi": "(kg/mol)^2", "zM": "no unit", "zX": "no unit",
    "nuM": "no unit", "nuX": "no unit", "molality": "mol/kg", "n": "count",
    "g": "count", "alphaDt": "1/K", "value": "units of the plain inputs",
    "stdDev": "units of the plain inputs", "correlation": "no unit", "code": "no unit",
    "kind": "error kind",
}
SPLIT = re.compile(r",\s*")
METHOD = re.compile(
    r"/\*\*((?:(?!\*/).)*)\*/\s*public static ([\w.\[\]]+) (\w+)\(([^)]*)\)\s*\{",
    re.DOTALL,
)


@dataclass
class Method:
    """One public static method of the Java class."""

    name: str
    ret: str
    params: list[tuple[str, str]]
    summary: str
    docs: dict[str, str] = field(default_factory=dict)

    @property
    def uncertain(self) -> bool:
        """Return True for a call with measured inputs or a propagate call."""
        return any(t == "Measured" for _, t in self.params) or self.name.endswith("Propagate")

    @property
    def single(self) -> bool:
        """Return True for the float form."""
        return any(t == "float" or t.endswith("F32") or t == "float[]" for _, t in self.params)


def kotlin_type(java: str) -> str:
    """Return the Kotlin type of a Java type name."""
    if java in SIMPLE:
        return SIMPLE[java]
    if java in RECORDS:
        return java
    message = f"unknown Java type {java}"
    raise ValueError(message)


def parse_params(text: str) -> list[tuple[str, str]]:
    """Return the (name, Java type) pairs of a parameter list."""
    if not text.strip():
        return []
    pairs = []
    for item in SPLIT.split(text.strip()):
        java, _, name = item.rpartition(" ")
        pairs.append((name, java.strip()))
    return pairs


def parse_doc(doc: str) -> tuple[str, dict[str, str]]:
    """Return the summary and the tag texts of a Javadoc block."""
    lines = [re.sub(r"^\s*\*?\s?", "", line).rstrip() for line in doc.strip().split("\n")]
    summary: list[str] = []
    tags: dict[str, str] = {}
    for line in lines:
        found = re.match(r"@(param \w+|return|throws \w+)\s*(.*)", line)
        if found:
            tags[found.group(1)] = found.group(2)
        elif not tags and line:
            summary.append(line)
    return " ".join(summary), tags


def parse_java(text: str) -> list[Method]:
    """Return the public static methods of the Java source, in file order."""
    methods = []
    for found in METHOD.finditer(text):
        summary, tags = parse_doc(found.group(1))
        name = found.group(3)
        methods.append(Method(name, found.group(2), parse_params(found.group(4)), summary, tags))
    return methods


def signature(method: Method) -> str:
    """Return the Kotlin parameter list and result type of a method."""
    parts = []
    for name, java in method.params:
        suffix = " = null" if name == "correlation" else ""
        nullable = "?" if name == "correlation" else ""
        parts.append(f"{name}: {kotlin_type(java)}{nullable}{suffix}")
    return f"({', '.join(parts)}): {kotlin_type(method.ret)}"


def render_function(method: Method) -> str:
    """Return the KDoc and the Kotlin function of one method."""
    lines = ["/**", f" * {method.summary}"]
    for tag, text in method.docs.items():
        lines.append(f" * @{tag} {text}")
    lines.append(" */")
    call = ", ".join(name for name, _ in method.params)
    lines.extend((
        f"fun {method.name}{signature(method)} =",
        f"    Activity.{method.name}({call})",
    ))
    return "\n".join(lines)


def render_wrapper(methods: list[Method]) -> str:
    """Return the text of the generated Kotlin source file."""
    out = [HEADER, "package com.ricemath.activity.kotlin\n"]
    out.extend((
        "import com.ricemath.activity.Activity",
        "import com.ricemath.activity.Measured",
        "import com.ricemath.activity.MeasuredResult\n",
        "/** The error kinds of a rejected call. */",
        "typealias ErrorKind = com.ricemath.activity.ActivityException.ErrorKind\n",
    ))
    for record in RECORDS:
        out.extend((
            f"/** The Java type `Activity.{record}`. */",
            f"typealias {record} = Activity.{record}\n",
        ))
    out.extend((
        "/** The molar gas constant in J/(mol K). */",
        "const val GAS_CONSTANT: Double = Activity.GAS_CONSTANT\n",
    ))
    out.extend((
        "/**",
        " * Make a measured input: a value and its standard deviation.",
        " * @param value the nominal value",
        " * @param stdDev the standard deviation; 0 means an exact value",
        " */",
        "fun measured(value: Double, stdDev: Double = 0.0): Measured =",
        "    Measured(value, stdDev)\n",
    ))
    out.extend(render_function(m) + "\n" for m in methods)
    return "\n".join(out)


def groups(methods: list[Method]) -> dict[str, list[Method]]:
    """Group the methods by name, in file order."""
    result: dict[str, list[Method]] = {}
    for method in methods:
        result.setdefault(method.name, []).append(method)
    return result


def result_text(name: str, method: Method) -> str:
    """Return the result type and unit of a function for the table."""
    ret = kotlin_type(method.ret)
    unit = "no unit"
    if name.endswith("Dt"):
        unit = "1/K"
    elif name.endswith("ExcessEnthalpy"):
        unit = "J/mol"
    elif name.endswith("WorkLen"):
        unit = "count"
    elif name.endswith("Pressure"):
        unit = "input pressure unit, and fractions with no unit"
    elif method.ret in ("String", "ActivityException.ErrorKind"):
        unit = "text or kind"
    return f"`{ret}`, {unit}"


def table_row(name: str, items: list[Method]) -> str:
    """Return one table line for a function name."""
    plain = [m for m in items if not m.uncertain]
    base = plain[0] if plain else items[0]
    inputs = ", ".join(
        f"`{n}: {kotlin_type(t)}` ({UNITS.get(n, 'no unit')})" for n, t in base.params
    )
    forms = []
    if plain:
        forms.append("Double")
    if any(m.single for m in items):
        forms.append("Float")
    if any(m.uncertain for m in items):
        forms.append("Measured")
    return (
        f"| `{name}` | {inputs or 'none'} | {result_text(name, base)} | {', '.join(forms)} |"
    )


def render_table(methods: list[Method]) -> str:
    """Return the Markdown function table."""
    lines = [
        "| Function | Inputs, with units | Result, with unit | Forms |",
        "| --- | --- | --- | --- |",
    ]
    lines.extend(starmap(table_row, groups(methods).items()))
    return "\n".join(lines)


def camel(snake: str) -> str:
    """Return the lowerCamelCase form of a snake_case name."""
    first, *rest = snake.split("_")
    return first + "".join(word.capitalize() for word in rest)


def plain_words(text: str) -> dict[str, str]:
    """Return the In plain words paragraph of each function in functions.md, by Kotlin name."""
    result = {}
    flags = re.MULTILINE | re.DOTALL
    for found in re.finditer(r"^### ([a-z][a-z0-9_]*)\s*$(.*?)(?=^### |\Z)", text, flags):
        words = re.search(r"\*\*In plain words:\*\*(.*?)(\n\s*\n|$)", found.group(2), re.DOTALL)
        if words:
            result[camel(found.group(1))] = " ".join(words.group(1).split())
    return result


def render_sections(methods: list[Method], words: dict[str, str]) -> str:
    """Return one section for each function that functions.md describes."""
    out = []
    for name, items in groups(methods).items():
        if name not in words:
            continue
        out.append(f"### {name}\n\n`{name}`\n\n**In plain words:** {words[name]}\n")
        out.extend(f"`fun {name}{signature(m)}`\n" for m in items if not m.uncertain)
        out.extend(f"`fun {name}{signature(m)}`\n" for m in items if m.uncertain)
    return "\n".join(out)


def splice(text: str, tag: str, body: str) -> str:
    """Return the page text with the body between the two marker comments of the tag."""
    begin, end = f"<!-- {tag}:begin -->", f"<!-- {tag}:end -->"
    head, found, rest = text.partition(begin)
    if not found or end not in rest:
        message = f"the page has no marker pair {tag}"
        raise ValueError(message)
    tail = rest.partition(end)[2]
    return f"{head}{begin}\n{body}\n{end}{tail}"


def build() -> dict[str, str]:
    """Return the new text of each generated file, by path."""
    methods = parse_java((ROOT / JAVA).read_text(encoding="utf-8"))
    words = plain_words((ROOT / FUNCTIONS).read_text(encoding="utf-8"))
    page = (ROOT / PAGE).read_text(encoding="utf-8")
    page = splice(page, "kotlin-table", render_table(methods))
    page = splice(page, "kotlin-sections", render_sections(methods, words))
    exclusions = ["| C function | Reason |", "| --- | --- |"]
    for row in (ROOT / "kotlin/not-in-this-package.tsv").read_text(encoding="utf-8").splitlines():
        if row.strip():
            name, reason = row.split("\t", 1)
            exclusions.append(f"| `{name.removeprefix('rm_activity_')}` | {reason} |")
    page = splice(page, "kotlin-exclusions", "\n".join(exclusions))
    return {OUT_FILE: render_wrapper(methods), PAGE: page}


def main(argv: list[str]) -> int:
    """Write the generated files, or with --check report a difference."""
    status = 0
    for rel, text in build().items():
        path = ROOT / rel
        if "--check" in argv:
            if path.read_text(encoding="utf-8") != text:
                print(f"gen_kotlin: {rel} differs from the generator output")
                status = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
