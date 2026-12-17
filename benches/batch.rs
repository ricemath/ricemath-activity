//! Benchmark of the batch functions: scalar loop, scalar kernel, SIMD kernel.
//!
//! Run: `RUSTFLAGS="-C target-cpu=native" cargo bench --features simd --bench batch`
//! Output: one markdown table row per function and size, in ns per element.
use core::hint::black_box;
use ricemath_activity::batch::{
    BatchError, batch_kernel, margules_gibbs_excess_batch, margules_ln_gamma_batch,
    van_laar_gibbs_excess_batch, van_laar_ln_gamma_batch,
};
use ricemath_activity::{Error, binary};
use std::io::Write;
use std::time::Instant;

type Pair = Result<[f64; 2], Error>;
type One = Result<f64, Error>;

/// Median of five timings, in ns per element.
fn time(n: usize, mut f: impl FnMut()) -> f64 {
    let reps = (2_000_000 / n).max(1);
    let mut runs = [0.0_f64; 5];
    for r in &mut runs {
        let t = Instant::now();
        for _ in 0..reps {
            f();
        }
        *r = t.elapsed().as_secs_f64() * 1e9
            / f64::from(u32::try_from(reps * n).unwrap_or(u32::MAX));
    }
    runs.sort_by(f64::total_cmp);
    runs.get(2).copied().unwrap_or(f64::NAN)
}

fn set_scalar(on: bool) {
    #[cfg(feature = "simd")]
    ricemath_activity::batch::force_scalar_kernel(on);
    #[cfg(not(feature = "simd"))]
    let _ = on;
}

type Batch<R> = fn(&[f64], &[f64], &[f64], &mut [R]) -> Result<(), BatchError>;

fn row<R: Clone>(
    name: &str,
    n: usize,
    zero: R,
    scalar: impl Fn(f64, f64, f64) -> R,
    batch: Batch<R>,
) {
    let a: Vec<f64> = (0..n)
        .map(|i| 0.5 + f64::from(u32::try_from(i % 7).unwrap_or(0)) * 0.25)
        .collect();
    let b: Vec<f64> = (0..n)
        .map(|i| 0.75 + f64::from(u32::try_from(i % 5).unwrap_or(0)) * 0.25)
        .collect();
    let x: Vec<f64> = (0..n)
        .map(|i| f64::from(u32::try_from(i % 99 + 1).unwrap_or(1)) / 100.0)
        .collect();
    let mut out = vec![zero; n];
    let loop_ns = time(n, || {
        for (((o, &p), &q), &r) in out.iter_mut().zip(&a).zip(&b).zip(&x) {
            *o = scalar(black_box(p), black_box(q), black_box(r));
        }
        black_box(&out);
    });
    set_scalar(true);
    let kernel_ns = time(n, || {
        let _ = batch(black_box(&a), black_box(&b), black_box(&x), &mut out);
        black_box(&out);
    });
    set_scalar(false);
    let simd_ns = time(n, || {
        let _ = batch(black_box(&a), black_box(&b), black_box(&x), &mut out);
        black_box(&out);
    });
    let mut so = std::io::stdout().lock();
    let _ = writeln!(
        so,
        "| {name} | {n} | {loop_ns:.2} | {kernel_ns:.2} | {simd_ns:.2} |"
    );
}

fn main() {
    let mut so = std::io::stdout().lock();
    let _ = writeln!(so, "kernel: {}", batch_kernel());
    let _ = writeln!(
        so,
        "| Function | Elements | Scalar loop (ns/element) | Batch, scalar kernel (ns/element) | Batch, SIMD kernel (ns/element) |"
    );
    let _ = writeln!(so, "|---|---|---|---|---|");
    drop(so);
    for n in [64, 1_000, 100_000] {
        let p: Pair = Ok([0.0; 2]);
        let o: One = Ok(0.0);
        row(
            "margules_ln_gamma",
            n,
            p,
            binary::margules_ln_gamma,
            margules_ln_gamma_batch,
        );
        row(
            "margules_gibbs_excess",
            n,
            o,
            binary::margules_gibbs_excess,
            margules_gibbs_excess_batch,
        );
        row(
            "van_laar_ln_gamma",
            n,
            p,
            binary::van_laar_ln_gamma,
            van_laar_ln_gamma_batch,
        );
        row(
            "van_laar_gibbs_excess",
            n,
            o,
            binary::van_laar_gibbs_excess,
            van_laar_gibbs_excess_batch,
        );
    }
}
