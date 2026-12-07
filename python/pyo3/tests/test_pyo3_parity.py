# Copyright (c) 2026 Kevin J. Rice
"""Given the ctypes layer and the pyo3 module, prove equal names, signatures, bits and errors."""

import importlib
import inspect
import math
import struct
import sys
import threading
from array import array
from collections.abc import Callable, Iterator
from typing import Any

import pytest
import pyrmactivity
from pyrmactivity import _errors, _functions

_native_pyo3: Any = importlib.import_module("pyrmactivity._native_pyo3")

# Source modules that the pyo3 module covers so far (the rest is a continuation task).
MODULES = ("margules", "van_laar", "regular")
NAMES = [
    name + suffix
    for name, _ in _functions.ALL_FUNCTIONS
    if name.startswith(MODULES)
    for suffix in ("", "_f32")
]
BINARY = [name for name in NAMES if name.startswith(("margules", "van_laar"))]
REGULAR = [name for name in NAMES if name.startswith("regular")]
# Invented test inputs, not published data.
V, DELTA, T, X = [1.0e-4, 2.0e-4], [1.5e4, 2.0e4], 300.0, [0.4, 0.6]


def _bits(value: object) -> object:
    """Return the type and the f64 bit pattern of a float, or of each float of a tuple."""
    if isinstance(value, tuple):
        return tuple(_bits(item) for item in value)
    assert isinstance(value, float)
    return type(value), struct.pack("<d", value)


def _both(name: str) -> Iterator[Callable[..., Any]]:
    """Yield the ctypes function and the pyo3 function of one public name."""
    yield getattr(_functions, name)
    yield getattr(_native_pyo3, name)


def _regular_args(name: str, x: object = X) -> list[object]:
    """Return the arguments of a regular solution function, with a fresh output list."""
    return [V, DELTA, T, x, *([[0.0, 0.0]] if "ln_gamma" in name else [])]


def _caught(call: Callable[[], object]) -> tuple[type, dict[str, object], str]:
    """Return the class, the fields and the text of the error that a call raises."""
    with pytest.raises(Exception) as caught:  # noqa: PT011 - any class; the caller compares
        call()
    error = caught.value
    return type(error), dict(vars(error)), str(error)


@pytest.mark.parametrize("name", NAMES)
def test_pyo3_public_names_equal_ctypes_public_names(name: str) -> None:
    """Given both layers, each name has the same parameter names, kinds and defaults."""
    ctypes_fn, pyo3_fn = _both(name)
    ctypes_sig, pyo3_sig = inspect.signature(ctypes_fn), inspect.signature(pyo3_fn)
    assert [(p.name, p.kind, p.default) for p in pyo3_sig.parameters.values()] == [
        (p.name, p.kind, p.default) for p in ctypes_sig.parameters.values()
    ]
    assert _native_pyo3.ERRORS.index(_native_pyo3.InvalidInputError) == _errors.ERRORS.index(
        _errors.InvalidInputError,
    )


@pytest.mark.parametrize("x1", [0.0, 0.3, 0.75, 1.0])
@pytest.mark.parametrize("name", BINARY)
def test_binary_f64_and_f32_forms_give_equal_bits(name: str, x1: float) -> None:
    """Given a binary function, the pyo3 output has the dtype and bits of the ctypes output."""
    ctypes_fn, pyo3_fn = _both(name)
    assert _bits(pyo3_fn(0.5, 1.2, x1)) == _bits(ctypes_fn(0.5, 1.2, x1))


@pytest.mark.parametrize("name", REGULAR)
def test_regular_f64_and_f32_forms_give_equal_bits(name: str) -> None:
    """Given a regular function, the result and the written output list have equal bits."""
    ctypes_fn, pyo3_fn = _both(name)
    ctypes_args, pyo3_args = _regular_args(name), _regular_args(name)
    assert _bits(pyo3_fn(*pyo3_args)) == _bits(ctypes_fn(*ctypes_args))
    if "ln_gamma" in name:
        assert _bits(tuple(pyo3_args[-1])) == _bits(tuple(ctypes_args[-1]))


@pytest.mark.parametrize(
    ("name", "args"),
    [
        ("margules_ln_gamma", (0.5, 1.2, math.nan)),
        ("van_laar_gibbs_excess_f32", (0.5, -1.2, 0.5)),
        ("margules_stability", (math.inf, 1.0, 0.5)),
        ("regular_ln_gamma", (V, DELTA, T, [0.5], [0.0, 0.0])),
        ("regular_gibbs_excess_f32", (V, DELTA, -1.0, X)),
        ("regular_flory_huggins_ln_gamma_dn", (V, [1.0], T, X, [0.0, 0.0])),
        ("regular_ln_gamma_dn", (V, DELTA, T, X, [0.0])),
    ],
)
def test_invalid_input_raises_the_same_error(name: str, args: tuple[object, ...]) -> None:
    """Given an input that ctypes rejects, pyo3 raises the same class, status and message."""
    ctypes_fn, pyo3_fn = _both(name)
    ctypes_cls, ctypes_fields, ctypes_text = _caught(lambda: ctypes_fn(*args))
    pyo3_cls, pyo3_fields, pyo3_text = _caught(lambda: pyo3_fn(*args))
    assert issubclass(ctypes_cls, _errors.ActivityError)
    assert _native_pyo3.ERRORS.index(pyo3_cls) == _errors.ERRORS.index(ctypes_cls)
    assert pyo3_fields == ctypes_fields
    assert pyo3_text == ctypes_text


@pytest.mark.parametrize(
    "make",
    [
        lambda v: array("d", v),
        lambda v: memoryview(array("d", v)),
        lambda v: memoryview(struct.pack(f"{len(v)}d", *v)).cast("d"),
    ],
    ids=["array", "memoryview", "bytes"],
)
@pytest.mark.parametrize("name", ["regular_gibbs_excess", "regular_gibbs_excess_f32"])
def test_slice_inputs_use_the_buffer_protocol(name: str, make: Callable[[list], object]) -> None:
    """Given buffer inputs, the pyo3 call equals the ctypes call on lists."""
    ctypes_fn, pyo3_fn = _both(name)
    assert _bits(pyo3_fn(make(V), make(DELTA), T, make(X))) == _bits(ctypes_fn(V, DELTA, T, X))


def test_a_buffer_with_the_wrong_item_format_raises_the_ctypes_class() -> None:
    """Given a buffer of characters, both layers raise the same error class."""
    wrong = array("w", "ab")
    ctypes_fn, pyo3_fn = _both("regular_gibbs_excess")
    ctypes_cls = _caught(lambda: ctypes_fn(V, DELTA, T, wrong))[0]
    assert _caught(lambda: pyo3_fn(V, DELTA, T, wrong))[0] is ctypes_cls is TypeError


def test_init_selects_pyo3_else_ctypes(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given the pyo3 module present, then hidden, the package binds pyo3, then ctypes."""
    module: Any = pyrmactivity
    assert module._select() is _native_pyo3
    for name in NAMES:
        assert getattr(pyrmactivity, name) is getattr(_native_pyo3, name)
    with monkeypatch.context() as patch:
        patch.setitem(sys.modules, "pyrmactivity._native_pyo3", None)
        assert module._select() is None
        for name in NAMES:
            assert getattr(pyrmactivity, name) is getattr(_functions, name)
    assert module._select() is _native_pyo3


def test_gil_is_released_around_pure_math() -> None:
    """Given a long call, a second thread makes progress during it."""
    n = 2_000_000
    v, delta, x = array("d", [1.0e-4] * n), array("d", [1.5e4] * n), array("d", [1.0 / n] * n)
    counter, stop = [0], threading.Event()

    def count() -> None:
        while not stop.is_set():
            counter[0] += 1

    interval = sys.getswitchinterval()
    sys.setswitchinterval(30.0)
    worker = threading.Thread(target=count)
    try:
        worker.start()
        before = counter[0]
        _native_pyo3.regular_flory_huggins_gibbs_excess(v, delta, T, x)
        after = counter[0]
    finally:
        stop.set()
        sys.setswitchinterval(interval)
        worker.join()
    assert after > before
