//! Scalar lanes. Call the scalar function to preserve its operation order.
use super::BatchError;
use crate::{Error, Float};

/// The four batch operations that have a SIMD kernel.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Op {
    MargulesLn,
    MargulesGibbs,
    VanLaarLn,
    VanLaarGibbs,
}

#[cfg(feature = "simd")]
use crate::simd::{active as simd_active, fast4};

#[cfg(not(feature = "simd"))]
const fn simd_active() -> bool {
    false
}

#[cfg(not(feature = "simd"))]
fn fast4(_: Op, _: [f64; 4], _: [f64; 4], _: [f64; 4]) -> Option<[[f64; 4]; 2]> {
    None
}

pub(super) fn run<T: Float, R: Copy>(
    a12: &[T],
    a21: &[T],
    x1: &[T],
    out: &mut [Result<R, Error>],
    scalar: fn(T, T, T) -> Result<R, Error>,
    op: Op,
    wrap: fn([f64; 2]) -> Result<R, Error>,
) -> Result<(), BatchError> {
    let expected = a12.len();
    for (name, actual) in [("a21", a21.len()), ("x1", x1.len()), ("out", out.len())] {
        if actual != expected {
            return Err(BatchError {
                name,
                expected,
                actual,
            });
        }
    }
    let use_simd = simd_active();
    let groups = a12
        .chunks(4)
        .zip(a21.chunks(4))
        .zip(x1.chunks(4))
        .zip(out.chunks_mut(4));
    for (((ga, gb), gx), gl) in groups {
        if use_simd {
            if let (Ok(pa), Ok(pb), Ok(px)) = (
                <[T; 4]>::try_from(ga),
                <[T; 4]>::try_from(gb),
                <[T; 4]>::try_from(gx),
            ) {
                if let Some([p, q]) =
                    fast4(op, pa.map(T::to_f64), pb.map(T::to_f64), px.map(T::to_f64))
                {
                    for ((lane, &u), &v) in gl.iter_mut().zip(&p).zip(&q) {
                        *lane = wrap([u, v]);
                    }
                    continue;
                }
            }
        }
        for (((&av, &bv), &xv), lane) in ga.iter().zip(gb).zip(gx).zip(gl.iter_mut()) {
            *lane = scalar(av, bv, xv);
        }
    }
    Ok(())
}
