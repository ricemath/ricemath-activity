# X65: excess enthalpy, temperature and composition derivatives

The Rust core now provides the signatures below, in addition to the existing NRTL,
UNIQUAC, regular and Flory-Huggins composition derivatives. New functions are module-qualified.
All are generic over Float (f32/f64), compute in f64, allocate nothing and support no_std.

## New Rust signatures

```rust
// ricemath_activity::derivatives_t
pub fn wilson_ln_gamma_dt<T: Float>( p: &Interaction<'_, T>, t: T, x: &[T], work: &mut [f64], out: &mut [T], ) -> Result<(), Error>;
pub fn wilson_excess_enthalpy<T: Float>( p: &Interaction<'_, T>, t: T, x: &[T], work: &mut [f64], ) -> Result<T, Error>;
pub fn nrtl_ln_gamma_dt<T: Float>( p: &Interaction<'_, T>, alpha: &[T], alpha_dt: &[T], t: T, x: &[T], work: &mut [f64], out: &mut [T], ) -> Result<(), Error>;
pub fn nrtl_excess_enthalpy<T: Float>( p: &Interaction<'_, T>, alpha: &[T], alpha_dt: &[T], t: T, x: &[T], work: &mut [f64], ) -> Result<T, Error>;
pub fn uniquac_ln_gamma_dt<T: Float>( r: &[T], q: &[T], p: &Interaction<'_, T>, t: T, x: &[T], work: &mut [f64], out: &mut [T], ) -> Result<(), Error>;
pub fn uniquac_excess_enthalpy<T: Float>( r: &[T], q: &[T], p: &Interaction<'_, T>, t: T, x: &[T], work: &mut [f64], ) -> Result<T, Error>;
// ricemath_activity::derivatives_n
pub fn wilson_ln_gamma_dn<T: Float>( p: &Interaction<'_, T>, t: T, x: &[T], work: &mut [f64], out: &mut [T], ) -> Result<(), Error>;
```

Temperature derivatives are in 1/K; molar excess enthalpy is in J/mol. The matrix is
D_ij = sum(x) d ln gamma_i/dN_j, dimensionless, row-major, matching nrtl_ln_gamma_dn.
Interaction uses its documented a+b/T+e ln T+f T form. NRTL alpha is supplied at T;
alpha_dt is its caller-supplied derivative in 1/K (n*n finite entries). UNIQUAC
structural r and q are held fixed. Scratch lengths: Wilson temperature/enthalpy 2*n,
NRTL temperature/enthalpy 4*n, UNIQUAC temperature/enthalpy 2*n, Wilson composition n.
Outputs have n entries for temperature derivatives, n*n for the matrix; enthalpy is scalar.
The signature parameter p is the existing checked Interaction type for each model.

## UNIFAC and Dortmund UNIFAC

The module `ricemath_activity::unifac_derivatives` adds six functions and two scratch-length
helpers for both group models. The temperature derivative of the combinatorial part is zero;
the residual part uses the group-step derivatives of the module doc. The matrix has the
convention above, `out[i*n+j] = sum(x) d ln gamma_i/dN_j`, row-major.
Scratch: temperature and enthalpy 7*g, matrix 6*g (g subgroups).

```rust
// ricemath_activity::unifac_derivatives
pub fn unifac_ln_gamma_dt<T: Float>(groups: &Groups<'_, T>, psi: &Interaction<'_, T>, t: T, x: &[T], work: &mut [f64], out: &mut [T]) -> Result<(), Error>;
pub fn unifac_excess_enthalpy<T: Float>(groups: &Groups<'_, T>, psi: &Interaction<'_, T>, t: T, x: &[T], work: &mut [f64]) -> Result<T, Error>;
pub fn unifac_ln_gamma_dn<T: Float>(groups: &Groups<'_, T>, psi: &Interaction<'_, T>, t: T, x: &[T], work: &mut [f64], out: &mut [T]) -> Result<(), Error>;
// and unifac_dortmund_ln_gamma_dt, unifac_dortmund_excess_enthalpy,
// unifac_dortmund_ln_gamma_dn with the same signatures.
```

Tests: tests/unifac_derivatives.rs replays 60-digit references from
tools/oracle/gen_unifac_derivatives.py (temperature: mpmath differentiation checked against
the Gibbs-energy derivative; amounts: 250-digit central difference), compares the enthalpy
with a numerical derivative of the Rust Gibbs energy, and checks Gibbs-Duhem, amount scaling
and the named input errors. The C, Java, MATLAB and other language bindings of these six
functions are not written; each needs its own row.

## Bindings

The seven functions above (not the UNIFAC ones) have C exports in double and float precision, Java methods,
and generated MATLAB/Octave wrappers.
C, Java and MATLAB/Octave tests read the independent derivative reference files in place and reject zero
temperature. The MATLAB generator follows the new header and allocates the required
scratch and scalar or vector output sizes. MATLAB examples also run on the MEX gateway.
Other language adapters and their reference
tests remain to be completed; existing exports are unchanged.

## Validation

Tests: tests/derivatives_t.rs and tests/derivatives_n.rs. Independent generated data:
tools/oracle/gen_derivatives.py, 50-digit activity derivatives and Gibbs-energy checks.
The original fixtures and oracle formulas are unchanged. Citations: analytic differentiation
of the crate module equations, read: none, locator: missing. No fitted constants are added.

Go now provides all 13 functions above and both UNIFAC scratch helpers.
`go/derivatives_test.go` reads the three independent reference files in place,
checks both float types at the Rust tolerances, and rejects zero temperature.
Ada, WebAssembly/JavaScript and the Excel add-in still need these native-port
and wrapper additions, reference tests and checked user examples.

The Excel XLL now provides the Wilson, NRTL and UNIQUAC functions `*_ln_gamma_dt`
and `*_excess_enthalpy`, and `wilson_ln_gamma_dn`, as `ACTIVITY.*` functions that call
the C library. `excel-xll/tests/derivatives.h` compares them with `tests/data/derivatives_t.tsv`
and `tests/data/derivatives_n.tsv` and checks that zero temperature gives #NUM!.
The XLL has no UNIFAC derivative functions and no uncertainty functions: they are not in this row.
The harness run under wine was not done in the session that wrote this note.
Ada and WebAssembly/JavaScript still need their additions.

## Languages that have the functions

Rust, C, Go, Java, MATLAB/Octave, Excel, Python, Perl and R have the seven functions now.
