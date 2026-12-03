Implement the authorized wasm workspace member and plain C ABI within the named paths.
Read the plan, provenance, C boundary, and replay argument layouts before implementation.
Write native tests first, then dispatch and boundary state; verify focused tests, wasm imports, and gate.
Keep the fixed task scope and record validation or environment limits here.
Read the core/replay and C boundary; initial native tests fail because dispatch/state are absent. Current C exports cover 19 functions; preserve these then append the remaining ten named core functions. The wasm target is not installed.
Implemented all dispatch cases and boundary state; both float types match direct core bits for all 29 functions. The export-name test exposed a parser bug on commas inside C doc strings; fixing that and adding error coverage before lint/gate checks.
Focused native tests now pass; workspace lint checks for the member pass. Required wasm build failed with E0463 because wasm32-unknown-unknown is absent, so import count/size cannot yet be measured. Completing error/bounds tests and ABI documentation next.
Added error-code/detail checks for every module in both float forms, success detail clearing, and oversize rejection; all four native tests pass in under one second. Tightening wire-count validation and documenting the host callback frame before running the full gate.
Documented all exports, function numbers, detail layout, integer slots and full-vector host frames. Corrected a test that treated a valid wide-integer bit pattern as a negative number; five native tests pass. Full gate is running.
Gate passed Rust/C/docs/fixtures, then staticcheck failed writing its read-only default cache. Rerun with XDG_CACHE_HOME under target; VLE slots now follow core argument order and interaction dimensions are checked before core arithmetic.
Writable-cache gate now passes Rust/C and Go lint (0 issues); race tests and cross builds remain in progress. Wasm target build/import/size verification still requires the missing target.
- 2026-12-03T06:23:54Z launcher: no commit for 60 s; 754 s elapsed. Files changed so far: AGENTS.md, Cargo.lock, Cargo.toml, docs/wasm.md, docs/worker-notes/demand-21bfcbde96d34832b503106bcc9fed12.md, wasm/Cargo.toml, wasm/src/lib.rs.
Complete: final focused tests pass (five tests, all 29 calls in both types); final gate exits 0 with GATE GREEN using writable cache. Wasm build/import/size check remains unavailable solely because its Rust target is absent. Current C exports cover 19 requested functions; the ten other core functions are appended and documented.
