Implement the assistant catalogue, question search, and package resource checks.
Use documented Python signatures, units, and bibliography sources only.
Run focused checks and gate additions; full gate is reserved for the factory.
Confirmed ctypes and compiled bindings need shared discovery; added installed-wheel resource test first.
Built the C library offline; the new resource test fails as expected because assistant.json is absent. Checker now handles native functions, records and ideal VLE callbacks.
All 48 documented examples replayed; 43 search questions cover all groups. Two searches missed; improving aliases for molecular size and solubility parameters without changing questions.
