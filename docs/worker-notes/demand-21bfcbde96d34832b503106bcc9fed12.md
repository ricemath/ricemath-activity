Implement the authorized wasm workspace member and plain C ABI within the named paths.
Read the plan, provenance, C boundary, and replay argument layouts before implementation.
Write native tests first, then dispatch and boundary state; verify focused tests, wasm imports, and gate.
Keep the fixed task scope and record validation or environment limits here.
Read the core/replay and C boundary; initial native tests fail because dispatch/state are absent. Current C exports cover 19 functions; preserve these then append the remaining ten named core functions. The wasm target is not installed.
