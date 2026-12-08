Not caught before this row: 4; killed by this row: 0; listed as equivalent: 4.

# Mutants of `src/binary.rs` and `src/unifac.rs` (row 5)

These are the same four mutations as in [row 4](4-binary-unifac.md). No test can kill them, because
each one gives the same result as the real code for every input that the function accepts.

| Location | Mutation | Why equivalent |
|---|---|---|
| `src/binary.rs:188`, `van_laar_ln_gamma` | `a12 == 0.0 && a21 == 0.0` → `a12 == 0.0 \|\| a21 == 0.0` | `inputs(a12, a21, x1, true)` (`src/binary.rs:65` to `72`) returns `InvalidInput` named `a21` for every pair with exactly one zero, so the two comparisons always have the same value when the branch runs. |
| `src/binary.rs:230`, `van_laar_gibbs_excess` | `&&` → `\|\|` in the same zero-parameter branch | The same `inputs(..., true)` check at `src/binary.rs:65` runs first and rejects every pair with exactly one zero. |
| `src/binary.rs:304`, `van_laar_ln_gamma_dx` | `&&` → `\|\|` in the same zero-parameter branch | The same `inputs(..., true)` check at `src/binary.rs:65` runs first and rejects every pair with exactly one zero. |
| `src/unifac.rs:149`, `residual`, mixture group amounts | `acc += (xj / s) * nu` → `acc -= (xj / s) * nu` | `group_sums` (`src/unifac.rs:97` to `102`) divides each `q * amount` by `den`, the sum of the same products, so negating every amount negates the numerator and the denominator exactly and gives the same group fractions. |

## Notes on the UNIFAC entry

- Negation is exact in IEEE arithmetic and round-to-nearest is symmetric in sign, so the reversed
  sum and `den` are the exact negations of the real ones, and each quotient has the same bits.
- A subgroup with zero amount gets fraction `-0.0` instead of `+0.0`. `d` and `group_gamma` only add
  products of that fraction to sums that start at `+0.0`, so the sign of the zero does not reach
  the output.

## How this was checked

`cargo mutants` needed an approval that this run did not have, so the fallback of the row was used.
Each mutation was applied by hand to the source, `cargo test --offline` ran the whole suite, and the
file was restored with `git checkout`. The three `binary.rs` mutations were applied together (they
are in three independent functions) and the UNIFAC mutation alone. All tests passed in both runs,
including the new tests, so all four mutations survive.

`tests/mutants_5_binary_unifac.rs` adds checks of the code facts above that row 4 does not cover:

- Given `f32` inputs with exactly one zero parameter (either sign of zero), when the three van Laar
  functions run, then each returns `InvalidInput` named `a21`.
- Given `f32` parameters that are both zero with any sign, when the three functions run, then each
  result is positive zero.
- Given same-sign `f32` parameters, when `x1` is a pure endpoint, then `ln gamma` of the dilute
  component equals its parameter and `gE` is zero.
- Given a UNIFAC mixture where one component has mole fraction zero (so one subgroup has zero
  amount), when the mole amount of the other is scaled from `2^-600` to `2^600`, then
  `ln gamma` of the present component is positive zero and `gE` is zero.

No defect in the source was found, and no line of `src/` was changed.
