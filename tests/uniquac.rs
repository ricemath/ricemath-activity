//! Tests of the UNIQUAC model: the replay of every fixture row with route O, and the route P
//! properties of `spec/uniquac.yaml`.

mod common;

use common::{Case, conv};
use ricemath_activity::uniquac::{UNIQUAC_WORK, uniquac_gibbs_excess, uniquac_ln_gamma};
use ricemath_activity::{Error, Float, Interaction};

/// The tables `a`, `b`, `e`, `f` of a case in the type `T`.
fn tables<T: Float>(c: &Case) -> [Vec<T>; 4] {
    ["a", "b", "e", "f"].map(|name| conv::<T>(&c.get(name)))
}

/// The length of the slice `name` of an error row, else `default`.
fn len_or(c: &Case, name: &str, default: usize) -> usize {
    c.get::<usize>(name).first().copied().unwrap_or(default)
}

fn ln_gamma<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let n = c.get::<usize>("n")[0];
    let [a, b, e, f] = tables::<T>(c);
    let r = conv::<T>(&c.get("r"));
    let q = conv::<T>(&c.get("q"));
    let tau = Interaction::new(n, &a, &b, &e, &f)?;
    let mut work = vec![0.0; len_or(c, "work", UNIQUAC_WORK * n)];
    let mut out = vec![T::from_f64(0.0); len_or(c, "out", n)];
    uniquac_ln_gamma(&r, &q, &tau, t, x, &mut work, &mut out)?;
    Ok(out)
}

fn gibbs<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let n = c.get::<usize>("n")[0];
    let [a, b, e, f] = tables::<T>(c);
    let r = conv::<T>(&c.get("r"));
    let q = conv::<T>(&c.get("q"));
    let tau = Interaction::new(n, &a, &b, &e, &f)?;
    Ok(vec![uniquac_gibbs_excess(&r, &q, &tau, t, x)?])
}

#[test]
fn replay_ln_gamma() {
    let f64_counts = common::replay::<f64, _>("uniquac_ln_gamma", ln_gamma).counts();
    let f32_counts = common::replay::<f32, _>("uniquac_ln_gamma", ln_gamma).counts();
    assert_eq!((f64_counts, f32_counts), ((269, 23), (269, 23)));
}

#[test]
fn replay_gibbs_excess() {
    let f64_counts = common::replay::<f64, _>("uniquac_gibbs_excess", gibbs).counts();
    let f32_counts = common::replay::<f32, _>("uniquac_gibbs_excess", gibbs).counts();
    assert_eq!((f64_counts, f32_counts), ((129, 21), (129, 21)));
}

const A: [f64; 9] = [0.0, 0.2, -0.1, 0.3, 0.0, 0.05, -0.4, 0.1, 0.0];
const B: [f64; 9] = [0.0, -200.0, 100.0, -50.0, 0.0, -300.0, 150.0, -80.0, 0.0];
const R: [f64; 3] = [1.2, 1.5, 1.8];
const Q: [f64; 3] = [1.1, 1.3, 1.6];

fn ternary(x: &[f64]) -> ([f64; 3], f64) {
    let tau = Interaction::new(3, &A, &B, &[], &[]).unwrap();
    let (mut work, mut out) = ([0.0; 3], [0.0; 3]);
    uniquac_ln_gamma(&R, &Q, &tau, 330.0, x, &mut work, &mut out).unwrap();
    (out, uniquac_gibbs_excess(&R, &Q, &tau, 330.0, x).unwrap())
}

/// Route P: `sum_i x_i ln gamma_i = gE / (R t)` for three ternary compositions.
#[test]
fn gibbs_is_the_mean_of_ln_gamma() {
    for x in [[0.2, 0.3, 0.5], [0.6, 0.0, 0.4], [0.01, 0.98, 0.01]] {
        let (lg, g) = ternary(&x);
        let mean: f64 = x.iter().zip(lg).map(|(a, b)| a * b).sum();
        assert!((mean - g).abs() <= 1e-14, "{x:?}");
    }
}

/// Route P: the Gibbs-Duhem sum by central differences (step `1e-6`) is below `1e-8`.
#[test]
fn gibbs_duhem() {
    let h = 1e-6;
    for x0 in [0.1, 0.4, 0.7] {
        let x = [x0, 0.6 - x0 / 2.0, 0.4 - x0 / 2.0];
        let (up, _) = ternary(&[x[0] + h, x[1] - h / 2.0, x[2] - h / 2.0]);
        let (down, _) = ternary(&[x[0] - h, x[1] + h / 2.0, x[2] + h / 2.0]);
        let sum: f64 = (0..3).map(|i| x[i] * (up[i] - down[i]) / (2.0 * h)).sum();
        assert!(sum.abs() < 1e-8, "{x:?}: {sum:e}");
    }
}

/// Route P: the amounts `x` and `2 x` give the same bits.
#[test]
fn amounts_scale() {
    let (lg, g) = ternary(&[0.2, 0.3, 0.5]);
    let (lg2, g2) = ternary(&[0.4, 0.6, 1.0]);
    assert_eq!(lg.map(f64::to_bits), lg2.map(f64::to_bits));
    assert_eq!(g.to_bits(), g2.to_bits());
}

/// Route P: equal `r`, equal `q` and `ln tau = 0` (`tau = 1`) give 0.
#[test]
fn ideal_limit() {
    let tau = Interaction::<f64>::new(3, &[], &[], &[], &[]).unwrap();
    let (r, q) = ([1.4, 1.4, 1.4], [1.1, 1.1, 1.1]);
    let (mut work, mut out) = ([0.0; 3], [1.0; 3]);
    uniquac_ln_gamma(&r, &q, &tau, 300.0, &[0.2, 0.3, 0.5], &mut work, &mut out).unwrap();
    assert!(out.iter().all(|v| v.abs() < 1e-15), "{out:?}");
    let g = uniquac_gibbs_excess(&r, &q, &tau, 300.0, &[0.2, 0.3, 0.5]).unwrap();
    assert!(g.abs() < 1e-15);
}

/// Route P: the f32 result is the f64 result rounded (design point G2).
#[test]
fn f32_is_the_rounded_f64() {
    let a32: Vec<f32> = A.iter().map(|&v| <f32 as Float>::from_f64(v)).collect();
    let b32: Vec<f32> = B.iter().map(|&v| <f32 as Float>::from_f64(v)).collect();
    let r32: Vec<f32> = R.iter().map(|&v| <f32 as Float>::from_f64(v)).collect();
    let q32: Vec<f32> = Q.iter().map(|&v| <f32 as Float>::from_f64(v)).collect();
    let a64: Vec<f64> = a32.iter().map(|&v| f64::from(v)).collect();
    let b64: Vec<f64> = b32.iter().map(|&v| f64::from(v)).collect();
    let r64: Vec<f64> = r32.iter().map(|&v| f64::from(v)).collect();
    let q64: Vec<f64> = q32.iter().map(|&v| f64::from(v)).collect();
    let t32 = Interaction::new(3, &a32, &b32, &[], &[]).unwrap();
    let t64 = Interaction::new(3, &a64, &b64, &[], &[]).unwrap();
    let x32 = [0.25_f32, 0.25, 0.5];
    let x64 = [0.25_f64, 0.25, 0.5];
    let (mut w, mut o32, mut o64) = ([0.0; 3], [0.0_f32; 3], [0.0_f64; 3]);
    uniquac_ln_gamma(&r32, &q32, &t32, 330.0_f32, &x32, &mut w, &mut o32).unwrap();
    uniquac_ln_gamma(&r64, &q64, &t64, 330.0_f64, &x64, &mut w, &mut o64).unwrap();
    for (a, b) in o32.iter().zip(o64) {
        assert_eq!(a.to_bits(), <f32 as Float>::from_f64(b).to_bits());
    }
    let g32 = uniquac_gibbs_excess(&r32, &q32, &t32, 330.0_f32, &x32).unwrap();
    let g64 = uniquac_gibbs_excess(&r64, &q64, &t64, 330.0_f64, &x64).unwrap();
    assert_eq!(g32.to_bits(), <f32 as Float>::from_f64(g64).to_bits());
}

/// The input checks, in the order of the module doc (`r`, `q`, `t`, `x`, `work`, `out`).
#[test]
fn input_checks() {
    let tau = Interaction::new(2, &[0.0, 0.1, 0.2, 0.0], &[], &[], &[]).unwrap();
    let r = [1.5, 0.9];
    let q = [1.2, 0.8];
    let mut work = [0.0; 2];
    let mut out = [0.0_f64; 2];
    let mut call =
        |r: &[f64], q: &[f64], t: f64, x: &[f64], w: usize, o: usize| -> Result<(), Error> {
            uniquac_ln_gamma(r, q, &tau, t, x, &mut work[..w], &mut out[..o])
        };
    let name = |r: Result<(), Error>| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        _ => "ok",
    };
    assert_eq!(name(call(&r, &q, 300.0, &[1.0, 1.0], 2, 2)), "ok");
    assert_eq!(
        name(call(&[1.5], &[0.0, f64::NAN], 0.0, &[-1.0], 0, 0)),
        "r"
    );
    assert_eq!(name(call(&[1.5, 0.0], &q, 0.0, &[-1.0, 1.0], 0, 0)), "r");
    assert_eq!(name(call(&[1.5, -1.0], &q, 300.0, &[1.0, 1.0], 2, 2)), "r");
    assert_eq!(
        name(call(&[1.5, f64::NAN], &q, 300.0, &[1.0, 1.0], 2, 2)),
        "r"
    );
    assert_eq!(
        name(call(&[1.5, f64::INFINITY], &q, 300.0, &[1.0, 1.0], 2, 2)),
        "r"
    );
    assert_eq!(name(call(&r, &[1.2], 0.0, &[-1.0], 0, 0)), "q");
    assert_eq!(name(call(&r, &[1.2, 0.0], 300.0, &[1.0, 1.0], 2, 2)), "q");
    assert_eq!(
        name(call(&r, &[1.2, f64::NAN], 300.0, &[1.0, 1.0], 2, 2)),
        "q"
    );
    assert_eq!(
        name(call(&r, &[1.2, 1.2, 1.2], 300.0, &[1.0, 1.0], 2, 2)),
        "q"
    );
    assert_eq!(name(call(&r, &q, 0.0, &[-1.0, 1.0], 0, 0)), "t");
    assert_eq!(name(call(&r, &q, 300.0, &[-1.0, 1.0], 0, 0)), "x");
    assert_eq!(name(call(&r, &q, 300.0, &[1.0, 1.0], 1, 2)), "work");
    assert_eq!(name(call(&r, &q, 300.0, &[1.0, 1.0], 2, 1)), "out");
}

/// The Gibbs energy input checks, in argument order (`r`, `q`, `t`, `x`).
#[test]
fn gibbs_input_checks() {
    let tau = Interaction::new(2, &[0.0, 0.1, 0.2, 0.0], &[], &[], &[]).unwrap();
    let r = [1.5, 0.9];
    let q = [1.2, 0.8];
    assert!(matches!(
        uniquac_gibbs_excess(&[1.0], &q, &tau, 300.0, &[1.0, 1.0]),
        Err(Error::InvalidInput { name: "r", .. })
    ));
    assert!(matches!(
        uniquac_gibbs_excess(&r, &[1.2, f64::INFINITY], &tau, 300.0, &[1.0, 1.0]),
        Err(Error::InvalidInput { name: "q", .. })
    ));
    assert!(matches!(
        uniquac_gibbs_excess(&r, &q, &tau, f64::NAN, &[1.0, 1.0]),
        Err(Error::InvalidInput { name: "t", .. })
    ));
    assert!(matches!(
        uniquac_gibbs_excess(&r, &q, &tau, 300.0, &[0.0, 0.0]),
        Err(Error::InvalidInput { name: "x", .. })
    ));
}
