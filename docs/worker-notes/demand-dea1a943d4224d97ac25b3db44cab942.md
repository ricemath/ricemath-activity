I will inspect the Fortran bindings and their replay tests for the eight UNIFAC derivative functions.
I will add missing bindings using the existing C ABI and fixture replay patterns, without changing core results.
I will update Fortran documentation and regenerate only its language gap list.
I will run focused Fortran and coverage checks; the factory runs the full gate.
The new replay test fails to compile against the base because all eight bindings are absent; I added matching C ABI declarations and am building the C library for the focused Fortran run.
The coverage generator now removes exactly the eight requested names. The C library built offline; focused Fortran replay and input-error tests are next, followed by the page checker.
The first fpm run compiled every test, but the shared library path was relative to the wrong directory. I corrected the run command; documentation passes check_pages.py, and workspace overflow tests now follow the C API saturation contract.
All 66 UNIFAC reference rows pass (11 for each numeric binding), with zero derivative-test failures. Language parity Rust tests (4), page checks, C export checks and language coverage checks pass; I am waiting for the remaining existing fpm replay tests.
The base comparison confirms exactly eight Fortran gaps removed and none added, with every other language gap file unchanged. The patch has no whitespace errors and is limited to Fortran bindings/tests/docs, its generated gap list, changelog and required notes.
Finished: the complete fpm test suite exits 0 (66 UNIFAC derivative rows, 70 existing derivative rows per precision, 2651/2643 replay rows and uncertain calls; zero failures). Focused language/page/export checks and all four language-parity Rust tests pass; the full gate is deferred to the factory as required.
