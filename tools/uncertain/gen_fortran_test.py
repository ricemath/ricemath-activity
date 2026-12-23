"""Write fortran/test/uncertain.f90: uncertain calls against tests/data/uncertain_reference.tsv."""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import gen_fortran_uncertain as g  # noqa: E402  (same folder, standard library only)

TEMPLATE = pathlib.Path(__file__).resolve().parent / "uncertain_test.f90.in"
OUT = g.ROOT / "fortran" / "test" / "uncertain.f90"


def cases():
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
        lines.append(f'            case ("{name}")')
        lines.append(f"                code = {name}({', '.join(call)}, res)")
    return "\n".join(lines)


def main():
    text = TEMPLATE.read_text().replace("@@CASES@@", cases())
    OUT.write_text(text)


if __name__ == "__main__":
    sys.exit(main())
