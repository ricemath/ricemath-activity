
Repair attempt: fix the reported Pyright attribute access in tools/check_assistant.py.
Preserve record serialization and all assistant checks.
Run targeted lint, assistant checks and relevant Rust tests; the full gate is reserved for the factory.
Reproduced the exact Pyright failure; replaced direct object attribute access with a callable obtained through getattr. Running focused lint and assistant verification next.
