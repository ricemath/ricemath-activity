Not caught before this row: 4; killed by this row: 0; listed as equivalent: 4.

# Mutants of `src/binary.rs` and `src/unifac.rs` (row 6)

These are the same four mutations as in [row 4](4-binary-unifac.md) and [row 5](5-binary-unifac.md).
No test can kill them, because each one gives the same result as the real code for every input
that the function accepts.

| Location | Mutation | Why equivalent |
|---|---|---|
| `src/binary.rs:188`, `van_laar_ln_gamma` | `a12 == 0.0 && a21 == 0.0` → `a12 == 0.0 \|\| a21 == 0.0` | `inputs(a12, a21, x1, true)` (`src/binary.rs:65` to `72`) returns `InvalidInput` named `a21` for every pair with exactly one zero, so the two conditions always have the same value when the branch runs. |
| `src/binary.rs:230`, `van_laar_gibbs_excess` | `&&` → `\|\|` in the same zero-parameter branch | The same `inputs(..., true)` check at `src/binary.rs:65` runs first and rejects every pair with exactly one zero. |
| `src/binary.rs:304`, `van_laar_ln_gamma_dx` | `&&` → `\|\|` in the same zero-parameter branch | The same `inputs(..., true)` check at `src/binary.rs:65` runs first and rejects every pair with exactly one zero. |
| `src/unifac.rs:149`, `residual`, mixture group amounts | `acc += (xj / s) * nu` → `acc -= (xj / s) * nu` | `group_sums` (`src/unifac.rs:97` to `103`) divides each `q * amount` by `den`, the sum of the same products, so negating every amount negates the numerator and the denominator exactly and gives the same group fractions. |

## Notes on the UNIFAC entry

- Negation is exact in IEEE arithmetic and round-to-nearest is symmetric in sign, so the reversed
  sum and `den` are the exact negations of the real ones, and each quotient has the same bits.
- A subgroup with zero amount gets fraction `-0.0` instead of `+0.0`. `d` and `group_gamma` only
  add products of that fraction to sums that start at `+0.0`, so the sign of the zero does not
  reach the output.

## How this was checked

The `cargo mutants` command of the row needed an approval that this run did not have, so the
fallback of the row was used. The four mutations were applied by hand to the source together (they
are in four independent functions), `cargo test --offline` ran the whole suite, and both files were
restored with `git checkout`. All tests passed, including the new tests, so all four mutations
survive.

`tests/mutants_6_binary_unifac.rs` adds checks of the code facts above that rows 4 and 5 do not
cover:

- Given `f64` inputs where one parameter is zero (either sign) and the other is subnormal (either
  sign), when the three van Laar functions run, then each returns `InvalidInput` named `a21`.
- Given two equal same-sign subnormal parameters, when `x1` is a pure endpoint, then `ln gamma`
  of the dilute component equals its parameter bit for bit and `gE` is zero.
- Given two UNIFAC components with the same groups in the same counts, when UNIFAC runs at four
  compositions (one not normalized, one a pure endpoint), then each `ln gamma` and `gE` are zero
  within `1e-14`.
- Given two UNIFAC components with a single shared group type, when UNIFAC runs at 300 K and at
  400 K, then the results have the same bits (the residual part is zero).

No defect in the source was found, and no line of `src/` was changed.
