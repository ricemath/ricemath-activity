Implement composition derivatives for the two regular solution models.
Begin with failing Rust tests, then derive the implementation from the module formulas.
Generate independent oracle data and verify symmetry, Gibbs-Duhem, scaling, and rounding.
Run the focused tests and the project gate; preserve the assigned file scope.
Read rules and derived both matrices; wrote property tests before implementation.
Focused test failed as expected: both derivative APIs absent. Implemented APIs and independent generator; next generate data and finish replay.
Both oracle routes agreed. Focused Rust tests passed (3 tests, 0.01 s); full gate now checking lint and compatibility.
First gate caught one Rust branch-style lint and Python formatting issues; fixed without weakening lint rules.
Rust clippy passes. Corrected generator precision-bound calculation and lint formatting; regenerated both fixtures from independent routes.
Full suite passed runtime tests; doctest exposed an overly strict exact-zero assertion for the Flory term. Correcting the example tolerance.
Property checks now cover every generated matrix in both types. Added overflow, input precedence, and one-component checks; no protected files changed.
All generator lint checks pass. Final gate checks the new overflow tests, no_std mode, doctests, and unchanged validation report.
Final row is 398 added lines excluding the separately required worker notes; generator-produced data retain full provenance and rules.
Completed: both APIs, generated f64/f32 data, independent O/S validation, Rust replay and property tests, and implemented spec. Final tools/gate.sh ended GATE GREEN, including no_std and microcontroller builds; diff check passed.
