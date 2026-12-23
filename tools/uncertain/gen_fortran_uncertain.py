"""Write the uncertain-number part of fortran/src/ricemath_activity.f90 (idempotent)."""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
SRC = ROOT / "fortran" / "src" / "ricemath_activity.f90"

BIN = [("a12", "r"), ("a21", "r"), ("x1", "r")]
FUNCS = []
for model in ("margules", "van_laar"):
    for suffix, m in (("ln_gamma", 2), ("gibbs_excess", 1), ("ln_gamma_dx", 2), ("stability", 1)):
        FUNCS.append((f"{model}_{suffix}", m, BIN))
FUNCS += [
    (
        "dhll_ln_gamma",
        1,
        [("a", "r"), ("z_plus", "i"), ("z_minus", "i"), ("ionic_strength", "r")],
    ),
    (
        "edh_ln_gamma",
        1,
        [("a", "r"), ("ba", "r"), ("z_plus", "i"), ("z_minus", "i"), ("ionic_strength", "r")],
    ),
    (
        "davies_ln_gamma",
        1,
        [("a", "r"), ("z_plus", "i"), ("z_minus", "i"), ("ionic_strength", "r")],
    ),
]
PITZER = [("a_phi", "r"), ("beta0", "r"), ("beta1", "r"), ("c_phi", "r"), ("alpha", "r"),
          ("z_m", "i"), ("z_x", "i"), ("nu_m", "i"), ("nu_x", "i"), ("molality", "r")]
FUNCS += [("pitzer_ln_gamma", 1, PITZER), ("pitzer_osmotic_coefficient", 1, PITZER)]

TYPES = """\
    !> A measured number: a value and its standard deviation (same unit as the value).
    type :: measured
        real(c_double) :: value = 0.0_c_double
        real(c_double) :: std_dev = 0.0_c_double
    end type measured

    !> The result of an uncertain call: values, standard deviations, notes, gradient.
    !> note(k) is 0, or kind + 256 * (input position + 1); kind 1 is near_limit,
    !> kind 2 is unavailable (value and std_dev are NaN).
    type :: uncertain_result
        integer :: n_out = 0
        integer :: n_in = 0
        real(c_double) :: value(2) = 0.0_c_double
        real(c_double) :: std_dev(2) = 0.0_c_double
        integer(c_int32_t) :: note(2) = 0_c_int32_t
        real(c_double) :: grad(2, 10) = 0.0_c_double
    end type uncertain_result

    integer(c_int), parameter :: RM_ACTIVITY_BAD_STD_DEV = 7
    integer(c_int), parameter :: RM_ACTIVITY_BAD_CORRELATION = 8
    integer(c_int), parameter :: RM_ACTIVITY_UNAVAILABLE = 9
    integer(c_int32_t), parameter :: RM_ACTIVITY_NOTE_NEAR_LIMIT = 1
    integer(c_int32_t), parameter :: RM_ACTIVITY_NOTE_UNAVAILABLE = 2

"""


def reals(args: list) -> list:
    """Names of the real inputs."""
    return [a for a, k in args if k == "r"]


def ints(args: list) -> list:
    """Names of the integer inputs."""
    return [a for a, k in args if k == "i"]


def decls() -> str:
    """Fortran declarations of the C interfaces and generic names."""
    out = [
        "    interface",
        '        function c_note_text(note) result(text) bind(c, name="rm_activity_note_text")',
        "            import",
        "            integer(c_int32_t), value :: note",
        "            type(c_ptr) :: text",
        "        end function c_note_text",
        "    end interface",
        "",
    ]
    for name, _m, args in FUNCS:
        tail = ["corr", "out_value", "out_std_dev", "out_note", "out_grad", "detail"]
        sig = ", ".join(["value", "std_dev", *ints(args), *tail])
        out += [
            "    interface",
            f"        function c_{name}_propagate({sig}) result(code) &",
            f'            bind(c, name="rm_activity_{name}_propagate")',
            "            import",
            "            real(c_double), intent(in) :: value(*)",
            "            real(c_double), intent(in) :: std_dev(*)",
        ] + [f"            real(c_double), value :: {i}" for i in ints(args)] + [
            "            type(c_ptr), value :: corr",
            "            real(c_double), intent(out) :: out_value(*)",
            "            real(c_double), intent(out) :: out_std_dev(*)",
            "            integer(c_int32_t), intent(out) :: out_note(*)",
            "            real(c_double), intent(out) :: out_grad(*)",
            "            type(rm_activity_error_detail), intent(out), optional :: detail",
            "            integer(c_int32_t) :: code",
            f"        end function c_{name}_propagate",
            "    end interface",
            "    interface " + name,
            f"        procedure {name}",
            f"        module procedure {name}_u",
            "    end interface " + name,
            "",
        ]
    return "\n".join(out) + "\n"


def procs() -> str:
    """Fortran procedures of the uncertain calls."""
    out = [
        "    !> The text of a note of an uncertain result.",
        "    function note_text(note) result(text)",
        "        integer(c_int32_t), intent(in) :: note",
        "        character(len=:), allocatable :: text",
        "",
        "        text = pointer_text(c_note_text(note))",
        "    end function note_text",
        "",
        "    !> The input position (1-based) that a note names, or 0.",
        "    pure function note_input(note) result(position)",
        "        integer(c_int32_t), intent(in) :: note",
        "        integer :: position",
        "",
        "        position = int(note / 256_c_int32_t)",
        "    end function note_input",
        "",
        "    !> The kind of a note: 0 none, 1 near_limit, 2 unavailable.",
        "    pure function note_kind(note) result(kind)",
        "        integer(c_int32_t), intent(in) :: note",
        "        integer :: kind",
        "",
        "        kind = int(iand(note, 255_c_int32_t))",
        "    end function note_kind",
        "",
    ]
    for name, m, args in FUNCS:
        r = reals(args)
        n = len(r)
        names = [a for a, _ in args]
        out += [
            f"    !> Uncertain form of {name}: one measured number for each real input.",
            f"    function {name}_u({', '.join(names)}, res, detail, corr) result(code)",
        ]
        for a, k in args:
            out.append(f"        type(measured), intent(in) :: {a}" if k == "r"
                       else f"        real(c_double), intent(in) :: {a}")
        out += [
            "        type(uncertain_result), intent(out) :: res",
            "        type(rm_activity_error_detail), intent(out), optional :: detail",
            "        real(c_double), intent(in), optional :: corr(:, :)",
            "        integer(c_int32_t) :: code",
            f"        real(c_double) :: v({n}), s({n}), g({n}, {m})",
            f"        real(c_double), target :: c({n}, {n})",
            "        type(c_ptr) :: cp",
            "        integer :: j",
            "",
        ]
        for idx, a in enumerate(r, 1):
            out.append(f"        v({idx}) = {a}%value")
            out.append(f"        s({idx}) = {a}%std_dev")
        out += [
            "        cp = c_null_ptr",
            "        if (present(corr)) then",
            f"            if (size(corr, 1) /= {n} .or. size(corr, 2) /= {n}) then",
            "                code = RM_ACTIVITY_BAD_CORRELATION",
            "                return",
            "            end if",
            "            c = corr",
            "            cp = c_loc(c)",
            "        end if",
            "        res = uncertain_result()",
            f"        res%n_out = {m}",
            f"        res%n_in = {n}",
            "        g = 0.0_c_double",
        ]
        call = ", ".join(["v", "s", *ints(args), "cp", "res%value", "res%std_dev", "res%note", "g"])
        out.append(f"        code = c_{name}_propagate({call}, detail)")
        out += [
            "        if (code /= RM_ACTIVITY_OK) return",
            f"        do j = 1, {m}",
            f"            res%grad(j, 1:{n}) = g(:, j)",
            "        end do",
            f"    end function {name}_u",
            "",
        ]
    return "\n".join(out) + "\n"


def splice(text: str, tag: str, body: str, anchor: str) -> str:
    """Replace the generated block of one tag, placed before the anchor."""
    begin = f"    !> BEGIN GENERATED {tag} (tools/uncertain/gen_fortran_uncertain.py)\n"
    end = f"    !> END GENERATED {tag}\n"
    text = re.sub(re.escape(begin) + ".*?" + re.escape(end), "", text, flags=re.DOTALL)
    i = text.index(anchor)
    return text[:i] + begin + body + end + text[i:]


def main() -> None:
    """Regenerate the source file."""
    text = SRC.read_text()
    text = splice(text, "types", TYPES, "    abstract interface\n")
    text = splice(text, "decls", decls(), "\ncontains\n")
    text = splice(text, "procs", procs(), "end module ricemath_activity")
    SRC.write_text(text)


if __name__ == "__main__":
    sys.exit(main())
