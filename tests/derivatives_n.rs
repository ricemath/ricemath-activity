//! Given mole amounts, when differentiated, then Wilson obeys Gibbs-Duhem.
mod common;
use common::{Case, conv};
use ricemath_activity::derivatives_n::wilson_ln_gamma_dn;
use ricemath_activity::{Float, Interaction};
fn eval<T: Float>(c: &Case, t: T, x: &[T]) -> Vec<T> {
    let [a, b, e, f] = ["a", "b", "e", "f"].map(|key| conv::<T>(&c.get(key)));
    let p = Interaction::new(x.len(), &a, &b, &e, &f).unwrap();
    let mut out = vec![T::from_f64(0.0); x.len() * x.len()];
    wilson_ln_gamma_dn(&p, t, x, &mut vec![0.0; x.len()], &mut out).unwrap();
    out
}
#[test]
fn independent_composition_references_and_gibbs_duhem() {
    let cases = common::cases();
    for line in include_str!("data/derivatives_n.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
    {
        let r: Vec<_> = line.split('\t').collect();
        let c = &cases[&r[1].parse().unwrap()];
        let t = r[2].parse().unwrap();
        let x: Vec<f64> = r[3].split(',').map(|v| v.parse().unwrap()).collect();
        let out = eval(c, t, &x);
        let expected: Vec<f64> = r[4].split(',').map(|v| v.parse().unwrap()).collect();
        let bound = r[5].parse::<f64>().unwrap() * r[6].parse::<f64>().unwrap() * f64::EPSILON;
        for (a, b) in out.iter().zip(expected) {
            assert!((a - b).abs() <= bound, "{line}: {a} vs {b}");
        }
        let narrow = eval(c, f32::from_f64(t), &conv::<f32>(&x));
        for (a, b) in out.iter().zip(narrow) {
            assert_eq!(f32::from_f64(*a).to_bits(), b.to_bits());
        }
        let n = x.len();
        let sum: f64 = x.iter().sum();
        for i in 0..n {
            let row: f64 = (0..n).map(|j| x[j] / sum * out[i * n + j]).sum();
            let col: f64 = (0..n).map(|j| x[j] / sum * out[j * n + i]).sum();
            assert!(row.abs() <= bound && col.abs() <= bound);
            for j in 0..n {
                assert!((out[i * n + j] - out[j * n + i]).abs() <= bound);
            }
        }
        let doubled: Vec<_> = x.iter().map(|v| 2.0 * v).collect();
        assert_eq!(out, eval(c, t, &doubled));
    }
}

#[test]
fn original_wilson_references_and_invalid_inputs() {
    let counts = common::replay::<f64, _>("wilson_ln_gamma", |c, t, x| {
        let n = c.get::<usize>("n")[0];
        let [a, b, e, f] = ["a", "b", "e", "f"].map(|key| c.get::<f64>(key));
        let p = Interaction::new(n, &a, &b, &e, &f)?;
        let mut work = vec![0.0; c.get::<usize>("work").first().copied().unwrap_or(n)];
        let mut out = vec![0.0; c.get::<usize>("out").first().copied().unwrap_or(n)];
        ricemath_activity::wilson_ln_gamma(&p, t, x, &mut work, &mut out)?;
        Ok(out)
    })
    .counts();
    assert!(counts.0 > 100 && counts.1 > 0);
    let p = Interaction::new(2, &[0.0_f64; 4], &[], &[], &[]).unwrap();
    for (t, x, w, o, name) in [
        (0.0, &[1.0; 2][..], 2, 4, "t"),
        (300.0, &[0.0; 2], 2, 4, "x"),
        (300.0, &[-1.0, 2.0], 2, 4, "x"),
        (300.0, &[f64::NAN, 2.0], 2, 4, "x"),
        (300.0, &[1.0], 2, 4, "x"),
        (300.0, &[1.0; 2], 1, 4, "work"),
        (300.0, &[1.0; 2], 2, 2, "out"),
    ] {
        let error = wilson_ln_gamma_dn(&p, t, x, &mut vec![0.0; w], &mut vec![0.0; o]);
        assert!(
            matches!(error,Err(ricemath_activity::Error::InvalidInput{name:field,..}) if name==field)
        );
    }
    let overflow = Interaction::new(2, &[0.0, 800.0, 0.0, 0.0], &[], &[], &[]).unwrap();
    assert!(matches!(
        wilson_ln_gamma_dn(&overflow, 300.0, &[1.0; 2], &mut [0.0; 2], &mut [0.0; 4]),
        Err(ricemath_activity::Error::NoValue { .. })
    ));
}
