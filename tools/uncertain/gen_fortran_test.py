"""Write fortran/test/uncertain.f90: uncertain calls against tests/data/uncertain_reference.tsv."""
import importlib
import pathlib
import sys
from types import ModuleType

HERE = pathlib.Path(__file__).resolve().parent
TEMPLATE = HERE / "uncertain_test.f90.in"
OUT = HERE.parents[1] / "fortran" / "test" / "uncertain.f90"


def cases(g: ModuleType) -> str:
    """Return the select-case lines of the test."""
    lines = []
    for name, _m, args in g.FUNCS:
        call = []
        ri = 0
        ii = 0
        for _a, k in args:
            if k == "r":
                ri += 1
                call.append(f"measured(p({ri}), 0.0_c_double)")
            else:
                ii += 1
                call.append(f"iv({ii})")
        lines.extend((
            f'            case ("{name}")',
            f"                code = {name}({', '.join(call)}, res)",
        ))
    return "\n".join(lines)


def main() -> None:
    """Write the test program."""
    sys.path.insert(0, str(HERE))
    g = importlib.import_module("gen_fortran_uncertain")
    text = TEMPLATE.read_text().replace("@@CASES@@", cases(g))
    OUT.write_text(text)


if __name__ == "__main__":
    sys.exit(main())
