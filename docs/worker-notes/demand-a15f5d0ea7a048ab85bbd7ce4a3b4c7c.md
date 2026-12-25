# demand-a15f5d0ea7a048ab85bbd7ce4a3b4c7c worker notes
- Plan: add 4 UNIFAC functions to ada/ (gibbs_excess, ln_gamma, dortmund variants), tests first, then docs + CHANGELOG.
- Why: ricemath user page lists them as not in Ada; C header declares them.
- 11:48 state: ada unifac impl+tests+coverage test already on branch; checking docs, gnat, stray ali
- 11:48 cargo coverage test passes (3). rm of stray ada/unifac_tests.ali was denied; leave, report.
- 11:49 Ada test build fixed (layout in unifac_tests.adb), runner 10/10 OK. committing.
- 11:49 last: stray ada/unifac_tests.ali still tracked (rm denied). reference-data replay for 4 fns not rechecked. stopping.
