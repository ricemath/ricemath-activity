Plan: add `electrolyte` module (Debye-Hueckel limiting, extended DH, Davies, Pitzer single salt), all parameters caller inputs, no data table.
Why: doc marks electrolyte models missing and the task asks for them. Needs one `pub mod` line in src/lib.rs (AGENTS 3.1 normally forbids; unavoidable).
References: mpmath generator tools/oracle/gen_electrolyte.py -> tests/data/electrolyte.tsv (same pattern as gen_nrtl_dn.py). Next: generator, tests, code, doc, gate.
- 2026-12-16T07:31:38Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: docs/expansion/x66-liquid-liquid-flash-electrol.md, docs/worker-notes/demand-af7ff5fdc1c54c8a81c8855acb7873f3.md, src/electrolyte.rs, src/lib.rs, tests/data/electrolyte.tsv, tests/electrolyte.rs, tests/sverif.rs, tools/oracle/gen_electrolyte.py.
