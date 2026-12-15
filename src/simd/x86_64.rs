//! AVX2 kernels: 4 lanes of `f64`, the operations of the scalar code in the same order.
//! No fused multiply-add is used. Only `avx2` is enabled, so none can be formed.
use super::Op;
use core::arch::x86_64::{
    __m256d, _mm256_add_pd, _mm256_div_pd, _mm256_loadu_pd, _mm256_mul_pd, _mm256_set1_pd,
    _mm256_storeu_pd, _mm256_sub_pd,
};

/// Compute four lanes. The caller has checked that the processor has AVX2.
pub(super) fn compute(op: Op, a: [f64; 4], b: [f64; 4], x: [f64; 4]) -> [[f64; 4]; 2] {
    // SAFETY: the only caller, `fast4`, runs this after `is_x86_feature_detected!("avx2")`.
    unsafe { kernel(op, &a, &b, &x) }
}

#[target_feature(enable = "avx2")]
unsafe fn load(v: &[f64; 4]) -> __m256d {
    // SAFETY: `v` is valid for 4 reads of `f64`; the load needs no alignment.
    unsafe { _mm256_loadu_pd(v.as_ptr()) }
}

#[target_feature(enable = "avx2")]
unsafe fn store(v: __m256d) -> [f64; 4] {
    let mut out = [0.0; 4];
    // SAFETY: `out` is valid for 4 writes of `f64`; the store needs no alignment.
    unsafe { _mm256_storeu_pd(out.as_mut_ptr(), v) };
    out
}

#[target_feature(enable = "avx2")]
unsafe fn kernel(op: Op, a: &[f64; 4], b: &[f64; 4], x: &[f64; 4]) -> [[f64; 4]; 2] {
    // SAFETY: the function has the avx2 feature; the reference is valid.
    let a12 = unsafe { load(a) };
    // SAFETY: as above.
    let a21 = unsafe { load(b) };
    // SAFETY: as above.
    let x1 = unsafe { load(x) };
    let one = _mm256_set1_pd(1.0);
    let two = _mm256_set1_pd(2.0);
    let x2 = _mm256_sub_pd(one, x1);
    let r = match op {
        Op::MargulesLn => {
            let p = _mm256_mul_pd(
                _mm256_mul_pd(x2, x2),
                _mm256_add_pd(
                    a12,
                    _mm256_mul_pd(_mm256_mul_pd(two, _mm256_sub_pd(a21, a12)), x1),
                ),
            );
            let q = _mm256_mul_pd(
                _mm256_mul_pd(x1, x1),
                _mm256_add_pd(
                    a21,
                    _mm256_mul_pd(_mm256_mul_pd(two, _mm256_sub_pd(a12, a21)), x2),
                ),
            );
            [p, q]
        }
        Op::MargulesGibbs => {
            let s = _mm256_add_pd(_mm256_mul_pd(a21, x1), _mm256_mul_pd(a12, x2));
            [_mm256_mul_pd(_mm256_mul_pd(x1, x2), s), a12]
        }
        Op::VanLaarLn | Op::VanLaarGibbs => {
            let d = _mm256_add_pd(_mm256_mul_pd(a12, x1), _mm256_mul_pd(a21, x2));
            if matches!(op, Op::VanLaarGibbs) {
                let n = _mm256_mul_pd(_mm256_mul_pd(a12, a21), _mm256_mul_pd(x1, x2));
                [_mm256_div_pd(n, d), a12]
            } else {
                let u = _mm256_div_pd(_mm256_mul_pd(a21, x2), d);
                let w = _mm256_div_pd(_mm256_mul_pd(a12, x1), d);
                [
                    _mm256_mul_pd(a12, _mm256_mul_pd(u, u)),
                    _mm256_mul_pd(a21, _mm256_mul_pd(w, w)),
                ]
            }
        }
    };
    // SAFETY: the function has the avx2 feature.
    let first = unsafe { store(r[0]) };
    // SAFETY: as above.
    let second = unsafe { store(r[1]) };
    [first, second]
}
