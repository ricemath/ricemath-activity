Plan: read ada/ folder conventions and the 4 UNIFAC functions; add Ada wrappers and tests; update docs/ada.md and functions.md; run focused tests only.
- ran check_pages: exit 0. now building Ada lib + AUnit tests
- removed stray ada/unifac_tests.ali (build artifact); gnatformat check passes
- ran cargo test ada_unifac_coverage: 3 passed. AUnit not installed here, Ada test run not possible. Finishing.
