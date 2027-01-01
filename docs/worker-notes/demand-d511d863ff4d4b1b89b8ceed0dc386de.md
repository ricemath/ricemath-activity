Implement the JavaScript number forms from the existing number-form register.
Read the repository rules and inspect the wasm generator and tests first.
Add generated wrappers, declarations, coverage and edge-case tests, and the Number types documentation.
Run focused tests and applicable lint steps; the factory runs the full gate.
Confirmed the number-form register and C ratio ABI exist; added a failing JavaScript test before implementation. Ratio calls will use a generated fixed-buffer wasm bridge to the C functions.
Implemented the generator, signed-ratio wasm bridge, shared JavaScript dispatch, and declaration extension. Next checks compile the bridge and validate the generated types and examples.
The wasm bridge builds and TypeScript checks pass. Updating package copies, Excel's explicit form exclusions, generated scalar examples and register-driven coverage before the complete focused replay.
Added register-driven coverage of every available suffix, generated scalar examples, both namespace checks, denominator/range/lossy-integer edges, and the Number types examples. Existing derivative fixture records provide double-precision inputs, so the suffix comparison uses those inputs through the existing f32 API.
All 70 added forms pass coverage and conversion-edge checks in both namespaces; 6027 existing fixture rows replay with equal bits. Clippy found unsafe-block granularity and explicit-pointer style findings in the generated bridge; the generator now emits one documented unsafe operation per block.
The focused wasm Rust tests, 70-form Node test, named/generic comparisons, uncertain references and README examples pass. Extending generated examples to translate the register's array/structure examples directly, and updating the Excel build asset list for the generated JavaScript import.
Register examples now cover every F32 method directly, including model arrays and structures. Added compile-time TypeScript input/output checks; final consumer, packaging, language parity and lint verification is in progress.
