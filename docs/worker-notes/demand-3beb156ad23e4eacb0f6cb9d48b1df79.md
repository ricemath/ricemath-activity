Fix attempt: resolve the regular derivative generator mpmath import finding.
Inspect current generator and project checks; keep the derivative API and generated data unchanged.
Run focused Rust tests, Python static checks where available, and the declared gate.
Reproduced Pyright missing import; reused formulas.mpmath so both routes share its context. Checking static analysis, derivative tests, and gate next.
Complete: Pyright zero errors, Ruff clean, both regular_dn tests pass; oracle regeneration leaves data unchanged; full gate ends GATE GREEN.
