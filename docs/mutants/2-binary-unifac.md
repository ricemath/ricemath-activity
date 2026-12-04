Previously uncaught: 8; killed by this row: 4; equivalent: 4.

The locations below identify the original mutation sites by function and expression;
line numbers can move as tests are added.

| Location | Mutation | Why equivalent |
|---|---|---|
| `src/binary.rs`, `van_laar_ln_gamma`, zero-parameter branch | `a12 == 0.0 && a21 == 0.0` → `a12 == 0.0 \|\| a21 == 0.0` | `inputs(..., true)` rejects every pair with exactly one zero, so the conditions agree for every input that reaches t <<cut 12 chars by kit>>
| `src/binary.rs`, `van_laar_gibbs_excess`, zero-parameter branch | `a12 == 0.0 && a21 == 0.0` → `a12 == 0.0 \|\| a21 == 0.0` | `inputs(..., true)` rejects every pair with exactly one zero, so the conditions agree for every input that reach <<cut 16 chars by kit>>
| `src/binary.rs`, `van_laar_ln_gamma_dx`, zero-parameter branch | `a12 == 0.0 && a21 == 0.0` → `a12 == 0.0 \|\| a21 == 0.0` | `inputs(..., true)` rejects every pair with exactly one zero, so the conditions agree for every input that reache <<cut 15 chars by kit>>
| `src/unifac.rs`, `residual`, mixture group amounts | `acc += (xj / s) * nu` → `acc -= (xj / s) * nu` | All group amounts and their weighted denominator change sign together, leaving every normalized `Theta` and thus the residual unchanged <<cut 3 chars by kit>>

| Killed location | Mutation | Regression test |
|---|---|---|
| `src/nrtl.rs`, `nrtl_ln_gamma_dn`, scratch length | `NRTL_DN_WORK * n` → `NRTL_DN_WORK / n` | `tests/mutants_2_binary_unifac.rs`: `nrtl_derivative_checks_the_scratch_boundary` rejects three scratch entries for two components and accepts exactly four. |
| `src/unifac.rs`, `residual`, mixture group amounts | `xj / s` → `xj * s` | `tests/mutants_2_binary_unifac.rs`: `unifac_large_amounts_preserve_the_identical_component_limit` uses finite amounts whose unnormalized product overflows. |
| `src/unifac.rs`, `sizes`, volume sum | `r += nu * rk` → `r -= nu * rk` | `src/unifac.rs`: `subgroup_sizes_are_positive_and_additive` checks the private helper's exact sum of whole subgroup volumes. |
| `src/vle.rs`, `dew_pressure`, pressure convergence | `tol * p_new` → `tol / p_new` | `tests/mutants_2_binary_unifac.rs`: `dew_pressure_requires_relative_pressure_convergence` requires two evaluations when the first pressure change exceeds <<cut 26 chars by kit>>

The size-sum mutation cancels in the public original-UNIFAC volume ratios;
the private helper test checks its documented positive size result directly.
All new expected values follow exact arithmetic, the identical-component limit,
or the documented convergence tolerance; no fixture values were added.

KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed -47 bytes)

Validation: cargo-mutants 27.1.0 checked all eight listed mutations against
`--lib --test=mutants_2_binary_unifac`: four were caught and the four documented
equivalents survived, with no timeouts. The same run caught the additional NRTL
scratch-length `*` to `+` mutation using the one-component boundary case.
The full 574-mutation sweep was attempted, then resumed by module with `--iterate`
and the affected Rust suites; it did not finish within the session time limit.
The earlier NRTL sweep used a copy predating the one-component enhancement;
its sole survivor (`*` to `+`) was caught by the final targeted run.
The complete project gate passed with its final line `GATE GREEN`.
