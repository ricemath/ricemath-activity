Implement original UNIFAC from the repository module contract and permitted sources.
Write replay and property tests first and confirm failure before implementation.
Restrict model changes to the UNIFAC module, tests, and spec; retain this required work record.
Validate focused Rust tests, no_std tests, and the declared project gate.
Replay tests failed as required with unresolved UNIFAC imports; added property and ordered input-check tests, next implement the documented residual and combinatorial operations.
Implemented the documented scratch layout and shared residual; all four route P properties, ordered argument checks, and strict Clippy pass.
Fixture incompatibility: both UNIFAC functions, case 324, t=300, x=[1,1], i=None expect InvalidInput:r, but protected Groups::new returns InvalidInput:q because R has length 4 and Q length 5. No numeric bound applies to this error row; fixtures and shared code remain unchanged. Next run the complete gate.
Gate passed fixture integrity, specs, formatting, Clippy and lint checks, then stopped on case 324; no_std repeats the same mismatch. Split replay by type so f32 is checked despite the f64 failure.
Both float types and both functions have only case 324 failing; all numeric fixture rows pass. Property tests pass in std and no_std, doctests and Wilson regression tests pass. Kept replay failures visible and consolidated test plumbing to stay within the row size limit.
Stopped with implementation, docs, spec and tests written. Final validation is blocked only by protected fixture case 324's r/q error-name mismatch in both functions/types; the gate exits 101 rather than GATE GREEN. Fixtures, shared API and tools were not changed; no git writes were run.
