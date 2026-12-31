
Repair attempt: fix the reported Pyright attribute access in tools/check_assistant.py.
Preserve record serialization and all assistant checks.
Run targeted lint, assistant checks and relevant Rust tests; the full gate is reserved for the factory.
Reproduced the exact Pyright failure; replaced direct object attribute access with a callable obtained through getattr. Running focused lint and assistant verification next.
Assistant self-test and full catalogue check passed (49 functions, 43 questions); three Rust assistant tests passed. Pyright also required an explicit dictionary return type for the dynamic record method; added that cast without lint exceptions.
Finished: Pyright reports zero errors; Ruff passes; all 14 bibliography Rust tests pass; both assistant gate commands pass (49 functions, 43 questions). Nested records and importlib.resources catalogue equality also pass. Full gate and installed-wheel test remain for the factory, as required by this run budget.
