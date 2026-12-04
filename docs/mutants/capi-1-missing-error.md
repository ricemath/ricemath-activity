Mutants not caught before this row: 5; killed by this row: 5; listed as equivalent: 0.

| Location | Mutation | Test that kills it |
|---|---|---|
| `capi/src/lib.rs` `rm_activity_error_kind` | body replaced with `1` | `kind_masks_low_byte` checks all seven kinds plus high-byte, unknown-kind and negative codes. |
| `capi/src/lib.rs` `<RmActivityUniquac<T> as Missing>::missing` | body replaced with `None` | `uniquac_null_r_or_q_is_reported` expects code 260 with field `r` or `q`. |
| `capi/src/lib.rs` same function, `null && len != 0` | `!=` to `==` | The same test passes a null pointer with length zero and expects no null-pointer error. |
| `capi/src/lib.rs` `<RmActivityRegular<T> as Missing>::missing` | body replaced with `None` | `regular_null_v_or_delta_is_reported` expects code 260 with field `v` or `delta`. |
| `capi/src/lib.rs` same function, `null && len != 0` | `!=` to `==` | The same test passes a null pointer with length zero and expects no null-pointer error. |

## Timeout

`copy_text`, `end -= 1` to `end /= 1`: the loop `while !text.is_char_boundary(end)` has no limit once `end` stops
changing, because `end /= 1` keeps the same value. With real code `end` falls by one until a boundary, and
index 0 is always a boundary, so it stops. The changed line can therefore loop with no limit when the text has
a multibyte character across the cut. The test `copied_text_cuts_at_char_boundary` reaches this path and
times out under the mutant; it is reported separately from the five killed survivors. No production code was changed in this row.

## Observable checks

`capi/tests/mutants_1_missing_error.rs` also checks all seven exact kind names and the
unknown-kind fallback through the exported helpers. The null-field tests check code 260,
field order, the fixed null-pointer reason, zero numeric fields and set bits, final nuls,
and preservation of scalar output bits. Nonzero sentinels in every detail field ensure
these assertions prove the caller's old numeric values and text terminators are overwritten.
Null fields with length zero instead return code
257 with the field and reason from the corresponding core Rust call. Text-copy tests
cover the exact 31-byte field and 127-byte reason capacities and one-byte overflow,
plus truncation inside a multibyte character.

## Validation

Both full runs with cargo-mutants 27.1.0 tested 66 mutations: 63 caught, two unviable,
one timeout and no MISSED results. The timeout is the `copy_text` mutation described
above; cargo-mutants exits 3 because of it. All five originally listed survivors are
caught. The focused suite contains seven passing tests and completes in under one second.

`XDG_CACHE_HOME=/tmp/activity-capi-check-cache nice -n 10 tools/gate.sh` exits 0
and ends with `GATE GREEN`. The cache override avoids a read-only default Go
staticcheck cache; the gate itself is unchanged.
