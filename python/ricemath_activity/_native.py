# Copyright (c) 2026 Kevin J. Rice
"""Typed ctypes declarations in C export order; no shared error storage."""

import ctypes as c
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """Neither the explicit library nor the repository build is available."""


def load() -> c.CDLL:
    """Load the explicit path, or the platform's repository release build.

    Raises:
        LibraryNotFoundError: The selected library cannot be loaded.

    """
    filename = {
        "darwin": "libricemath_activity_capi.dylib",
        "win32": "ricemath_activity_capi.dll",
    }.get(sys.platform, "libricemath_activity_capi.so")
    default = Path(__file__).resolve().parents[2] / "target/release" / filename
    explicit = os.environ.get("RICEMATH_ACTIVITY_LIB")
    try:
        return c.CDLL(str(explicit or default))
    except OSError as error:
        message = f"RICEMATH_ACTIVITY_LIB={explicit!r}; repository library={default}: {error}"
        raise LibraryNotFoundError(message) from error


Detail = type(
    "Detail",
    (c.Structure,),
    {
        "_fields_": [
            ("code", c.c_int32),
            ("set", c.c_uint32),
            ("expected", c.c_uint64),
            ("found", c.c_uint64),
            ("index", c.c_uint64),
            ("expected_value", c.c_double),
            ("found_value", c.c_double),
            ("field", c.c_char * 32),
            ("reason", c.c_char * 128),
        ],
    },
)
STRUCTS = {}
for suffix, scalar in (("", c.c_double), ("_f32", c.c_float)):
    pointer = c.POINTER(scalar)
    interaction = [("n", c.c_size_t)]
    for field in ("a", "b", "e", "f"):
        interaction.extend(((field, pointer), (field + "_len", c.c_size_t)))
    definitions = {"interaction": interaction}
    for name, fields in (("regular", ("v", "delta")), ("groups", ("r", "q", "main", "nu"))):
        definitions[name] = [("n", c.c_size_t), ("m", c.c_size_t)] if name == "groups" else []
        for field in fields:
            definitions[name].extend(
                (
                    (field, c.POINTER(c.c_size_t) if field == "main" else pointer),
                    (field + "_len", c.c_size_t),
                ),
            )
    for name, fields in definitions.items():
        STRUCTS[name + suffix] = type(name + suffix, (c.Structure,), {"_fields_": fields})
    for name, fields in {
        "nrtl": [
            ("tau", STRUCTS["interaction" + suffix]),
            ("alpha", pointer),
            ("alpha_len", c.c_size_t),
        ],
        "uniquac": [
            ("tau", STRUCTS["interaction" + suffix]),
            ("r", pointer),
            ("r_len", c.c_size_t),
            ("q", pointer),
            ("q_len", c.c_size_t),
        ],
        "unifac": [
            ("groups", STRUCTS["groups" + suffix]),
            ("psi", STRUCTS["interaction" + suffix]),
        ],
    }.items():
        STRUCTS[name + suffix] = type(name + suffix, (c.Structure,), {"_fields_": fields})

# Each entry records C argument kinds; all fallible calls end in output(s), detail.
EXPORTS = []
EXPORTS += [
    (name, "a12: val, a21: val, x1: val, out: pair")
    for name in [
        "margules_ln_gamma",
        "van_laar_ln_gamma",
        "margules_ln_gamma_dx",
        "van_laar_ln_gamma_dx",
    ]
]
EXPORTS += [
    (name, "a12: val, a21: val, x1: val, out: out")
    for name in [
        "margules_gibbs_excess",
        "van_laar_gibbs_excess",
        "margules_stability",
        "van_laar_stability",
    ]
]
EXPORTS += [
    (
        name,
        "lambda: table, t: val, x: arr, x_len: len, work: work, work_len: len, out: buf, out_len: len",
    )
    for name in ["wilson_ln_gamma"]
]
EXPORTS += [
    (name, "lambda: table, t: val, x: arr, x_len: len, out: out")
    for name in ["wilson_gibbs_excess"]
]
EXPORTS += [
    (
        name,
        "model: nrtl, t: val, x: arr, x_len: len, work: work, work_len: len, out: buf, out_len: len",
    )
    for name in ["nrtl_ln_gamma", "nrtl_ln_gamma_dn"]
]
EXPORTS += [
    (name, "model: nrtl, t: val, x: arr, x_len: len, out: out") for name in ["nrtl_gibbs_excess"]
]
EXPORTS += [
    (
        name,
        "model: uniquac, t: val, x: arr, x_len: len, work: work, work_len: len, out: buf, out_len: len",
    )
    for name in ["uniquac_ln_gamma"]
]
EXPORTS += [
    (name, "model: uniquac, t: val, x: arr, x_len: len, out: out")
    for name in ["uniquac_gibbs_excess"]
]
EXPORTS += [
    (name, "model: regular, t: val, x: arr, x_len: len, out: buf, out_len: len")
    for name in [
        "regular_ln_gamma",
        "regular_flory_huggins_ln_gamma",
        "regular_ln_gamma_dn",
        "regular_flory_huggins_ln_gamma_dn",
    ]
]
EXPORTS += [
    (name, "model: regular, t: val, x: arr, x_len: len, out: out")
    for name in ["regular_gibbs_excess", "regular_flory_huggins_gibbs_excess"]
]
EXPORTS += [
    (
        name,
        "model: unifac, t: val, x: arr, x_len: len, work: work, work_len: len, out: buf, out_len: len",
    )
    for name in ["unifac_ln_gamma", "unifac_dortmund_ln_gamma"]
]
EXPORTS += [
    (name, "model: unifac, t: val, x: arr, x_len: len, work: work, work_len: len, out: out")
    for name in ["unifac_gibbs_excess", "unifac_dortmund_gibbs_excess"]
]

PROTOTYPES = [
    ("rm_activity_error_kind", [c.c_int32], c.c_int32),
    ("rm_activity_error_kind_name", [c.c_int32], c.c_char_p),
    ("rm_activity_version", [], c.c_char_p),
]
for name, params in EXPORTS:
    for suffix, scalar in (("", c.c_double), ("_f32", c.c_float)):
        kinds = {
            "val": scalar,
            "len": c.c_size_t,
            "arr": c.POINTER(scalar),
            "out": c.POINTER(scalar),
            "pair": c.POINTER(scalar),
            "buf": c.POINTER(scalar),
            "work": c.POINTER(c.c_double),
        }
        kinds.update(
            {
                key: c.POINTER(STRUCTS[model + suffix])
                for key, model in (
                    ("table", "interaction"),
                    ("nrtl", "nrtl"),
                    ("uniquac", "uniquac"),
                    ("regular", "regular"),
                    ("unifac", "unifac"),
                )
            },
        )
        PROTOTYPES.append(
            (
                "rm_activity_" + name + suffix,
                [kinds[p.split(": ")[1]] for p in params.split(", ")] + [c.POINTER(Detail)],
                c.c_int32,
            ),
        )
PROTOTYPES.append(
    (
        "rm_activity_unifac_work_len",
        [c.c_size_t, c.c_size_t, c.POINTER(c.c_size_t), c.POINTER(Detail)],
        c.c_int32,
    ),
)
LIB = load()
for name, arguments, result in PROTOTYPES:
    function = getattr(LIB, name)
    function.argtypes, function.restype = arguments, result
