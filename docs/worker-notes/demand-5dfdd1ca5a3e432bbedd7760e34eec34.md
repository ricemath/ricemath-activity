# demand-5dfdd1ca notes
Goal: fix gate failure from review: ruff format would reformat 1 file (wheel test, assert line ~59).
Plan: run ruff format --check on python/, fix formatting, rerun gate, commit.
- ruff format applied to python/tests/wheel/test_pyo3_wheel.py; running full gate next
