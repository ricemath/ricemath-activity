# Copyright (c) 2026 Kevin J. Rice
"""Given native Rust results, verify the ctypes boundary and public contract."""

import inspect

import ricemath_activity as activity


def test_public_functions() -> None:
    """Given the package, every row function has its Rust parameter names."""
    assert str(inspect.signature(activity.margules_ln_gamma)) == "(a12, a21, x1)"
    assert activity.margules_ln_gamma(1.0, 1.0, 0.5) == (0.25, 0.25)
