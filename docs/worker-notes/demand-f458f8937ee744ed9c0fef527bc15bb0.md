Implement caller-owned C error details in capi/src/lib.rs and append the documented C boundary rules to AGENTS.md.
Start with Rust regression tests covering layout, failures, clearing, text copying, panic, and independent callers.
Preserve core error codes and outputs; add the fixed C metadata functions and constants.
Validate with focused C library tests, no-default-features check, and tools/gate.sh.
