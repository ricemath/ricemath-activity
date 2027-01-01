# Copyright (c) 2026 Kevin J. Rice
"""Typed ctypes declarations in C export order; no shared error storage."""

import ctypes as c
import importlib.util
import os
import re
import sys
from pathlib import Path
from typing import Any


class LibraryNotFoundError(OSError):
    """Neither the explicit library, the bundled library nor the repository build is available."""


PACKAGE = Path(__file__).resolve().parent
REPOSITORY = PACKAGE.parents[1]


def module_file() -> Path | None:
    """Return the file of the pyo3 module, found without an import, or None."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    return Path(spec.origin) if spec is not None and spec.origin else None


def load() -> c.CDLL:
    """Load the explicit path, the wheel's _lib/ copy, the release build or the pyo3 module file.

    An explicit RICEMATH_ACTIVITY_LIB is used alone; otherwise the bundled library of an
    installed wheel comes before the repository's target/release/ build, and the file of the
    pyo3 module (which holds the C functions) comes last.
    Raise LibraryNotFoundError if no candidate loads.
    """
    extension = {"darwin": "dylib", "win32": "dll"}.get(sys.platform, "so")
    filename = ("" if sys.platform == "win32" else "lib") + "ricemath_activity_capi." + extension
    bundled = PACKAGE / "_lib" / filename
    default = REPOSITORY / "target/release" / filename
    explicit = os.environ.get("RICEMATH_ACTIVITY_LIB")
    module = module_file()
    files = [p for p in (bundled, default, module) if p is not None and p.is_file()]
    candidates = [Path(explicit)] if explicit else files
    errors = [] if candidates else ["no library file found"]
    for candidate in candidates:
        try:
            return c.CDLL(str(candidate))
        except OSError as error:
            errors.append(f"{candidate}: {error}")
    message = (
        f"RICEMATH_ACTIVITY_LIB={explicit!r}; bundled library={bundled}; "
        f"repository library={default}; pyo3 module file={module}: {'; '.join(errors)}"
    )
    raise LibraryNotFoundError(message)


def header() -> str:
    """Read the C header bundled in _lib/ by the wheel build, else a copy."""
    name = "ricemath_activity.h"
    places = (
        PACKAGE / "_lib" / name,
        PACKAGE / "_header" / name,
        REPOSITORY / "capi/include" / name,
    )
    return next(place for place in places if place.is_file()).read_text()


# Read the generated ABI instead of maintaining a second list of C declarations.
HEADER = header()
TYPES: dict = {
    name: getattr(c, "c_" + kind)
    for name, kind in zip(
        ["int32_t", "int64_t", "uint32_t", "uint64_t", "size_t", "double", "float", "char"],
        ["int32", "int64", "uint32", "uint64", "size_t", "double", "float", "char"],
        strict=True,
    )
}


def declaration(text: str) -> tuple[str, type]:
    """Translate the fixed declaration syntax emitted by tools/gen_capi.py."""
    kind, name = text.removeprefix("const ").rsplit(" ", 1)
    value: Any = TYPES[kind]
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
    function.restype = restype
    function.argtypes = arguments
