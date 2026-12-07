Previously uncaught: 4; killed by this row: 0; equivalent: 4.

| Location | Mutation | Why equivalent |
|---|---|---|
| `src/binary.rs:188`, `van_laar_ln_gamma` | `&&` → `\|\|` in the zero-parameter branch | `inputs(..., true)` rejects every pair with exactly one zero before this branch, so both conditions agree for every reachable pair, including signed zeros. |
| `src/binary.rs:230`, `van_laar_gibbs_excess` | `&&` → `\|\|` in the zero-parameter branch | `inputs(..., true)` rejects every pair with exactly one zero before this branch, so both conditions agree for every reachable pair, including signed zeros. |
| `src/binary.rs:304`, `van_laar_ln_gamma_dx` | `&&` → `\|\|` in the zero-parameter branch | `inputs(..., true)` rejects every pair with exactly one zero before this branch, so both conditions agree for every reachable pair, including signed zeros. |
| `src/unifac.rs:149`, `residual`, mixture group amounts | `acc += (xj / s) * nu` → `acc -= (xj / s) * nu` | Negating every mixture group amount also negates the weighted denominator in `group_sums`, preserving the normalized group fractions and all subsequent residual results. |

The UNIFAC accumulator starts at zero and its terms are nonnegative, so
subtraction reverses each nonzero amount's sign without changing its magnitude
or summation order. The same sign reversal applies to the denominator sum.
An absent group's zero fraction may acquire a negative sign, but subsequent
sums start at positive zero and cannot retain that sign in their result.
Overflow and underflow preserve the same magnitudes and nonfinite outcomes.
The normalized amounts are not exposed separately through either public API;
the scratch group fractions are overwritten by the pure-component group step.

`tests/mutants_3_binary_unifac.rs` checks the facts supporting this analysis:

- Given signed zeros in either parameter position, when the three van Laar
  functions run at both endpoints and the midpoint for f32 and f64, then they
  return positive zero only for two zero parameters and reject exactly one zero.
- Given equal positive or negative nonzero parameters, when the three functions
  run at the midpoint, then they return the exact symmetric nonideal limits.
- Given identical UNIFAC components and an absent subgroup, when amounts range
  from subnormal to near-maximum finite values and include pure endpoints, then
  both public outputs have the exact ideal-limit positive-zero bits.

These are equivalence checks, not claims that the tests kill the four mutations.
No production defect was identified and no production source was changed.

Validation: cargo-mutants 27.1.0 checked the four listed sites against
`--lib --test=mutants_3_binary_unifac`: all four survived as expected, one
adjacent mutation was caught, and none timed out (five mutations total).
The command used two workers to respect the repository CPU limit.

The unrestricted 369-mutation sweep and the affected-suite continuation were
attempted but did not finish; every survivor reported during those attempts
is included in the table above. The focused five-mutation run completed.
Both standard and no_std Rust suites passed, including the three new tests
(each suite reported 0.00 seconds for this test file); formatting, Clippy,
and lint standard v1 passed.

The project gate reached the final XLL harness after passing the Rust, C,
Go, WebAssembly, Python, Perl, MATLAB and Office.js checks, but Wine could
not create its server directory under read-only `/run/user/1000`.
Writable workspace cache paths resolved an earlier staticcheck cache failure;
setting a writable `XDG_RUNTIME_DIR` did not resolve the Wine failure.
The gate therefore did not reach `GATE GREEN`; no gate or production source
was changed to bypass it.
