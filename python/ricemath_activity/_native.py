# Copyright (c) 2026 Kevin J. Rice
"""Typed ctypes declarations in C export order; no shared error storage."""

import ctypes as c
import os
import re
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """Neither the explicit library nor the repository build is available."""


def load() -> c.CDLL:
    """Load the explicit path or release build; raise LibraryNotFoundError if unavailable."""
    extension = {"darwin": "dylib", "win32": "dll"}.get(sys.platform, "so")
    filename = ("" if sys.platform == "win32" else "lib") + "ricemath_activity_capi." + extension
    default = Path(__file__).resolve().parents[2] / "target/release" / filename
    explicit = os.environ.get("RICEMATH_ACTIVITY_LIB")
    try:
        return c.CDLL(str(explicit or default))
    except OSError as error:
        message = f"RICEMATH_ACTIVITY_LIB={explicit!r}; repository library={default}: {error}"
        raise LibraryNotFoundError(message) from error


# Read the generated ABI instead of maintaining a second list of C declarations.
HEADER = (Path(__file__).resolve().parents[2] / "capi/include/ricemath_activity.h").read_text()
TYPES: dict = {
    name: getattr(c, "c_" + kind)
    for name, kind in zip(
        ["int32_t", "uint32_t", "uint64_t", "size_t", "double", "float", "char"],
        ["int32", "uint32", "uint64", "size_t", "double", "float", "char"],
        strict=True,
    )
}


def declaration(text: str) -> tuple[str, type]:
    """Translate the fixed declaration syntax emitted by tools/gen_capi.py."""
    kind, name = text.removeprefix("const ").rsplit(" ", 1)
    value = TYPES[kind]
    if name.startswith("*"):
        value, name = c.POINTER(value), name[1:]
    if "[" in name:
        name, count = name.rstrip("]").split("[")
        value *= int(count)
    return name, value


for body, name in re.findall(r"typedef struct \{ (.*?) \} (\w+);", HEADER):
    TYPES[name] = type(
        name,
        (c.Structure,),
        {"_fields_": [declaration(item) for item in body.rstrip("; ").split("; ")]},
    )
for _suffix, _scalar in (("", c.c_double), ("_f32", c.c_float)):
    TYPES["rm_activity_callback" + _suffix] = c.CFUNCTYPE(
        _scalar,
        c.POINTER(_scalar),
        c.c_size_t,
        c.POINTER(_scalar),
    )
Detail = TYPES["rm_activity_error_detail"]
STRUCTS = {name.removeprefix("rm_activity_"): kind for name, kind in TYPES.items()}
PROTOTYPES = []
PARAMETERS = {}
LIB = load()
for result, name, params in re.findall(
    r"^(int32_t |const char \*)(rm_activity_\w+)\((.*?)\);",
    HEADER,
    re.MULTILINE,
):
    fields = [] if params == "void" else [declaration(p) for p in params.split(", ")]
    PARAMETERS[name] = [p for p, _ in fields]
    arguments = [kind for _, kind in fields]
    restype = c.c_int32 if result.strip() == "int32_t" else c.c_char_p
    PROTOTYPES.append((name, arguments, restype))
    function = getattr(LIB, name)
    function.argtypes, function.restype = arguments, restype
