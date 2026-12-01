//! Tests of the NRTL model: the replay of every fixture row with route O, and the route P
//! properties of `spec/nrtl.yaml`.

mod common;

use common::{Case, conv};
use ricemath_activity::nrtl::{NRTL_WORK, nrtl_gibbs_excess, nrtl_ln_gamma};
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
    let tau = Interaction::new(n, &a, &b, &e, &f)?;
    let alpha = conv::<T>(&c.get("alpha"));
    let mut work = vec![0.0; len_or(c, "work", NRTL_WORK * n)];
    let mut out = vec![T::from_f64(0.0); len_or(c, "out", n)];
    nrtl_ln_gamma(&tau, &alpha, t, x, &mut work, &mut out)?;
    Ok(out)
}

fn gibbs<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let n = c.get::<usize>("n")[0];
    let [a, b, e, f] = tables::<T>(c);
    let tau = Interaction::new(n, &a, &b, &e, &f)?;
    let alpha = conv::<T>(&c.get("alpha"));
    Ok(vec![nrtl_gibbs_excess(&tau, &alpha, t, x)?])
}

#[test]
fn replay_ln_gamma() {
    let f64_counts = common::replay::<f64, _>("nrtl_ln_gamma", ln_gamma).counts();
    let f32_counts = common::replay::<f32, _>("nrtl_ln_gamma", ln_gamma).counts();
    assert_eq!((f64_counts, f32_counts), ((286, 22), (286, 22)));
}

#[test]
fn replay_gibbs_excess() {
    let f64_counts = common::replay::<f64, _>("nrtl_gibbs_excess", gibbs).counts();
    let f32_counts = common::replay::<f32, _>("nrtl_gibbs_excess", gibbs).counts();
    assert_eq!((f64_counts, f32_counts), ((136, 19), (136, 19)));
}

const A: [f64; 9] = [0.0, 0.2, -0.1, 0.3, 0.0, 0.05, -0.4, 0.1, 0.0];
const B: [f64; 9] = [0.0, -200.0, 100.0, -50.0, 0.0, -300.0, 150.0, -80.0, 0.0];
const ALPHA: [f64; 9] = [0.0, 0.3, 0.2, 0.3, 0.0, 0.25, 0.2, 0.3, 0.0];

fn ternary(x: &[f64]) -> ([f64; 3], f64) {
    let tau = Interaction::new(3, &A, &B, &[], &[]).unwrap();
    let (mut work, mut out) = ([0.0; 6], [0.0; 3]);
    nrtl_ln_gamma(&tau, &ALPHA, 330.0, x, &mut work, &mut out).unwrap();
    (out, nrtl_gibbs_excess(&tau, &ALPHA, 330.0, x).unwrap())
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

/// Route P: with all `tau = 0` the mixture is ideal: `ln gamma = 0` and `gE / (R t) = 0`.
#[test]
fn ideal_limit() {
    let tau = Interaction::<f64>::new(3, &[], &[], &[], &[]).unwrap();
    let alpha = [0.0, 0.2, 0.3, 0.2, 0.0, 0.4, 0.3, 0.4, 0.0];
    let (mut work, mut out) = ([0.0; 6], [1.0; 3]);
    nrtl_ln_gamma(&tau, &alpha, 300.0, &[0.2, 0.3, 0.5], &mut work, &mut out).unwrap();
    assert!(out.iter().all(|v| v.abs() < 1e-15), "{out:?}");
    let g = nrtl_gibbs_excess(&tau, &alpha, 300.0, &[0.2, 0.3, 0.5]).unwrap();
    assert!(g.abs() < 1e-15);
}

/// Route P: the f32 result is the f64 result rounded (design point G2).
#[test]
fn f32_is_the_rounded_f64() {
    let a32: Vec<f32> = A.iter().map(|&v| <f32 as Float>::from_f64(v)).collect();
    let b32: Vec<f32> = B.iter().map(|&v| <f32 as Float>::from_f64(v)).collect();
    let p32: Vec<f32> = ALPHA.iter().map(|&v| <f32 as Float>::from_f64(v)).collect();
    let a64: Vec<f64> = a32.iter().map(|&v| f64::from(v)).collect();
    let b64: Vec<f64> = b32.iter().map(|&v| f64::from(v)).collect();
    let p64: Vec<f64> = p32.iter().map(|&v| f64::from(v)).collect();
    let t32 = Interaction::new(3, &a32, &b32, &[], &[]).unwrap();
    let t64 = Interaction::new(3, &a64, &b64, &[], &[]).unwrap();
    let x32 = [0.25_f32, 0.25, 0.5];
    let x64 = [0.25_f64, 0.25, 0.5];
    let (mut w, mut o32, mut o64) = ([0.0; 6], [0.0_f32; 3], [0.0_f64; 3]);
    nrtl_ln_gamma(&t32, &p32, 330.0_f32, &x32, &mut w, &mut o32).unwrap();
    nrtl_ln_gamma(&t64, &p64, 330.0_f64, &x64, &mut w, &mut o64).unwrap();
    for (a, b) in o32.iter().zip(o64) {
        assert_eq!(a.to_bits(), <f32 as Float>::from_f64(b).to_bits());
    }
    let g32 = nrtl_gibbs_excess(&t32, &p32, 330.0_f32, &x32).unwrap();
    let g64 = nrtl_gibbs_excess(&t64, &p64, 330.0_f64, &x64).unwrap();
    assert_eq!(g32.to_bits(), <f32 as Float>::from_f64(g64).to_bits());
}

/// The input checks, in the order of the module doc (`alpha`, `t`, `x`, `work`, `out`).
#[test]
fn input_checks() {
    let tau = Interaction::new(2, &[0.0, 0.1, 0.2, 0.0], &[], &[], &[]).unwrap();
    let alpha = [0.0, 0.3, 0.2, 0.0];
    let mut work = [0.0; 4];
    let mut out = [0.0_f64; 2];
    let mut call = |alpha: &[f64], t: f64, x: &[f64], w: usize, o: usize| -> Result<(), Error> {
        nrtl_ln_gamma(&tau, alpha, t, x, &mut work[..w], &mut out[..o])
    };
    let name = |r: Result<(), Error>| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        _ => "ok",
    };
    assert_eq!(name(call(&alpha, 300.0, &[1.0, 1.0], 4, 2)), "ok");
    assert_eq!(name(call(&[0.0, 0.3, 0.2], 0.0, &[-1.0], 0, 0)), "alpha");
    assert_eq!(
        name(call(&[0.0, -0.1, 0.2, 0.0], 0.0, &[-1.0, 1.0], 0, 0)),
        "alpha"
    );
    assert_eq!(
        name(call(&[0.0, f64::NAN, 0.2, 0.0], 300.0, &[1.0, 1.0], 4, 2)),
        "alpha"
    );
    assert_eq!(name(call(&alpha, 0.0, &[-1.0, 1.0], 0, 0)), "t");
    assert_eq!(name(call(&alpha, 300.0, &[-1.0, 1.0], 0, 0)), "x");
    assert_eq!(name(call(&alpha, 300.0, &[1.0, 1.0], 3, 2)), "work");
    assert_eq!(name(call(&alpha, 300.0, &[1.0, 1.0], 4, 1)), "out");
    assert!(matches!(
        nrtl_gibbs_excess(&tau, &[0.0, f64::INFINITY, 0.2, 0.0], 300.0, &[1.0, 1.0]),
        Err(Error::InvalidInput { name: "alpha", .. })
    ));
    assert!(matches!(
        nrtl_gibbs_excess(&tau, &alpha, f64::NAN, &[1.0, 1.0]),
        Err(Error::InvalidInput { name: "t", .. })
    ));
}
