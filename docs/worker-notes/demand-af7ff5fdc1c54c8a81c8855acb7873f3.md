Plan: add `electrolyte` module (Debye-Hueckel limiting, extended DH, Davies, Pitzer single salt), all parameters caller inputs, no data table.
Why: doc marks electrolyte models missing and the task asks for them. Needs one `pub mod` line in src/lib.rs (AGENTS 3.1 normally forbids; unavoidable).
References: mpmath generator tools/oracle/gen_electrolyte.py -> tests/data/electrolyte.tsv (same pattern as gen_nrtl_dn.py). Next: generator, tests, code, doc, gate.
