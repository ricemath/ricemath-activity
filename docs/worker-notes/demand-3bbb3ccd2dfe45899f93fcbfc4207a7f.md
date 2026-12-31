Implement the assistant catalogue, question search, and package resource checks.
Use documented Python signatures, units, and bibliography sources only.
Run focused checks and gate additions; full gate is reserved for the factory.
Confirmed ctypes and compiled bindings need shared discovery; added installed-wheel resource test first.
Built the C library offline; the new resource test fails as expected because assistant.json is absent. Checker now handles native functions, records and ideal VLE callbacks.
