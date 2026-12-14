//! Scalar lanes. Call the scalar function to preserve its operation order.
use super::BatchError;
use crate::Error;

pub(super) fn run<T: Copy, R: Copy>(
    a12: &[T],
    a21: &[T],
    x1: &[T],
    out: &mut [Result<R, Error>],
    scalar: fn(T, T, T) -> Result<R, Error>,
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
        for (((&av, &bv), &xv), lane) in a.iter().zip(b).zip(x).zip(lanes.iter_mut()) {
            *lane = scalar(av, bv, xv);
        }
        for (slot, lane) in output.iter_mut().zip(lanes) {
            *slot = lane;
        }
    }
    Ok(())
}
