Not caught before this row: 4; killed by this row: 0; listed as equivalent: 4.

# Mutants of `src/binary.rs` and `src/unifac.rs` (row 4)

| Location | Mutation | Why equivalent |
|---|---|---|
| `src/binary.rs:188`, `van_laar_ln_gamma` | `a12 == 0.0 && a21 == 0.0` → `a12 == 0.0 \|\| a21 == 0.0` | `inputs(a12, a21, x1, true)` (`src/binary.rs:65`) returns `InvalidInput` named `a21` for every pair with exactly one zero, so the branch only sees pairs where both conditions have the same value. |
| `src/binary.rs:230`, `van_laar_gibbs_excess` | `&&` → `\|\|` in the same zero-parameter branch | The same `inputs(..., true)` check at `src/binary.rs:65` runs first and rejects every pair with exactly one zero. |
| `src/binary.rs:304`, `van_laar_ln_gamma_dx` | `&&` → `\|\|` in the same zero-parameter branch | The same `inputs(..., true)` check at `src/binary.rs:65` runs first and rejects every pair with exactly one zero. |
| `src/unifac.rs:149`, `residual`, mixture group amounts | `acc += (xj / s) * nu` → `acc -= (xj / s) * nu` | `group_sums` (`src/unifac.rs:96` to `102`) divides each `q * amount` by `den`, the sum of the same products, so negating every amount negates numerator and denominator exactly and gives the same group fractions. |

## Detail for the UNIFAC entry

- `x` and `nu` are nonnegative (checked by `composition` and by `Groups::new`), so every term is
  nonnegative. IEEE round-to-nearest is symmetric in sign, so `0.0 - a - b - ...` is the exact
  negation of `0.0 + a + b + ...`, and `den` is the exact negation too.
- An absent group gets amount `+0.0` with both operators (`0.0 - 0.0 == +0.0`), and its fraction
  becomes `-0.0` instead of `+0.0`. Every later sum that uses it starts at `+0.0` and adds a
  product with it, so the sign of that zero does not reach `d`, `mix` or the output.
- The pure-component calls of `group_sums` in the same function use `+=` on `nu` only and
  overwrite `theta` and `d`; the mixture fractions are not exposed by any public function.

## How this was checked

`cargo mutants` needs an approval that this run did not have, so the fallback of the row was used:
each mutation was applied by hand to the source, `cargo test --offline` ran the whole suite, and the
file was restored with `git checkout`. The three `binary.rs` mutations were applied together (they are
in three independent functions) and the UNIFAC mutation alone. All tests passed in both runs, so all
four mutations survive the new tests as well.

`tests/mutants_4_binary_unifac.rs` checks the code facts named in the table:

- Given exactly one zero parameter (either sign of zero) and the other at the smallest normal or
  the largest finite value, when the three van Laar functions run, then each returns
  `InvalidInput` named `a21`.
- Given the smallest normal same-sign parameters, when `x1` is a pure endpoint, then
  `ln gamma` of the dilute component equals its parameter and `gE` is zero.
- Given two zero parameters with any signs, when the three functions run, then each result is
  positive zero.
- Given a two-component, three-subgroup UNIFAC mixture, when the mole amounts are scaled by powers
  of two from `2^-900` to `2^900`, then both public results keep their bits: a common factor on all
  group amounts cancels, which is the fact that makes the sign reversal equivalent.

No defect in the source was found, and no line of `src/` was changed.
