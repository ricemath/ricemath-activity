//! VLE fixture replay (routes O and S) and modified Raoult properties (route P).
mod common;
use common::{Case, conv};
use ricemath_activity::vle::{DEW_STEPS, bubble_pressure, dew_pressure};
use ricemath_activity::wilson::wilson_ln_gamma;
use ricemath_activity::{Error, Float, Interaction};

fn replay<T: Float>(c: &Case, t: T, z: &[T], dew: bool) -> Result<Vec<T>, Error> {
    let n = c.get::<usize>("n")[0];
    let [a, b, e, f] = ["a", "b", "e", "f"].map(|name| conv::<T>(&c.get(name)));
    let lambda = Interaction::new(n, &a, &b, &e, &f)?;
    let psat = conv::<T>(&c.get("psat"));
    let mut w = vec![0.0; n];
    let gamma = |xx: &[T], lg: &mut [T]| wilson_ln_gamma(&lambda, t, xx, &mut w, lg);
    let mut out = vec![T::from_f64(0.0); c.get::<usize>("out").first().copied().unwrap_or(n)];
    let p = if dew {
        let mut work = vec![T::from_f64(0.0); c.get::<usize>("work").first().copied().unwrap_or(n)];
        dew_pressure(&psat, z, gamma, &mut work, &mut out)?
    } else {
        bubble_pressure(&psat, z, gamma, &mut out)?
    };
    out.insert(0, p);
    Ok(out)
}

#[test]
fn replay_bubble() {
    let a = common::replay::<f64, _>("bubble_pressure", |c, t, x| replay(c, t, x, false)).counts();
    let b = common::replay::<f32, _>("bubble_pressure", |c, t, x| replay(c, t, x, false)).counts();
    assert_eq!((a, b), ((113, 7), (109, 9)));
}

#[test]
fn replay_dew() {
    let a = common::replay::<f64, _>("dew_pressure", |c, t, x| replay(c, t, x, true)).counts();
    let b = common::replay::<f32, _>("dew_pressure", |c, t, x| replay(c, t, x, true)).counts();
    assert_eq!((a, b), ((114, 8), (110, 10)));
}

#[test]
fn round_trips() {
    let lambda = Interaction::new(2, &[0.0, 0.2, -0.1, 0.0], &[], &[], &[]).unwrap();
    let mut w = [0.0; 2];
    let mut gamma = |x: &[f64], lg: &mut [f64]| wilson_ln_gamma(&lambda, 330.0, x, &mut w, lg);
    for x in [[0.2, 0.8], [0.0, 1.0], [1.0, 0.0], [0.7, 0.3]] {
        let (mut y, mut back, mut work, mut vapor) = ([0.0; 2], [0.0; 2], [0.0; 3], [0.0; 2]);
        let p = bubble_pressure(&[20.0, 80.0], &x, &mut gamma, &mut y).unwrap();
        assert!((y.iter().sum::<f64>() - 1.0).abs() < 1e-15);
        let pd = dew_pressure(&[20.0, 80.0], &y, &mut gamma, &mut work, &mut back).unwrap();
        assert!((pd - p).abs() <= 1e-13 * p);
        for (a, b) in x.iter().zip(back) {
            assert!((a - b).abs() < 1e-12);
        }
        let pb = bubble_pressure(&[20.0, 80.0], &back, &mut gamma, &mut vapor).unwrap();
        assert!((pb - pd).abs() <= 1e-13 * pd);
        for (a, b) in y.iter().zip(vapor) {
            assert!((a - b).abs() < 1e-12);
        }
        assert_eq!(work[2], 0.0);
    }
}

#[test]
fn raoult_limit() {
    let lambda = Interaction::<f64>::new(3, &[], &[], &[], &[]).unwrap();
    let mut w = [0.0; 3];
    let gamma = |x: &[f64], lg: &mut [f64]| wilson_ln_gamma(&lambda, 300.0, x, &mut w, lg);
    let x = [0.2, 0.3, 0.5];
    let psat = [20.0, 50.0, 80.0];
    let mut y = [0.0; 3];
    let p = bubble_pressure(&psat, &x, gamma, &mut y).unwrap();
    let expected: f64 = x.iter().zip(psat).map(|(a, b)| a * b).sum();
    assert!((p - expected).abs() <= 1e-15 * expected);
    assert!((y.iter().sum::<f64>() - 1.0).abs() < 1e-15);
}

fn ideal(_: &[f64], lg: &mut [f64]) -> Result<(), Error> {
    lg.fill(0.0);
    Ok(())
}

#[test]
fn input_checks_before_closure() {
    let name = |r: Result<f64, Error>| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        _ => "unexpected",
    };
    let mut out = [0.0; 2];
    let mut work = [0.0; 2];
    let fail = |_: &[f64], _: &mut [f64]| Err(Error::NotConverged { steps: 0 });
    for psat in [
        &[][..],
        &[0.0, 1.0],
        &[f64::NAN, 1.0],
        &[f64::INFINITY, 1.0],
    ] {
        assert_eq!(name(bubble_pressure(psat, &[], fail, &mut [])), "psat");
        assert_eq!(
            name(dew_pressure(psat, &[], fail, &mut [], &mut [])),
            "psat"
        );
    }
    for z in [
        &[][..],
        &[-1.0, 2.0],
        &[0.0, 0.0],
        &[f64::NAN, 1.0],
        &[f64::MAX, f64::MAX],
    ] {
        assert_eq!(name(bubble_pressure(&[1.0; 2], z, fail, &mut [])), "x");
        assert_eq!(
            name(dew_pressure(&[1.0; 2], z, fail, &mut [], &mut [])),
            "y"
        );
    }
    assert_eq!(
        name(bubble_pressure(&[1.0; 2], &[1.0; 2], fail, &mut [])),
        "y"
    );
    assert_eq!(
        name(dew_pressure(&[1.0; 2], &[1.0; 2], fail, &mut [], &mut [])),
        "work"
    );
    assert_eq!(
        name(dew_pressure(&[1.0; 2], &[1.0; 2], fail, &mut work, &mut [])),
        "x"
    );
    let error = Err(Error::NotConverged { steps: 0 });
    assert_eq!(bubble_pressure(&[1.0; 2], &[1.0; 2], fail, &mut out), error);
    assert_eq!(
        dew_pressure(&[1.0; 2], &[1.0; 2], fail, &mut work, &mut out),
        error
    );
}

#[test]
fn nonfinite_and_iteration_limit() {
    let (mut x, mut work) = ([0.0; 2], [0.0; 2]);
    let bad = |_: &[f64], lg: &mut [f64]| {
        lg.fill(f64::INFINITY);
        Ok(())
    };
    assert!(matches!(
        bubble_pressure(&[1.0; 2], &[1.0; 2], bad, &mut x),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        dew_pressure(&[1.0; 2], &[1.0; 2], bad, &mut work, &mut x),
        Err(Error::NoValue { .. })
    ));
    let mut calls = 0;
    let oscillate = |_: &[f64], lg: &mut [f64]| {
        calls += 1;
        lg.fill(if calls % 2 == 0 { 1.0 } else { -1.0 });
        Ok(())
    };
    assert_eq!(
        dew_pressure(&[1.0; 2], &[1.0; 2], oscillate, &mut work, &mut x),
        Err(Error::NotConverged { steps: DEW_STEPS })
    );
    assert_eq!(calls, DEW_STEPS);
    assert!(bubble_pressure(&[1.0; 2], &[1.0; 2], ideal, &mut x).is_ok());
}
