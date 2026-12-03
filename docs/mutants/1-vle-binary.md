Mutants not caught before this row: 13; killed by this row: 10 (by hand, cargo-mutants not run); listed as equivalent: 3.

| Location | Mutation | Reason |
|---|---|---|
| `src/binary.rs` `van_laar_ln_gamma`, `a12 == 0.0 && a21 == 0.0` | `&&` to `\|\|` | `inputs` with `van_laar = true` already rejects a pair with exactly one zero, so both operators agree on every input that reaches the check. |
| `src/binary.rs` `van_laar_gibbs_excess`, `a12 == 0.0 && a21 == 0.0` | `&&` to `\|\|` | Same: the sign rule in `inputs` rejects one-zero pairs before the check. |
| `src/unifac.rs` `sizes`, `r += nu * rk` | `+=` to `-=` | `r` is only used as the ratio `r / rs`, where `rs` is built from the same `r`, so both change sign and the ratio is bitwise equal. |
