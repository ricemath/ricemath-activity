//! Batches of independent binary mixtures, with scalar operation order.
//!
//! All four slices must have the same length. Empty batches are valid.
//! Each output is the scalar result for that lane, including its error.
//! Bad lanes do not stop other lanes. No heap allocation is used.
//! Formulas and validation routes are those of `spec/binary.yaml`;
//! `tests/batch.rs` replays O/S fixtures and checks scalar equivalence (P).

pub(crate) mod kernel;
use crate::error::value;
use crate::{Error, Float, binary};
use core::fmt;
use kernel::Op;

/// A slice length mismatch. No output is written on this error.
///
/// Lengths are checked in signature order, using `a12.len()` as the lane count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BatchError {
    /// The first slice whose length differs from the lane count.
    pub name: &'static str,
    /// The required number of lanes.
    pub expected: usize,
    /// The supplied number of lanes.
    pub actual: usize,
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} length: expected {}, got {}",
            self.name, self.expected, self.actual
        )
    }
}
impl core::error::Error for BatchError {}

/// Return the active batch kernel name.
/// Tells you which code path the batch functions use: `avx2`, `neon` or `scalar`.
///
/// # Usage
/// Use this to identify the kernel used by the batch functions.
/// # Examples
/// ```
/// assert!(matches!(ricemath_activity::batch::batch_kernel(), "scalar" | "avx2" | "neon"));
/// ```
/// # See also
/// [`margules_ln_gamma_batch`].
///
/// # How it fits
///
/// It reports the kernel of the batch functions, for example [`margules_ln_gamma_batch`].
/// `force_scalar_kernel` changes it. Background:
/// [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data) kernels.
///
/// # References
///
/// Method: `docs/methods/batch.md#batch_kernel`. Complete.
#[must_use]
#[cfg(not(feature = "simd"))]
pub const fn batch_kernel() -> &'static str {
    "scalar"
}

/// Return the active batch kernel name: `"avx2"`, `"neon"` or `"scalar"`.
/// Tells you which code path the batch functions use: `avx2`, `neon` or `scalar`.
///
/// # Usage
/// Use this to identify the kernel used by the batch functions.
/// # Examples
/// ```
/// assert!(matches!(ricemath_activity::batch::batch_kernel(), "scalar" | "avx2" | "neon"));
/// ```
/// # See also
/// [`margules_ln_gamma_batch`].
///
/// # How it fits
///
/// It reports the kernel of the batch functions, for example [`margules_ln_gamma_batch`].
/// `force_scalar_kernel` changes it. Background:
/// [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data) kernels.
///
/// # References
///
/// Method: `docs/methods/batch.md#batch_kernel`. Complete.
#[must_use]
#[cfg(feature = "simd")]
pub fn batch_kernel() -> &'static str {
    crate::simd::name()
}

/// Force the scalar kernel on (`true`) or release it (`false`). A test hook.
/// Switches the batch functions to the plain scalar code. You need it only to test or to compare
/// results.
///
/// # Usage
/// Call this to compare the scalar kernel with the SIMD kernel.
/// # Examples
/// ```
/// ricemath_activity::batch::force_scalar_kernel(true);
/// assert_eq!(ricemath_activity::batch::batch_kernel(), "scalar");
/// ricemath_activity::batch::force_scalar_kernel(false);
/// ```
/// # See also
/// [`batch_kernel`].
///
/// # How it fits
///
/// It changes the kernel that [`batch_kernel`] reports for the batch functions, for example
/// [`margules_ln_gamma_batch`]. Background:
/// [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data) kernels.
///
/// # References
///
/// Method: `docs/methods/batch.md#force_scalar_kernel`. Complete.
#[cfg(feature = "simd")]
pub fn force_scalar_kernel(on: bool) {
    crate::simd::FORCE_SCALAR.store(on, core::sync::atomic::Ordering::Relaxed);
}

/// Evaluate [`binary::margules_ln_gamma`] for independent lanes.
/// Does the same calculation as [`margules_ln_gamma`](crate::margules_ln_gamma) for many mixtures
/// in one call. It can use a SIMD kernel (`avx2` or `neon`).
///
/// # Usage
/// Supply dimensionless parameters and mole fractions in `[0, 1]`, one per lane.
/// `out` receives each scalar result or error. All slices have equal lengths.
/// Work is split into chunks of at most 64 lanes on the stack.
/// # Errors
/// Returns [`BatchError`] for a length mismatch, before writing any output.
/// Scalar input and range errors are stored in the affected output lane.
/// # Examples
/// ```
/// use ricemath_activity::batch::margules_ln_gamma_batch;
/// let mut out = [Ok([0.25, 0.25])];
/// margules_ln_gamma_batch(&[1.0_f64], &[1.0], &[0.5], &mut out).unwrap();
/// assert_eq!(out, [Ok([0.25, 0.25])]);
/// ```
/// # See also
/// [`binary::margules_ln_gamma`] defines each lane's bits and errors.
///
/// # How it fits
///
/// Use it when you have many two-liquid mixtures; for one mixture call
/// [`margules_ln_gamma`](crate::margules_ln_gamma). [`batch_kernel`] tells you which kernel runs.
/// Background: [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data) kernels.
///
/// # References
///
/// Same method as `margules_ln_gamma`. Complete.
pub fn margules_ln_gamma_batch<T: Float>(
    a12: &[T],
    a21: &[T],
    x1: &[T],
    out: &mut [Result<[T; 2], Error>],
) -> Result<(), BatchError> {
    kernel::run(
        a12,
        a21,
        x1,
        out,
        binary::margules_ln_gamma,
        Op::MargulesLn,
        |[p, q]| Ok([value(p)?, value(q)?]),
    )
}

/// Evaluate [`binary::margules_gibbs_excess`] for independent lanes.
/// Does the same calculation as [`margules_gibbs_excess`](crate::margules_gibbs_excess) for many
/// mixtures in one call. It can use a SIMD kernel (`avx2` or `neon`).
///
/// # Usage
/// Supply dimensionless parameters and mole fractions in `[0, 1]`, one per lane.
/// `out` receives each scalar result or error. All slices have equal lengths.
/// Work is split into chunks of at most 64 lanes on the stack.
/// # Errors
/// Returns [`BatchError`] for a length mismatch, before writing any output.
/// Scalar input and range errors are stored in the affected output lane.
/// # Examples
/// ```
/// use ricemath_activity::batch::margules_gibbs_excess_batch;
/// let mut out = [Ok(0.25)];
/// margules_gibbs_excess_batch(&[1.0_f64], &[1.0], &[0.5], &mut out).unwrap();
/// assert_eq!(out, [Ok(0.25)]);
/// ```
/// # See also
/// [`binary::margules_gibbs_excess`] defines each lane's bits and errors.
///
/// # How it fits
///
/// Use it when you have many two-liquid mixtures; for one mixture call
/// [`margules_gibbs_excess`](crate::margules_gibbs_excess). [`batch_kernel`] tells you which kernel
/// runs. Background: [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data)
/// kernels.
///
/// # References
///
/// Same method as `margules_gibbs_excess`. Complete.
pub fn margules_gibbs_excess_batch<T: Float>(
    a12: &[T],
    a21: &[T],
    x1: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::run(
        a12,
        a21,
        x1,
        out,
        binary::margules_gibbs_excess,
        Op::MargulesGibbs,
        |[p, _]| value(p),
    )
}

/// Evaluate [`binary::van_laar_ln_gamma`] for independent lanes.
/// Does the same calculation as [`van_laar_ln_gamma`](crate::van_laar_ln_gamma) for many mixtures
/// in one call. It can use a SIMD kernel (`avx2` or `neon`).
///
/// # Usage
/// Supply dimensionless parameters and mole fractions in `[0, 1]`, one per lane.
/// `out` receives each scalar result or error. All slices have equal lengths.
/// Work is split into chunks of at most 64 lanes on the stack.
/// # Errors
/// Returns [`BatchError`] for a length mismatch, before writing any output.
/// Scalar input and range errors are stored in the affected output lane.
/// # Examples
/// ```
/// use ricemath_activity::batch::van_laar_ln_gamma_batch;
/// let mut out = [Ok([0.25, 0.25])];
/// van_laar_ln_gamma_batch(&[1.0_f64], &[1.0], &[0.5], &mut out).unwrap();
/// assert_eq!(out, [Ok([0.25, 0.25])]);
/// ```
/// # See also
/// [`binary::van_laar_ln_gamma`] defines each lane's bits and errors.
///
/// # How it fits
///
/// Use it when you have many two-liquid mixtures; for one mixture call
/// [`van_laar_ln_gamma`](crate::van_laar_ln_gamma). [`batch_kernel`] tells you which kernel runs.
/// Background: [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data) kernels.
///
/// # References
///
/// Same method as `van_laar_ln_gamma`. Complete.
pub fn van_laar_ln_gamma_batch<T: Float>(
    a12: &[T],
    a21: &[T],
    x1: &[T],
    out: &mut [Result<[T; 2], Error>],
) -> Result<(), BatchError> {
    kernel::run(
        a12,
        a21,
        x1,
        out,
        binary::van_laar_ln_gamma,
        Op::VanLaarLn,
        |[p, q]| Ok([value(p)?, value(q)?]),
    )
}

/// Evaluate [`binary::van_laar_gibbs_excess`] for independent lanes.
/// Does the same calculation as [`van_laar_gibbs_excess`](crate::van_laar_gibbs_excess) for many
/// mixtures in one call. It can use a SIMD kernel (`avx2` or `neon`).
///
/// # Usage
/// Supply dimensionless parameters and mole fractions in `[0, 1]`, one per lane.
/// `out` receives each scalar result or error. All slices have equal lengths.
/// Work is split into chunks of at most 64 lanes on the stack.
/// # Errors
/// Returns [`BatchError`] for a length mismatch, before writing any output.
/// Scalar input and range errors are stored in the affected output lane.
/// # Examples
/// ```
/// use ricemath_activity::batch::van_laar_gibbs_excess_batch;
/// let mut out = [Ok(0.25)];
/// van_laar_gibbs_excess_batch(&[1.0_f64], &[1.0], &[0.5], &mut out).unwrap();
/// assert_eq!(out, [Ok(0.25)]);
/// ```
/// # See also
/// [`binary::van_laar_gibbs_excess`] defines each lane's bits and errors.
///
/// # How it fits
///
/// Use it when you have many two-liquid mixtures; for one mixture call
/// [`van_laar_gibbs_excess`](crate::van_laar_gibbs_excess). [`batch_kernel`] tells you which kernel
/// runs. Background: [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data)
/// kernels.
///
/// # References
///
/// Same method as `van_laar_gibbs_excess`. Complete.
pub fn van_laar_gibbs_excess_batch<T: Float>(
    a12: &[T],
    a21: &[T],
    x1: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::run(
        a12,
        a21,
        x1,
        out,
        binary::van_laar_gibbs_excess,
        Op::VanLaarGibbs,
        |[p, _]| value(p),
    )
}

#[rustfmt::skip]
#[path = "generated/batch.rs"]
mod forms;
pub use forms::*;
