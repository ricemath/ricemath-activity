# worker notes demand-c1e10b24f5f841619fbfcee19ab9acf3
- Plan: remove task names, 'plan row' and 'Row/task ACTIVITY-' from src/ doc comments, spec citations and docs; add tools/check_user_text.py with self-test; add gate step.
- Reviews failed: gate exit 1 on lint standard v1 (ruff baseline pairs differ) and capi/wasm checks.
- lint: ruff ALL on tools/check_user_text.py gives 47 errors (D103 etc); fixing the code, not the baseline
- rewrote check_user_text.py with pathlib/annotations/docstrings; re-running ruff and lint
- check_specs and lint_standard tests run; committing
