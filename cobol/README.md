# COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-activity/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-activity/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-activity/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-activity/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-activity/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-activity/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-activity/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-activity/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-activity/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-activity/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-activity/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-activity/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-activity/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-activity/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-activity/blob/main/cobol/README.md)

The plain calls of the C library do not change. This page also shows the optional calls for numbers with an uncertainty.

Copy books are in `cobol/copy/`. Build and run the tests with `cobol/run-tests.sh` after `cargo build --release -p ricemath-activity-capi`. The f32 functions, `bubble_pressure` and `dew_pressure` are not called from COBOL.

## Numbers with an uncertainty

This section is optional. A program that does not use it does not change.

`cobol/copy/RMUNCERT.cpy` has one group `<FUNCTION>-U` for each function that takes real numbers, for example `MARGULES-LN-GAMMA-U`. Fill `U-VALUE` and `U-STD-DEV` (one measured number for each real input, in the order of the plain function) and `U-INTS` (charges and counts, exact), then call the C function with the ending `_propagate`. `cobol/copy/RMUNCALL.cpy` shows each call, and `cobol/tests/uncertain.cob` is the example program. Both are made by `tools/uncertain/gen_cobol_uncertain.py`.

```cobol
      *> plain call
           CALL "rm_activity_margules_ln_gamma" USING
              BY VALUE A12 BY VALUE A21 BY VALUE X1
              BY REFERENCE OUT BY REFERENCE RM-DETAIL RETURNING RC
      *> uncertain call: values, std_devs, no correlation (NULL)
           CALL "rm_activity_margules_ln_gamma_propagate" USING
              BY REFERENCE U-VALUE OF MARGULES-LN-GAMMA-U (1)
              BY REFERENCE U-STD-DEV OF MARGULES-LN-GAMMA-U (1)
              BY VALUE RMU-NULL
              BY REFERENCE U-OUT-VALUE OF MARGULES-LN-GAMMA-U (1)
              BY REFERENCE U-OUT-STD-DEV OF MARGULES-LN-GAMMA-U (1)
              BY REFERENCE U-OUT-NOTE OF MARGULES-LN-GAMMA-U (1)
              BY REFERENCE U-GRAD OF MARGULES-LN-GAMMA-U (1)
              BY REFERENCE RM-DETAIL RETURNING RC
```

How to read the note: `U-OUT-NOTE (k)` is 0, or kind + 256 * (input position + 1). Kind 1 is `near_limit`: an input is within 2 standard deviations of its limit; the result is complete and the status is 0. Kind 2 is `unavailable`: value and std_dev of that output are NaN. A call with `CALL "rm_activity_note_text" USING BY VALUE note RETURNING pointer` gives the text. A std_dev that is negative, infinite or NaN gives status 7 (plus 256 * position). The example program tests the note and the error.

Plain calls do not change.
