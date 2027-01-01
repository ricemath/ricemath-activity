# Exact numbers in the Rust source

An exact number has no measurement in it: an integer, a fraction of two integers in a formula (1/2, 4/405), a number that a
standard defines, a mathematical constant (pi, ln 10). It is rounded to the float type one time only.

## The rule

- a. A fraction is two integers and one division in the float type (`1.0 / 3.0`), never `0.3333333333333333`.
- b. Combine exact factors before the rounding: (2/3) * (9/4) is the one fraction 3/2.
- c. Fewest roundings: for 1/q divide by the integer (`x / 3.0`); else multiply by one constant.
- d. An integer exponent is a product or `powi`; 1/2 is `sqrt`, 1/3 is `cbrt`; another fixed p/q is `pow` with the one constant.
- e. A mathematical constant comes from `core::f64::consts` (or `f32`), or it is one constant with 17 significant digits and its
  exact formula in a comment. A number that a standard defines has all its digits.
- f. A power of ten is `1eN` with N of 0 or more; never a negative power of ten: divide (`x / 1e7`).
- g. A measured, fitted or chosen number is not exact: it is written as the source prints it, with the mark `cited`.

## The check

`tools/check_exact_numbers.py` reads the code of each file of `tools/exact_scope.txt` up to a line `#[cfg(test)]`. It ignores
comments, strings, raw strings and character literals. A decimal literal passes when its value is an integer or has a power of
two as its denominator, or when it has a mark in a `//` comment that starts with the mark:

- `cited: <source>` on its line, or lines between `// cited-begin: <source>` and `// cited-end`: rule g.
- `exact-ok: <reason>` on its line: a tolerance or a limit of an algorithm, never a number of a formula.
- Lines between `// exact-ok-begin: <reason>` and `// exact-ok-end`: a table of constants of rule e; the reason gives the
  formula or the generator.

A mark with no text stops the check. `python3 -I tools/check_exact_numbers.py --self-test` tests the check on text in memory.
The gate runs both in `tools/gate.d/15-exact-numbers.sh`.

## The scope

The scope has 22 files: each hand-written `src/**/*.rs` file that the check passes. Files in a folder `generated` are not in it.
These 4 files are not in the scope; they have 7 refused literals in all (for a later task, which must not change a result bit
or a public name):

| File | Refused literals |
| --- | --- |
| src/electrolyte.rs | 2 |
| src/uncertain_core.rs | 2 |
| src/uncertain_electrolyte.rs | 2 |
| src/lib.rs | 1 |

A task that adds a source file with new functions adds its path to `tools/exact_scope.txt`.
