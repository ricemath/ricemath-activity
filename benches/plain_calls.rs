//! Benchmark of single calls: time per call of the 3 most used scalar functions.
//!
//! Run: `cargo bench --bench plain_calls`
//! Output: one line per function, in ns per call (median of five timings).
use core::hint::black_box;
use ricemath_activity::{margules_gibbs_excess, margules_ln_gamma, van_laar_ln_gamma};
use std::io::Write;
use std::time::Instant;

const CALLS: u32 = 2_000_000;

/// Median of five timings, in ns per call. The input changes a little in each call, so the
/// compiler cannot hoist the call out of the loop.
fn time(mut f: impl FnMut(f64) -> f64) -> f64 {
    let mut runs = [0.0_f64; 5];
    for r in &mut runs {
        let t = Instant::now();
        let mut acc = 0.0;
        for k in 0..CALLS {
            acc += f(0.2 + 1e-7 * f64::from(k));
        }
        black_box(acc);
        *r = t.elapsed().as_secs_f64() * 1e9 / f64::from(CALLS);
    }
    runs.sort_by(f64::total_cmp);
    runs.get(2).copied().unwrap_or(f64::NAN)
}

fn main() {
    let mut out = std::io::stdout().lock();
    let rows: [(&str, f64); 3] = [
        (
            "margules_ln_gamma",
            time(|x| {
                let r = margules_ln_gamma(black_box(0.8), black_box(1.2), black_box(x));
                r.map_or(0.0, |v| v[0] + v[1])
            }),
        ),
        (
            "margules_gibbs_excess",
            time(|x| {
                margules_gibbs_excess(black_box(0.8), black_box(1.2), black_box(x)).unwrap_or(0.0)
            }),
        ),
        (
            "van_laar_ln_gamma",
            time(|x| {
                let r = van_laar_ln_gamma(black_box(0.8), black_box(1.2), black_box(x));
                r.map_or(0.0, |v| v[0] + v[1])
            }),
        ),
    ];
    for (name, ns) in rows {
        let _ = writeln!(out, "{name}: {ns:.2} ns/call");
    }
}
