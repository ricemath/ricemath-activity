Mutants not caught before this row: 4; killed by this row: 0; listed as equivalent: 4.

| Location | Mutation | Why it is equal |
|---|---|---|
| src/binary.rs line 188 (van_laar_ln_gamma), col 19 | `&&` to `||` | `inputs` with `van_laar = true` rejects a pair where exactly one of a12, a21 is zero, so the guard only sees both zero or both nonzero, and `&&` and `||` give the same answer. |
| src/binary.rs line 230 (van_laar_gibbs_excess), col 19 | `&&` to `||` | The same check in `inputs` leaves only both-zero or both-nonzero pairs, so the two operators always agree. |
| src/binary.rs line 304 (van_laar_ln_gamma_dx), col 19 | `&&` to `||` | The same check in `inputs` leaves only both-zero or both-nonzero pairs, so the two operators always agree. |
| src/unifac.rs line 149 (residual), col 21 | `+=` to `-=` | The closure result is only used in `group_sums`, where theta is `q*amounts(k)/den` and `den` is the sum of `q*amounts(k)`; negating every amount negates numerator and denominator exactly in IEEE arithmetic, so theta has the same bits. |
