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

## Left out, with the reason

UNIFAC and Dortmund UNIFAC each still need ln_gamma_dt, excess_enthalpy and
ln_gamma_dn. Their subgroup mixture and pure-component derivatives require a separate
analytic kernel and independent group-model reference tests. They are deferred at a
whole-function boundary to keep this change within its 1500-added-line budget and session
limit. A continuation should implement all six, using the same amount-matrix convention,
50-digit independent numerical temperature/composition differentiation, Gibbs-Duhem checks,
invalid-input tests, f32 rounding, no_std and caller-owned scratch. No parameter tables.

## Bindings

All seven functions now have C exports in double and float precision, Java methods,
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
