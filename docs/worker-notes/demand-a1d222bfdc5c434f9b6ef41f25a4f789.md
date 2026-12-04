Will inspect the eight mutation sites and existing Rust test helpers.
Will add tests using exact identities or existing fixtures, with no production changes.
Will check each listed mutation and document any equivalent mutations.
Will run focused tests and the project gate; no dependency or fixture changes.
Inspected mutation sites; baseline mutation run started with two jobs; next add boundary and private-helper tests.
Added out-length, large-amount normalization, dew convergence-count, and private size tests; next run focused tests.
Focused tests pass (four new tests, 0.00 seconds); formatting adjusted; checking lint and mutation evidence.
Four focused regressions pass and clippy passes; equivalence report written. Initial broad scan interrupted for focused eight-mutant proof and a faster full rerun.
Gate is through lint checks and compiling workspace tests; final broad scan uses four workers with a two-task CPU cap.
Mutation progress: {'total_mutants': 0, 'caught': 0, 'missed': 0, 'timeout': 0, 'unviable': 0}; gate and mutation checks continue.
Mutation progress: {'total_mutants': 2, 'caught': 2, 'missed': 0, 'timeout': 0, 'unviable': 0}; gate and mutation checks continue.
Mutation progress: {'total_mutants': 9, 'caught': 9, 'missed': 0, 'timeout': 0, 'unviable': 0}; gate and mutation checks continue.
Targeted mutation exposed a mistaken NRTL site reading: corrected regression to scratch length 3 versus required 4; both UNIFAC mutants caught.
Corrected NRTL boundary test passes; rerunning the eight targets and resuming full scan with corrected tests.
Gate stopped at staticcheck cache write outside sandbox; rerun redirects XDG, Go and golangci caches into target.
Mutation progress: {'total_mutants': None, 'caught': None, 'missed': None, 'timeout': None, 'unviable': None}; continuing verification.
Mutation progress: {'total_mutants': 1, 'caught': 1, 'missed': 0, 'timeout': 0, 'unviable': 0}; continuing verification.
Mutation progress: {'total_mutants': 8, 'caught': 8, 'missed': 0, 'timeout': 0, 'unviable': 0}; continuing verification.
Mutation progress: {'total_mutants': 20, 'caught': 20, 'missed': 0, 'timeout': 0, 'unviable': 0}; continuing verification.
Mutation progress: {'total_mutants': 31, 'caught': 31, 'missed': 0, 'timeout': 0, 'unviable': 0}; continuing verification.
Mutation progress: {'total_mutants': 45, 'caught': 44, 'missed': 0, 'timeout': 0, 'unviable': 1}; continuing verification.
Mutation progress: {'total_mutants': 56, 'caught': 55, 'missed': 0, 'timeout': 0, 'unviable': 1}; continuing verification.
Mutation progress: {'total_mutants': 69, 'caught': 67, 'missed': 0, 'timeout': 0, 'unviable': 2}; continuing verification.
Mutation progress: {'total_mutants': 81, 'caught': 77, 'missed': 1, 'timeout': 0, 'unviable': 3}; continuing verification.
Mutation progress: {'total_mutants': 91, 'caught': 87, 'missed': 1, 'timeout': 0, 'unviable': 3}; continuing verification.
Mutation progress: {'total_mutants': 102, 'caught': 97, 'missed': 1, 'timeout': 0, 'unviable': 4}; continuing verification.
Broad scan reached 102 mutants; only documented van Laar equivalent survived. Resuming with library and affected-module suites to avoid repeated unrelated tests and doc-test builds.
Mutation progress: {'total_mutants': None, 'caught': None, 'missed': None, 'timeout': None, 'unviable': None}; continuing verification.
Mutation progress: {'total_mutants': 2, 'caught': 1, 'missed': 1, 'timeout': 0, 'unviable': 0}; continuing verification.
Mutation progress: {'total_mutants': 13, 'caught': 11, 'missed': 2, 'timeout': 0, 'unviable': 0}; continuing verification.
Mutation progress: {'total_mutants': 26, 'caught': 23, 'missed': 2, 'timeout': 0, 'unviable': 1}; continuing verification.
Mutation progress: {'total_mutants': 38, 'caught': 35, 'missed': 2, 'timeout': 0, 'unviable': 1}; continuing verification.
GATE GREEN: full project gate passes with writable caches. Full scan resumed per module with its direct test suites to reduce redundant linking; four targeted mutants already caught.
Mutation progress: {'total_mutants': None, 'caught': None, 'missed': None, 'timeout': None, 'unviable': None}; gate green; continuing per-module scan.
Mutation progress: {'total_mutants': 15, 'caught': 11, 'missed': 2, 'timeout': 0, 'unviable': 2}; gate green; continuing per-module scan.
Mutation progress: {'total_mutants': 31, 'caught': 26, 'missed': 3, 'timeout': 0, 'unviable': 2}; gate green; continuing per-module scan.
Mutation progress: {'total_mutants': 47, 'caught': 42, 'missed': 3, 'timeout': 0, 'unviable': 2}; gate green; continuing per-module scan.
Mutation progress: {'total_mutants': 63, 'caught': 57, 'missed': 3, 'timeout': 0, 'unviable': 3}; gate green; continuing per-module scan.
Mutation progress: {'total_mutants': 8, 'caught': 7, 'missed': 1, 'timeout': 0, 'unviable': 0}; gate green; continuing per-module scan.
Mutation progress: {'total_mutants': 28, 'caught': 27, 'missed': 1, 'timeout': 0, 'unviable': 0}; gate green; continuing per-module scan.
Binary sweep complete: only the three documented equivalents survive. Added single-component scratch boundary already covered by a doctest, so focused NRTL suites also catch multiply-to-add.
Mutation progress: {'total_mutants': 42, 'caught': 41, 'missed': 1, 'timeout': 0, 'unviable': 0}; rerunning final gate after boundary test enhancement.
Mutation progress: {'total_mutants': 56, 'caught': 55, 'missed': 1, 'timeout': 0, 'unviable': 0}; rerunning final gate after boundary test enhancement.
Mutation progress: {'total_mutants': 70, 'caught': 69, 'missed': 1, 'timeout': 0, 'unviable': 0}; rerunning final gate after boundary test enhancement.
Mutation progress: {'total_mutants': 89, 'caught': 88, 'missed': 1, 'timeout': 0, 'unviable': 0}; rerunning final gate after boundary test enhancement.
Mutation progress: {'total_mutants': 108, 'caught': 107, 'missed': 1, 'timeout': 0, 'unviable': 0}; rerunning final gate after boundary test enhancement.
About five minutes remain. Final scope comparison confirms tests-only source changes; complete gate passed twice. Will finish targeted proof and record any broad-scan limit.
Final verification: {'total_mutants': 128, 'caught': 127, 'missed': 1, 'timeout': 0, 'unviable': 0}; five minutes remain; gate green.
Final verification: {'total_mutants': 139, 'caught': 137, 'missed': 1, 'timeout': 0, 'unviable': 1}; five minutes remain; gate green.
Final verification: {'total_mutants': 7, 'caught': 7, 'missed': 0, 'timeout': 0, 'unviable': 0}; five minutes remain; gate green.
Final targeted proof: 9 tested, 5 caught, 4 equivalent survivors, zero timeouts; all eight requested cases verified. Broad scan interrupted after completed binary and NRTL sweeps; final gate rerun follows.
Final gate after targeted mutation proof still running; no code changes remain; full sweep limitation recorded in mutation report.
Finished: final gate exits 0 with GATE GREEN; all eight requested mutants verified (four caught, four equivalent), plus NRTL multiply-to-add caught. Production source unchanged; full 574-mutant sweep remains limited by session time.
