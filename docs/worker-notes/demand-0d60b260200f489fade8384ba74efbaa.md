plan: pyo3 features, keep.rs via gen_keep.py, ctypes fallback, sdist script, workflow jobs, gate, docs
step: Cargo/lib.rs/keep.rs/gen_keep done, building
step: _native.py module fallback + _header copy + tests; next test_threads_four, sdist script, workflow, gate, docs
step: sdist licence collision root vs python/LICENSE; investigating
step: python/LICENSE-* untracked (collide with root licence in sdist); testing wheel+sdist
step: root Cargo include += benches (sdist needs bench targets)
step: sdist script works (26s). next: workflow jobs, check-wheels-publish.mjs, gate step, docs
step: workflow + gate step written; verifying gate snippet, then docs
step: docs done; running python tests + cargo tests that read Cargo.toml/changelog
step: all done, tests pass; final summary
