"""Generate the Swift wrapper files and the function table of the Swift page.

Standard library only. Run: python3 -I tools/gen_swift.py [--check]
The wrapper calls the C library through the headers in capi/include. It has no calculation.
"""

import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADERS = ("capi/include/ricemath_activity.h", "capi/include/ricemath_activity_uncertain.h")
OUT_DIR = "swift/Sources/RiceMathActivity"
PLAIN_FILE = f"{OUT_DIR}/GeneratedPlain.swift"
UNCERTAIN_FILE = f"{OUT_DIR}/GeneratedUncertain.swift"
PAGE = "swift/README.md"
FUNCTIONS = "docs/pages/functions.md"
HAND_WRITTEN = {"error_kind"}
HEADER = (
    "// DO NOT EDIT: written by tools/gen_swift.py from the C headers.\n"
    "// Copyright (c) 2026 Kevin J. Rice\n"
    "import CRiceMathActivity\n"
)
MODELS = {
    "interaction": "Interaction", "nrtl": "Nrtl", "uniquac": "Uniquac",
    "regular": "Regular", "unifac": "Unifac",
}
UNITS = {
    "a12": "no unit", "a21": "no unit", "x1": "mole fraction, no unit", "t": "K",
    "x": "mol (amounts)", "y": "mol (amounts)", "lambda": "table, see below",
    "model": "model value", "psat": "one pressure unit, for example Pa",
    "lnGamma": "closure, no unit", "a": "(kg/mol)^1/2", "ba": "(kg/mol)^1/2",
    "zPlus": "no unit", "zMinus": "no unit", "ionicStrength": "mol/kg",
    "aPhi": "(kg/mol)^1/2", "alpha": "(kg/mol)^1/2", "beta0": "kg/mol",
    "beta1": "kg/mol", "cPhi": "(kg/mol)^2", "zM": "no unit", "zX": "no unit",
    "nuM": "no unit", "nuX": "no unit", "molality": "mol/kg", "n": "count",
    "g": "count", "alphaDt": "1/K", "value": "units of the plain inputs",
    "stdDev": "units of the plain inputs", "correlation": "no unit, optional",
}
BINARY = ("margules", "van_laar")
PARAM = re.compile(r"^(.*?)(\w+)$")
PROTOTYPE = re.compile(r"^int32_t rm_activity_(\w+)\((.*)\);$")


@dataclass
class Param:
    """One C parameter."""

    ctype: str
    name: str


@dataclass
class Function:
    """One C function with its comment."""

    name: str
    comment: str
    params: list[Param]

    @property
    def single(self) -> bool:
        """Return True for the float form."""
        return "_f32" in self.name

    @property
    def suffix(self) -> str:
        """Return the form of the call: plain, u or propagate."""
        for tail in ("_u", "_propagate"):
            if self.name.endswith(tail):
                return tail[1:]
        return "plain"

    @property
    def base(self) -> str:
        """Return the name without the width and form endings."""
        text = self.name.removesuffix("_u").removesuffix("_propagate")
        return text.removesuffix("_f32")

    @property
    def swift_name(self) -> str:
        """Return the Swift name of the function."""
        first, *rest = self.base.split("_")
        name = first + "".join(word.capitalize() for word in rest)
        return name + ("Propagate" if self.suffix == "propagate" else "")


def camel(snake: str) -> str:
    """Return the lowerCamelCase form of a snake_case name."""
    first, *rest = snake.split("_")
    return first + "".join(word.capitalize() for word in rest)


def parse_header(text: str) -> list[Function]:
    """Return the functions with a status result, in file order."""
    functions: list[Function] = []
    comment = ""
    pending = False
    for line in text.split("\n"):
        note = re.match(r"^/\* (.*) \*/$", line)
        if note:
            comment = note.group(1)
            pending = True
            continue
        found = PROTOTYPE.match(line)
        if not found or found.group(1) in HAND_WRITTEN:
            continue
        params = []
        for item in re.split(r",\s*", found.group(2)):
            parts = PARAM.match(item.strip())
            if parts:
                params.append(Param(parts.group(1).strip(), parts.group(2)))
        func = Function(found.group(1), comment, params)
        if functions and functions[-1].base != func.base and not pending:
            func.comment = ""
        functions.append(func)
        pending = False
    return functions


def element(ctype: str) -> str:
    """Return the Swift scalar type named in a C type."""
    if "float" in ctype:
        return "Float"
    if "size_t" in ctype:
        return "Int"
    if "int32_t" in ctype:
        return "Int32"
    return "Double"


def model_type(ctype: str, scalar: str) -> str:
    """Return the Swift model type of a C struct pointer type."""
    match = re.search(r"rm_activity_(\w+?)(?:_f32)? \*", ctype)
    return f"{MODELS[match.group(1)]}<{scalar}>" if match else ""


@dataclass
class Plan:
    """The pieces of one Swift function."""

    params: list[str]
    pre: list[str]
    args: list[str]
    result_type: str = "Void"
    result: str = ""
    callback: str = ""


def length_name(func: Function) -> str:
    """Return the Swift text for the number of components."""
    names = {p.name for p in func.params}
    return "psat.count" if "psat" in names else "x.count"


def work_length(func: Function) -> str:
    """Return the Swift text of a work length, large enough for the C function."""
    count = length_name(func)
    if func.base.startswith("unifac"):
        return f"{count} + 8 * model.groups.r.count + 8"
    return f"4 * {count} + 4"


def out_length(func: Function) -> str:
    """Return the Swift text of the length of an output array."""
    count = length_name(func)
    if func.base.endswith("ln_gamma_dn"):
        return f"{count} * {count}"
    return count


def is_binary_array(func: Function) -> bool:
    """Return True for the binary calls that write two logarithms."""
    return func.base.startswith(BINARY) and func.base.endswith(("ln_gamma", "ln_gamma_dx"))


def plain_plan(func: Function) -> Plan:
    """Return the plan of a plain call."""
    scalar = "Float" if func.single else "Double"
    plan = Plan([], [], [])
    params = func.params
    index = 0
    outputs: list[str] = []
    while index < len(params):
        p = params[index]
        name = camel(p.name)
        nxt = params[index + 1] if index + 1 < len(params) else None
        has_len = nxt is not None and nxt.name == f"{p.name}_len"
        if p.ctype.startswith("rm_activity_error_detail"):
            plan.args.append("&detail")
        elif "rm_activity_callback" in p.ctype:
            plan.params.append(f"_ {name}: @escaping ([{scalar}]) -> [{scalar}]")
            plan.callback = name
            plan.args.append("callback")
        elif p.ctype.startswith("const rm_activity_"):
            plan.params.append(f"_ {name}: {model_type(p.ctype, scalar)}")
            plan.args.append(f"arena.model({name})")
        elif p.name == "work" and has_len:
            plan.pre.append(f"let workLength = {work_length(func)}")
            plan.pre.append(f"let work = arena.output(workLength, 0 as {element(p.ctype)})")
            plan.args.extend(["work", "workLength"])
            index += 1
        elif p.ctype.startswith("const") and has_len:
            plan.params.append(f"_ {name}: [{element(p.ctype)}]")
            plan.args.extend([f"arena.input({name})", f"{name}.count"])
            index += 1
        elif p.ctype.endswith("*") and has_len:
            zero = f"0 as {element(p.ctype)}"
            length = out_length(func) if p.name == "out" else "psat.count"
            plan.pre.append(f"let {name}Length = {length}")
            plan.pre.append(f"let {name} = arena.output({name}Length, {zero})")
            plan.args.extend([name, f"{name}Length"])
            if p.name != "out":
                outputs.append(name)
            index += 1
        elif p.name == "out":
            count = 2 if is_binary_array(func) else 1
            plan.pre.append(f"let out = arena.output({count}, 0 as {element(p.ctype)})")
            plan.args.append("out")
        else:
            plan.params.append(f"_ {name}: {element(p.ctype)}")
            plan.args.append(name)
        index += 1
    finish_plain(func, plan, scalar, outputs)
    return plan


def finish_plain(func: Function, plan: Plan, scalar: str, outputs: list[str]) -> None:
    """Set the result type and the result text of a plain plan."""
    names = {p.name for p in func.params}
    if func.base.endswith("work_len"):
        plan.result_type, plan.result = "Int", "out[0]"
    elif func.base in ("bubble_pressure", "dew_pressure"):
        other = outputs[0]
        plan.result_type = f"Pressure<{scalar}>"
        plan.result = f"Pressure(pressure: out[0], fractions: array({other}, {other}Length))"
    elif "out_len" in names:
        plan.result_type, plan.result = f"[{scalar}]", "array(out, outLength)"
    elif is_binary_array(func):
        plan.result_type, plan.result = f"[{scalar}]", "array(out, 2)"
    else:
        plan.result_type, plan.result = scalar, "out[0]"


def measured_plan(func: Function) -> Plan:
    """Return the plan of a call with measured inputs."""
    scalar = "Float" if func.single else "Double"
    suffix = "_f32" if func.single else ""
    plan = Plan([], [], [])
    outs = 2 if is_binary_array(func) else 1
    for p in func.params:
        name = camel(p.name)
        if p.ctype.startswith("rm_activity_error_detail"):
            plan.args.append("&detail")
        elif p.ctype.startswith("rm_measured_out"):
            plan.pre.append(f"let out = arena.output({outs}, rm_measured_out{suffix}())")
            plan.args.append("out")
        elif p.ctype.startswith("rm_measured"):
            plan.params.append(f"_ {name}: Measured<{scalar}>")
            plan.args.append(f"rm_measured{suffix}(value: {name}.value, std_dev: {name}.stdDev)")
        else:
            plan.params.append(f"_ {name}: {scalar}")
            plan.args.append(name)
    build = f"MeasuredResult<{scalar}>(value: out[i].value, stdDev: out[i].std_dev, note: out[i].note, gradient: [])"
    if outs == 1:
        plan.result_type, plan.result = f"MeasuredResult<{scalar}>", build.replace("[i]", "[0]")
    else:
        plan.result_type = f"[MeasuredResult<{scalar}>]"
        plan.result = f"(0..<{outs}).map {{ i in {build} }}"
    return plan


def propagate_plan(func: Function) -> Plan:
    """Return the plan of a propagate call."""
    scalar = "Float" if func.single else "Double"
    outs = 2 if is_binary_array(func) else 1
    plan = Plan([], [], [])
    plan.pre.extend([
        "let n = value.count",
        "guard stdDev.count == n else {",
        '    throw ActivityError(kind: .invalidInput, field: "std_dev",',
        '                        reason: "std_dev needs one entry for each real input")',
        "}",
        "let flat = try flatten(correlation, n)",
        f"let outValue = arena.output({outs}, 0 as {scalar})",
        f"let outStdDev = arena.output({outs}, 0 as {scalar})",
        f"let outNote = arena.output({outs}, 0 as Int32)",
        f"let outGrad = arena.output({outs} * n, 0 as {scalar})",
    ])
    for p in func.params:
        name = camel(p.name)
        if p.ctype.startswith("rm_activity_error_detail"):
            plan.args.append("&detail")
        elif p.name in ("value", "std_dev"):
            plan.params.append(f"_ {name}: [{scalar}]")
            plan.args.append(f"arena.input({name})")
        elif p.name == "corr":
            plan.args.append("flat.isEmpty ? nil : arena.input(flat)")
        elif p.name.startswith("out_"):
            plan.args.append(camel(p.name))
        else:
            plan.params.append(f"_ {name}: {scalar}")
            plan.args.append(name)
    plan.params.append(f"correlation: [[{scalar}]]? = nil")
    build = (
        f"MeasuredResult<{scalar}>(value: outValue[i], stdDev: outStdDev[i], note: outNote[i], "
        "gradient: array(outGrad + i * n, n))"
    )
    if outs == 1:
        plan.result_type, plan.result = f"MeasuredResult<{scalar}>", build.replace("[i]", "[0]").replace(" + i * n", "")
    else:
        plan.result_type = f"[MeasuredResult<{scalar}>]"
        plan.result = f"(0..<{outs}).map {{ i in {build} }}"
    return plan


def render_function(func: Function) -> str:
    """Return the doc comment and the Swift function of one C function."""
    if func.suffix == "u":
        plan = measured_plan(func)
    elif func.suffix == "propagate":
        plan = propagate_plan(func)
    else:
        plan = plain_plan(func)
    call = f"rm_activity_{func.name}({', '.join(plan.args)})"
    if plan.callback:
        call = f"withCallback({plan.callback}) {{ callback in {call} }}"
    lines = [f"/// {func.comment or func.name.replace('_', ' ')} Calls `rm_activity_{func.name}`."]
    lines.append(f"public func {func.swift_name}({', '.join(plan.params)}) throws -> {plan.result_type} {{")
    lines.append("    let arena = Arena()")
    lines.append("    var detail = rm_activity_error_detail()")
    lines.extend(f"    {text}" for text in plan.pre)
    lines.append(f"    let status = {call}")
    lines.append("    try check(status, detail)")
    lines.append(f"    return {plan.result}")
    lines.append("}")
    return "\n".join(lines)


def render_files(functions: list[Function]) -> dict[str, str]:
    """Return the text of the generated Swift files."""
    plain = [f for f in functions if f.suffix == "plain"]
    uncertain = [f for f in functions if f.suffix != "plain"]
    bodies = {
        PLAIN_FILE: [render_function(f) for f in plain],
        UNCERTAIN_FILE: [render_function(f) for f in uncertain],
    }
    return {path: HEADER + "\n" + "\n\n".join(parts) + "\n" for path, parts in bodies.items()}


def plan_of(func: Function) -> Plan:
    """Return the plan of a function, whatever its form."""
    if func.suffix == "u":
        return measured_plan(func)
    if func.suffix == "propagate":
        return propagate_plan(func)
    return plain_plan(func)


def groups(functions: list[Function]) -> dict[str, list[Function]]:
    """Group the functions by Swift name, in file order."""
    result: dict[str, list[Function]] = {}
    for func in functions:
        result.setdefault(func.swift_name, []).append(func)
    return result


def signature(func: Function) -> str:
    """Return the Swift signature text of a function."""
    plan = plan_of(func)
    return f"func {func.swift_name}({', '.join(plan.params)}) throws -> {plan.result_type}"


def result_unit(name: str) -> str:
    """Return the unit of the result of a function."""
    unit = "no unit"
    if name.endswith(("Dt", "DtPropagate")):
        unit = "1/K"
    elif "ExcessEnthalpy" in name:
        unit = "J/mol"
    elif name.endswith("WorkLen"):
        unit = "count"
    elif "Pressure" in name and "Osmotic" not in name:
        unit = "input pressure unit, and fractions with no unit"
    return unit


def table_row(name: str, items: list[Function]) -> str:
    """Return one table line for a Swift function name."""
    plain = [f for f in items if f.suffix != "u"]
    base = plain[0]
    plan = plan_of(base)
    inputs = ", ".join(
        f"`{p.removeprefix('_ ').split(':')[0]}: {p.split(': ', 1)[1]}`"
        f" ({UNITS.get(p.removeprefix('_ ').split(':')[0], 'no unit')})"
        for p in plan.params
    )
    result = plan.result_type
    if base.suffix != "propagate" and any(f.suffix == "u" for f in items):
        result += f" or `MeasuredResult` (same unit)"
    forms = ["Double"]
    if any(f.single for f in items):
        forms.append("Float")
    if any(f.suffix == "u" for f in items):
        forms.append("Measured")
    cells = (f"`{name}`", inputs or "none", f"`{result}`, {result_unit(name)}", ", ".join(forms))
    return "| " + " | ".join(cells) + " |"


def render_table(functions: list[Function]) -> str:
    """Return the Markdown function table, with the helper functions of the package."""
    lines = [
        "| Function | Inputs, with units | Result, with unit | Forms |",
        "| --- | --- | --- | --- |",
        "| `version` | none | `String`, text | Double |",
    ]
    lines.extend(table_row(n, items) for n, items in groups(functions).items())
    return "\n".join(lines)


def plain_words(text: str) -> dict[str, str]:
    """Return the In plain words paragraph of each function in functions.md, by Swift name."""
    result = {}
    flags = re.MULTILINE | re.DOTALL
    for found in re.finditer(r"^### ([a-z][a-z0-9_]*)\s*$(.*?)(?=^### |\Z)", text, flags):
        words = re.search(r"\*\*In plain words:\*\*(.*?)(\n\s*\n|$)", found.group(2), re.DOTALL)
        if words:
            result[camel(found.group(1))] = " ".join(words.group(1).split())
    return result


def render_sections(functions: list[Function], words: dict[str, str]) -> str:
    """Return one section for each function that functions.md describes."""
    out = []
    for name, items in groups(functions).items():
        if name not in words:
            continue
        out.append(f"### {name}\n\n**In plain words:** {words[name]}\n")
        out.extend(f"`{signature(f)}`\n" for f in items)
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


DISPATCH_HEAD = """// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
// Copyright (c) 2026 Kevin J. Rice
import RiceMathActivity

"""

DISPATCH = """func dispatch{S}(_ number: Int, _ c: Cursor) throws -> [Double] {
    func s() -> {T} { c.scalar() }
    func v() -> [{T}] { c.array() }
    func rest() -> [{T}] { c.rest() }
    func tab() -> Interaction<{T}> { c.interaction() }
    func nrtl() -> Nrtl<{T}> { c.nrtl() }
    func uniquac() -> Uniquac<{T}> { c.uniquac() }
    func regular() -> Regular<{T}> { c.regular() }
    func unifac() -> Unifac<{T}> { c.unifac() }
    func nan(_ x: [{T}]) -> [{T}] { [{T}](repeating: .nan, count: x.count) }
    switch number {
    case 0: return try margulesLnGamma(s(), s(), s()).map(Double.init)
    case 1: return try [Double(margulesGibbsExcess(s(), s(), s()))]
    case 2: return try vanLaarLnGamma(s(), s(), s()).map(Double.init)
    case 3: return try [Double(vanLaarGibbsExcess(s(), s(), s()))]
    case 4: return try wilsonLnGamma(tab(), s(), rest()).map(Double.init)
    case 5: return try [Double(wilsonGibbsExcess(tab(), s(), rest()))]
    case 6: return try nrtlLnGamma(nrtl(), s(), rest()).map(Double.init)
    case 7: return try [Double(nrtlGibbsExcess(nrtl(), s(), rest()))]
    case 8: return try uniquacLnGamma(uniquac(), s(), rest()).map(Double.init)
    case 9: return try [Double(uniquacGibbsExcess(uniquac(), s(), rest()))]
    case 10: return try regularLnGamma(regular(), s(), rest()).map(Double.init)
    case 11: return try [Double(regularGibbsExcess(regular(), s(), rest()))]
    case 12: return try regularFloryHugginsLnGamma(regular(), s(), rest()).map(Double.init)
    case 13: return try [Double(regularFloryHugginsGibbsExcess(regular(), s(), rest()))]
    case 14: return try unifacLnGamma(unifac(), s(), rest()).map(Double.init)
    case 15: return try [Double(unifacGibbsExcess(unifac(), s(), rest()))]
    case 16: return try unifacDortmundLnGamma(unifac(), s(), rest()).map(Double.init)
    case 17: return try [Double(unifacDortmundGibbsExcess(unifac(), s(), rest()))]
    case 18: return try [Double(unifacWorkLen(Int(c.next()), Int(c.next())))]
    case 19: return try margulesLnGammaDx(s(), s(), s()).map(Double.init)
    case 20: return try [Double(margulesStability(s(), s(), s()))]
    case 21: return try vanLaarLnGammaDx(s(), s(), s()).map(Double.init)
    case 22: return try [Double(vanLaarStability(s(), s(), s()))]
    case 23: return try nrtlLnGammaDn(nrtl(), s(), rest()).map(Double.init)
    case 24: return try regularLnGammaDn(regular(), s(), rest()).map(Double.init)
    case 25: return try regularFloryHugginsLnGammaDn(regular(), s(), rest()).map(Double.init)
    case 26: return try uniquacLnGammaDn(uniquac(), s(), rest()).map(Double.init)
    case 27, 28:
        let psat = v()
        let x = v()
        try c.expectSlot()
        let pressure = number == 27
            ? try bubblePressure(psat, x, nan)
            : try dewPressure(psat, x, nan)
        return [Double(pressure.pressure)] + pressure.fractions.map(Double.init)
    case 29: return try [Double(dhllLnGamma(s(), s(), s(), s()))]
    case 30: return try [Double(edhLnGamma(s(), s(), s(), s(), s()))]
    case 31: return try [Double(daviesLnGamma(s(), s(), s(), s()))]
    case 32:
        return try [Double(pitzerLnGamma(s(), s(), s(), s(), s(), s(), s(), s(), s(), s()))]
    case 33:
        return try [Double(pitzerOsmoticCoefficient(
            s(), s(), s(), s(), s(), s(), s(), s(), s(), s()))]
    default: throw ReplayFailure.message("no replay call for number \\(number)")
    }
}
"""


def render_dispatch() -> str:
    """Return the text of the generated replay dispatch file of the tests."""
    parts = [
        DISPATCH.replace("{S}", suffix).replace("{T}", scalar)
        for suffix, scalar in (("64", "Double"), ("32", "Float"))
    ]
    return DISPATCH_HEAD + "\n".join(parts)


def build() -> dict[str, str]:
    """Return the new text of each generated file, by path."""
    functions = []
    for header in HEADERS:
        functions.extend(parse_header((ROOT / header).read_text(encoding="utf-8")))
    words = plain_words((ROOT / FUNCTIONS).read_text(encoding="utf-8"))
    page = (ROOT / PAGE).read_text(encoding="utf-8")
    page = splice(page, "swift-table", render_table(functions))
    page = splice(page, "swift-sections", render_sections(functions, words))
    files = render_files(functions)
    files[PAGE] = page
    files["swift/tests/RiceMathActivityTests/ReplayDispatch.swift"] = render_dispatch()
    return files


def main(argv: list[str]) -> int:
    """Write the generated files, or with --check report a difference."""
    status = 0
    for rel, text in build().items():
        path = ROOT / rel
        if "--check" in argv:
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                print(f"gen_swift: {rel} differs from the generator output")
                status = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
