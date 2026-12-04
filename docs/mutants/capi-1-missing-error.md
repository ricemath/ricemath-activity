Mutants not caught before this row: 5; killed by this row: 5 (new tests; the `-=` timeout mutant is also killed); listed as equivalent: 0.

| Location | Mutation | Test that kills it |
|---|---|---|
| `capi/src/lib.rs` `rm_activity_error_kind` | body replaced with `1` | `kind_masks_low_byte` checks codes 0, 4, 5, 3, 255 and 256. |
| `capi/src/lib.rs` `<RmActivityUniquac<T> as Missing>::missing` | body replaced with `None` | `uniquac_null_r_or_q_is_reported` expects code 260 with field `r` or `q`. |
| `capi/src/lib.rs` same function, `null && len != 0` | `!=` to `==` | The same test passes a null pointer with length zero and expects no null-pointer error. |
| `capi/src/lib.rs` `<RmActivityRegular<T> as Missing>::missing` | body replaced with `None` | `regular_null_v_or_delta_is_reported` expects code 260 with field `v` or `delta`. |
| `capi/src/lib.rs` same function, `null && len != 0` | `!=` to `==` | The same test passes a null pointer with length zero and expects no null-pointer error. |

## Timeout

`copy_text`, `end -= 1` to `end /= 1`: the loop `while !text.is_char_boundary(end)` has no limit once `end` stops
changing, because `end /= 1` keeps the same value. With real code `end` falls by one until a boundary, and
index 0 is always a boundary, so it stops. The changed line can therefore loop with no limit when the text has
a multibyte character across the cut. The test `copied_text_cuts_at_char_boundary` reaches this path and
would hang under the mutant (a kill by timeout). No code was changed in this row.
