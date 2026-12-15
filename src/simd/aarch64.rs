//! NEON kernels: 2 lanes of `f64` per vector, two vectors per call. Each lane does the
//! operations of the scalar code in the same order. Only `vmulq` and `vaddq` are used,
//! never a fused multiply-add. NEON is always present on ARM64.
use super::Op;
use core::arch::aarch64::{
    float64x2_t, vaddq_f64, vdivq_f64, vdupq_n_f64, vld1q_f64, vmulq_f64, vst1q_f64, vsubq_f64,
};

/// Compute four lanes as two halves of two lanes.
pub(super) fn compute(op: Op, a: [f64; 4], b: [f64; 4], x: [f64; 4]) -> [[f64; 4]; 2] {
    let [a0, a1, a2, a3] = a;
    let [b0, b1, b2, b3] = b;
    let [x0, x1, x2, x3] = x;
    let [[p0, p1], [q0, q1]] = half(op, [a0, a1], [b0, b1], [x0, x1]);
    let [[p2, p3], [q2, q3]] = half(op, [a2, a3], [b2, b3], [x2, x3]);
    [[p0, p1, p2, p3], [q0, q1, q2, q3]]
}

fn load(v: &[f64; 2]) -> float64x2_t {
    // SAFETY: `v` is valid for 2 reads of `f64`; the load needs no alignment.
    unsafe { vld1q_f64(v.as_ptr()) }
}

fn store(v: float64x2_t) -> [f64; 2] {
    let mut out = [0.0; 2];
    // SAFETY: `out` is valid for 2 writes of `f64`; the store needs no alignment.
    unsafe { vst1q_f64(out.as_mut_ptr(), v) };
    out
}

fn half(op: Op, a: [f64; 2], b: [f64; 2], x: [f64; 2]) -> [[f64; 2]; 2] {
    let (a12, a21, x1) = (load(&a), load(&b), load(&x));
    // SAFETY: the function needs only NEON, which ARM64 always has.
    let r = unsafe { arith(op, a12, a21, x1) };
    [store(r[0]), store(r[1])]
}

#[target_feature(enable = "neon")]
unsafe fn arith(op: Op, a12: float64x2_t, a21: float64x2_t, x1: float64x2_t) -> [float64x2_t; 2] {
    let one = vdupq_n_f64(1.0);
    let two = vdupq_n_f64(2.0);
    let x2 = vsubq_f64(one, x1);
    match op {
        Op::MargulesLn => {
            let p = vmulq_f64(
                vmulq_f64(x2, x2),
                vaddq_f64(a12, vmulq_f64(vmulq_f64(two, vsubq_f64(a21, a12)), x1)),
            );
            let q = vmulq_f64(
                vmulq_f64(x1, x1),
                vaddq_f64(a21, vmulq_f64(vmulq_f64(two, vsubq_f64(a12, a21)), x2)),
            );
            [p, q]
        }
        Op::MargulesGibbs => {
            let s = vaddq_f64(vmulq_f64(a21, x1), vmulq_f64(a12, x2));
            [vmulq_f64(vmulq_f64(x1, x2), s), a12]
        }
        Op::VanLaarLn | Op::VanLaarGibbs => {
            let d = vaddq_f64(vmulq_f64(a12, x1), vmulq_f64(a21, x2));
            if matches!(op, Op::VanLaarGibbs) {
                let n = vmulq_f64(vmulq_f64(a12, a21), vmulq_f64(x1, x2));
                [vdivq_f64(n, d), a12]
            } else {
                let u = vdivq_f64(vmulq_f64(a21, x2), d);
                let w = vdivq_f64(vmulq_f64(a12, x1), d);
                [
                    vmulq_f64(a12, vmulq_f64(u, u)),
                    vmulq_f64(a21, vmulq_f64(w, w)),
                ]
            }
        }
    }
}
