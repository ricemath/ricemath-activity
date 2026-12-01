//! Fixture replay and route P properties for the binary activity models.
mod common;
use common::{Case, conv};
use ricemath_activity::binary::{
    margules_gibbs_excess, margules_ln_gamma, van_laar_gibbs_excess, van_laar_ln_gamma,
};
use ricemath_activity::{Error, Float};

fn margules_gamma<T: Float>(c: &Case, _: T, x: &[T]) -> Result<Vec<T>, Error> {
    let (a, b) = (conv::<T>(&c.get("a12")), conv::<T>(&c.get("a21")));
    Ok(margules_ln_gamma(a[0], b[0], x[0])?.to_vec())
}

fn margules_gibbs<T: Float>(c: &Case, _: T, x: &[T]) -> Result<Vec<T>, Error> {
    let (a, b) = (conv::<T>(&c.get("a12")), conv::<T>(&c.get("a21")));
    Ok(vec![margules_gibbs_excess(a[0], b[0], x[0])?])
}

fn van_laar_gamma<T: Float>(c: &Case, _: T, x: &[T]) -> Result<Vec<T>, Error> {
    let (a, b) = (conv::<T>(&c.get("a12")), conv::<T>(&c.get("a21")));
    Ok(van_laar_ln_gamma(a[0], b[0], x[0])?.to_vec())
}

fn van_laar_gibbs<T: Float>(c: &Case, _: T, x: &[T]) -> Result<Vec<T>, Error> {
    let (a, b) = (conv::<T>(&c.get("a12")), conv::<T>(&c.get("a21")));
    Ok(vec![van_laar_gibbs_excess(a[0], b[0], x[0])?])
}

#[test]
fn replay_margules_ln_gamma() {
    assert_eq!(
        common::replay::<f64, _>("margules_ln_gamma", margules_gamma).counts(),
        (93, 5)
    );
    assert_eq!(
        common::replay::<f32, _>("margules_ln_gamma", margules_gamma).counts(),
        (93, 5)
    );
}

#[test]
fn replay_margules_gibbs_excess() {
    assert_eq!(
        common::replay::<f64, _>("margules_gibbs_excess", margules_gibbs).counts(),
        (49, 5)
    );
    assert_eq!(
        common::replay::<f32, _>("margules_gibbs_excess", margules_gibbs).counts(),
        (49, 5)
    );
}

#[test]
fn replay_van_laar_ln_gamma() {
    assert_eq!(
        common::replay::<f64, _>("van_laar_ln_gamma", van_laar_gamma).counts(),
        (88, 8)
    );
    assert_eq!(
        common::replay::<f32, _>("van_laar_ln_gamma", van_laar_gamma).counts(),
        (88, 8)
    );
}

#[test]
fn replay_van_laar_gibbs_excess() {
    assert_eq!(
        common::replay::<f64, _>("van_laar_gibbs_excess", van_laar_gibbs).counts(),
        (48, 8)
    );
    assert_eq!(
        common::replay::<f32, _>("van_laar_gibbs_excess", van_laar_gibbs).counts(),
        (48, 8)
    );
}

/// Given valid parameters, endpoint dilution and the Gibbs weighted mean hold.
#[test]
fn dilution_and_gibbs_mean() {
    type Gamma = fn(f64, f64, f64) -> Result<[f64; 2], Error>;
    type Gibbs = fn(f64, f64, f64) -> Result<f64, Error>;
    let models: [(Gamma, Gibbs); 2] = [
        (margules_ln_gamma::<f64>, margules_gibbs_excess::<f64>),
        (van_laar_ln_gamma::<f64>, van_laar_gibbs_excess::<f64>),
    ];
    for (gamma, gibbs) in models {
        for (a, b) in [(0.8, 1.7), (-0.4, -1.2), (0.0, 0.0)] {
            assert!((gamma(a, b, 0.0).unwrap()[0] - a).abs() <= 1e-15);
            assert!((gamma(a, b, 1.0).unwrap()[1] - b).abs() <= 1e-15);
            for x in [0.0, 1e-30, 0.1, 0.5, 0.9, 1.0] {
                let [l1, l2] = gamma(a, b, x).unwrap();
                assert!((x * l1 + (1.0 - x) * l2 - gibbs(a, b, x).unwrap()).abs() <= 1e-15);
            }
        }
    }
}

#[test]
fn symmetric_margules() {
    for a in [-1.2_f64, 0.0, 0.8] {
        for x in [0.0, 0.1, 0.5, 0.9, 1.0] {
            let left = margules_ln_gamma(a, a, x).unwrap();
            let right = margules_ln_gamma(a, a, 1.0 - x).unwrap();
            assert!((left[0] - right[1]).abs() <= 1e-15);
        }
    }
}

/// Given f32 inputs, all four functions round the corresponding f64 result once.
#[test]
fn f32_is_rounded_f64() {
    for (a, b) in [(0.8_f32, 1.7_f32), (-0.4, -1.2), (0.0, 0.0)] {
        for x in [0.0_f32, 1e-30, 0.1, 0.5, 0.9, 1.0] {
            let (aa, bb, xx) = (f64::from(a), f64::from(b), f64::from(x));
            for (small, wide) in [
                (
                    margules_ln_gamma(a, b, x).unwrap(),
                    margules_ln_gamma(aa, bb, xx).unwrap(),
                ),
                (
                    van_laar_ln_gamma(a, b, x).unwrap(),
                    van_laar_ln_gamma(aa, bb, xx).unwrap(),
                ),
            ] {
                for (s, w) in small.into_iter().zip(wide) {
                    assert_eq!(s.to_bits(), <f32 as Float>::from_f64(w).to_bits());
                }
            }
            for (s, w) in [
                (
                    margules_gibbs_excess(a, b, x).unwrap(),
                    margules_gibbs_excess(aa, bb, xx).unwrap(),
                ),
                (
                    van_laar_gibbs_excess(a, b, x).unwrap(),
                    van_laar_gibbs_excess(aa, bb, xx).unwrap(),
                ),
            ] {
                assert_eq!(s.to_bits(), <f32 as Float>::from_f64(w).to_bits());
            }
        }
    }
}

fn invalid_name<T>(r: &Result<T, Error>) -> &'static str {
    match r {
        Err(Error::InvalidInput { name, .. }) => name,
        _ => "unexpected result",
    }
}

#[test]
fn input_checks_in_signature_order() {
    type Call = fn(f64, f64, f64) -> Result<(), Error>;
    let calls: [Call; 4] = [
        |a, b, x| margules_ln_gamma(a, b, x).map(|_| ()),
        |a, b, x| margules_gibbs_excess(a, b, x).map(|_| ()),
        |a, b, x| van_laar_ln_gamma(a, b, x).map(|_| ()),
        |a, b, x| van_laar_gibbs_excess(a, b, x).map(|_| ()),
    ];
    for call in calls {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(invalid_name(&call(bad, bad, bad)), "a12");
            assert_eq!(invalid_name(&call(1.0, bad, bad)), "a21");
            assert_eq!(invalid_name(&call(1.0, 2.0, bad)), "x1");
        }
        for bad in [-0.1, 1.1] {
            assert_eq!(invalid_name(&call(1.0, 2.0, bad)), "x1");
        }
    }
    for (a, b) in [(0.0, 1.0), (1.0, 0.0), (1.0, -1.0), (-1.0, 1.0)] {
        assert_eq!(invalid_name(&van_laar_ln_gamma(a, b, f64::NAN)), "a21");
        assert_eq!(invalid_name(&van_laar_gibbs_excess(a, b, f64::NAN)), "a21");
    }
}
