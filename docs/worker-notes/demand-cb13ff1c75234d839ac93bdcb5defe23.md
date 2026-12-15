Plan: read part 2 simd (src/simd), add aarch64.rs NEON kernels, gate steps.
Added src/simd/aarch64.rs (NEON, vmulq/vaddq), mod.rs dispatch, gate step with SKIPPED line, prerequisites test. Clippy aarch64 ok, x86 tests ok. Running gate.
