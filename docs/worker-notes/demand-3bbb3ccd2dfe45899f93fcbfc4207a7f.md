Implement the assistant catalogue, question search, and package resource checks.
Use documented Python signatures, units, and bibliography sources only.
Run focused checks and gate additions; full gate is reserved for the factory.
Confirmed ctypes and compiled bindings need shared discovery; added installed-wheel resource test first.
Built the C library offline; the new resource test fails as expected because assistant.json is absent. Checker now handles native functions, records and ideal VLE callbacks.
All 48 documented examples replayed; 43 search questions cover all groups. Two searches missed; improving aliases for molecular size and solubility parameters without changing questions.
Catalogue and all 43 searches pass with 49 functions; added Rust checks to the existing package-excluded bibliography tests. Preparing compiled-wheel verification.
Verified all 49 original documentation examples match their printed page results. Both assistant gate modes pass; three new Rust tests pass in 0.21 seconds. Wheel build is underway.
All 14 bibliography Rust tests passed. Strict clippy found three unnecessary raw-string delimiters in the new tests; corrected them. Built the wheel offline and started installed-wheel tests.
Installed wheel: six tests passed, including importlib.resources catalogue equality; checker and self-test also pass against installed compiled bindings. Four packaging tests pass; regeneration is byte-identical.
Completed catalogue, 43 search cases, checker, resource packaging, tests and gate part. Focused gate part, all 14 bibliography tests, clippy, ruff and documentation lint pass. Full tools/gate.sh is reserved for the factory by the session rule.
