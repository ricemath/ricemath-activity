Continue retained MATLAB error forms and fixture replay implementation.
Check the reported C detail pointer mismatch and repair its cause.
Preserve existing acceptance tests and allowed scope; run the declared gate.
Confirmed both scalar dispatch paths passed a pointer-to-pointer; corrected them to forward the caller-owned detail pointer.
The first focused build needed target/matlab created; reran with that build directory. MEX now compiles; Octave replay is running.
Focused error tests pass (5/5). Full gate passed manifest, specs, formatting, Clippy and initial lint checks; replay timing is pending.
Focused Octave suite passed all 18 blocks: 5700 replay rows across 29 functions, zero differences, 30.112 seconds. Full gate remains running.
