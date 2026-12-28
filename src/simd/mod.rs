//! SIMD kernels of the batch functions. The scalar kernels are the reference.
use crate::batch::kernel::Op;

#[cfg(target_arch = "x86_64")]
mod x86_64;

#[cfg(target_arch = "aarch64")]
mod aarch64;

/// Set to force the scalar kernel (test hook).
pub(crate) static FORCE_SCALAR: core::sync::atomic::AtomicBool =
    core::sync::atomic::AtomicBool::new(false);

/// The name of the active kernel.
pub(crate) fn name() -> &'static str {
    if !active() {
        "scalar"
    } else if cfg!(target_arch = "aarch64") {
        "neon"
    } else {
        "avx2"
    }
}

#[cfg(all(target_arch = "x86_64", feature = "std"))]
pub(crate) fn active() -> bool {
    !FORCE_SCALAR.load(core::sync::atomic::Ordering::Relaxed)
        && std::is_x86_feature_detected!("avx2")
}

#[cfg(target_arch = "aarch64")]
pub(crate) fn active() -> bool {
    !FORCE_SCALAR.load(core::sync::atomic::Ordering::Relaxed)
}

#[cfg(not(any(target_arch = "aarch64", all(target_arch = "x86_64", feature = "std"))))]
pub(crate) fn active() -> bool {
    false
}

/// Compute four lanes in `f64`, or return `None` when the scalar kernel must run.
///
/// Only lanes that pass the scalar input checks are accepted: finite parameters,
/// `x1` in `[0, 1]`, and for van Laar nonzero parameters of the same sign.
pub(crate) fn fast4(op: Op, a: [f64; 4], b: [f64; 4], x: [f64; 4]) -> Option<[[f64; 4]; 2]> {
    let van_laar = matches!(op, Op::VanLaarLn | Op::VanLaarGibbs);
    let ok = |i: usize| {
        let (p, q, v) = (a.get(i)?, b.get(i)?, x.get(i)?);
        let base = p.is_finite() && q.is_finite() && (0.0..=1.0).contains(v);
        let sign = !van_laar || (*p > 0.0 && *q > 0.0) || (*p < 0.0 && *q < 0.0);
        Some(base && sign)
    };
    if !(0..4).all(|i| ok(i) == Some(true)) {
        return None;
    }
    #[cfg(target_arch = "x86_64")]
    {
        Some(x86_64::compute(op, a, b, x))
    }
    #[cfg(target_arch = "aarch64")]
    {
        Some(aarch64::compute(op, a, b, x))
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        None
    }
}
