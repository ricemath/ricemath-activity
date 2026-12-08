# Copyright (c) 2026 Kevin J. Rice
"""Add the built pyo3 module folder to the pyrmathactivity package path before collection."""

import os

import pyrmathactivity

pyrmathactivity.__path__.append(os.environ["PYRMATHACTIVITY_PYO3_DIR"])
