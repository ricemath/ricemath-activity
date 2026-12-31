# C library

See the [C API guide](https://github.com/ricemath/ricemath-activity/blob/main/docs/c-api.md) for the API and error details.

## Number types

The plain functions take and return `double`. The `_f32` forms take and return
`float`; model fields and arrays use the same type. Scratch storage follows the
existing declaration (usually `double`). Both forms compute in double precision.

The `_ratio` forms take `rm_ratio { int64_t num; int64_t den; }` for each real
input. Exact forms return a reduced `rm_ratio`, with a positive denominator.
An exact result whose numerator or denominator does not fit `int64_t` is an error.
Other ratio forms return `double` (or two doubles), after rounding each ratio once.
A zero denominator is an error. An integral ratio that double cannot represent
exactly is refused, including 9007199254740993.

The `_i64` forms take `int64_t` and return the same type as `_ratio`. Use these
when passing integers: C silently converts `int64_t` to `double`, even above 2^53,
where it can lose digits. An `int32_t` fits `_i64` without loss. Rounded forms
refuse an integer that double cannot hold exactly; exact forms retain it.

For example, with writable outputs and a null detail pointer:

```c
float single;
rm_ratio exact;
double rounded;
rm_activity_margules_gibbs_excess_f32(1, 1, 0.5f, &single, NULL); /* 0.25 */
rm_activity_margules_gibbs_excess_ratio((rm_ratio){1, 1}, (rm_ratio){1, 1},
                                     (rm_ratio){1, 2}, &exact, NULL); /* {1, 4} */
rm_activity_van_laar_gibbs_excess_i64(1, 1, 0, &rounded, NULL); /* 0 */
printf("%.2f %lld/%lld %.0f\n", (double)single,
       (long long)exact.num, (long long)exact.den, rounded);
```

```text
0.25 1/4 0
```

The forms of functions with caller arrays, model structures or callbacks are kept
only where the existing C binding can carry them without extra library storage.
The [named omissions](https://github.com/ricemath/ricemath-activity/blob/main/docs/c-number-form-omissions.md)
state the reason for each function without an additional form. The index entry `-`
means that form is unavailable. Lengths remain `size_t`; error codes remain `int32_t`.
