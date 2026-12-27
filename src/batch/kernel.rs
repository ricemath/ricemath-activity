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
use crate::simd::fast4;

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
    for (((a, b), x), output) in a12
        .chunks(64)
        .zip(a21.chunks(64))
        .zip(x1.chunks(64))
        .zip(out.chunks_mut(64))
    {
        let mut lanes = [Err(Error::NotConverged { steps: 0 }); 64];
        let groups = a
            .chunks(4)
            .zip(b.chunks(4))
            .zip(x.chunks(4))
            .zip(lanes.chunks_mut(4));
        for (((ga, gb), gx), gl) in groups {
            let fast = match (
                <[T; 4]>::try_from(ga),
                <[T; 4]>::try_from(gb),
                <[T; 4]>::try_from(gx),
            ) {
                (Ok(pa), Ok(pb), Ok(px)) => {
                    fast4(op, pa.map(T::to_f64), pb.map(T::to_f64), px.map(T::to_f64))
                }
                _ => None,
            };
            if let Some([p, q]) = fast {
                for ((lane, &u), &v) in gl.iter_mut().zip(&p).zip(&q) {
                    *lane = wrap([u, v]);
                }
                continue;
            }
            for (((&av, &bv), &xv), lane) in ga.iter().zip(gb).zip(gx).zip(gl.iter_mut()) {
                *lane = scalar(av, bv, xv);
            }
        }
        for (slot, lane) in output.iter_mut().zip(lanes) {
            *slot = lane;
        }
    }
    Ok(())
}
