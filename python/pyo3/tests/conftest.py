# Copyright (c) 2026 Kevin J. Rice
"""Add the built pyo3 module folder to the pyrmactivity package path before collection."""

import os

import pyrmactivity

pyrmactivity.__path__.append(os.environ["PYRMACTIVITY_PYO3_DIR"])
