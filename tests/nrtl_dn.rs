//! Composition derivatives: generated routes O/S and thermodynamic route P.
mod common;

use common::{Case, conv};
use ricemath_activity::Interaction;
use ricemath_activity::nrtl::{NRTL_DN_WORK, nrtl_ln_gamma_dn};
use ricemath_activity::nrtl::{NRTL_WORK, nrtl_ln_gamma};
use ricemath_activity::{Error, Float};

fn evaluate<T: Float>(
    c: &Case,
    t: T,
    x: &[T],
    change: &str,
    derivative: bool,
) -> Result<Vec<T>, Error> {
    let n = c.get::<usize>("n")[0];
    let [a, b, e, f] = ["a", "b", "e", "f"].map(|key| conv::<T>(&c.get(key)));
    let tau = Interaction::new(n, &a, &b, &e, &f)?;
    let mut alpha = conv::<T>(&c.get("alpha"));
    match change {
        "alpha_short" => {
            alpha.pop();
        }
        "alpha_negative" => alpha[1] = T::from_f64(-1.0),
        "alpha_nan" => alpha[1] = T::from_f64(f64::NAN),
        _ => {}
    }
    let mut work = vec![
        0.0;
        if change == "work" {
            0
        } else {
            NRTL_DN_WORK * n
        }
    ];
    let len = if derivative { n * n } else { n };
    let mut out = vec![T::from_f64(0.0); if change == "out" { len - 1 } else { len }];
    if derivative {
        nrtl_ln_gamma_dn(&tau, &alpha, t, x, &mut work, &mut out)?;
    } else {
        nrtl_ln_gamma(&tau, &alpha, t, x, &mut work, &mut out)?;
    }
    Ok(out)
}

fn numbers(s: &str) -> Vec<f64> {
    s.split(',').map(|v| v.parse().unwrap()).collect()
}

fn replay<T: Float>(text: &str) {
    let cases = common::cases();
    let mut counts = (0, 0);
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 9);
        assert_eq!(f[0], "nrtl_ln_gamma_dn");
        let c = &cases[&f[1].parse().unwrap()];
        let t = T::from_f64(f[2].parse().unwrap());
        let x = conv::<T>(&numbers(f[3]));
        let got = evaluate(c, t, &x, f[4], true);
        counts.0 += 1;
        if f[5] != "-" {
            counts.1 += 1;
            if f[5] == "NoValue" {
                assert!(matches!(got, Err(Error::NoValue { .. })), "{line}: {got:?}");
            } else {
                assert!(
                    matches!(got, Err(Error::InvalidInput { name, .. })
                    if Some(name) == f[5].strip_prefix("InvalidInput:")),
                    "{line}: {got:?}"
                );
            }
            continue;
        }
        let out = got.unwrap();
        let expected = numbers(f[6]);
        assert_eq!(out.len(), expected.len());
        let bound =
            f[7].parse::<f64>().unwrap() * f[8].parse::<f64>().unwrap() * T::EPSILON.to_f64();
        for (y, o) in out.iter().zip(expected) {
            assert!((y.to_f64() - o).abs() <= bound, "{line}: {y:?} vs {o}");
        }
        let doubled: Vec<_> = x.iter().map(|v| T::from_f64(2.0 * v.to_f64())).collect();
        let scaled = evaluate(c, t, &doubled, "-", true).unwrap();
        for (a, b) in out.iter().zip(scaled) {
            assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
        }
        let exact = evaluate(
            c,
            t.to_f64(),
            &x.iter().map(|v| v.to_f64()).collect::<Vec<_>>(),
            "-",
            true,
        )
        .unwrap();
        for (a, b) in out.iter().zip(exact) {
            assert_eq!(a.to_f64().to_bits(), T::from_f64(b).to_f64().to_bits());
        }
    }
    assert_eq!(counts, (21, 8));
}

#[test]
fn replay_o_s_and_rounding() {
    replay::<f64>(include_str!("data/nrtl_dn.tsv"));
    replay::<f32>(include_str!("data/nrtl_dn_f32.tsv"));
    // Exercise shared replay on the activity function used by numerical route P.
    let counts = common::replay::<f64, _>("nrtl_ln_gamma", |c, t, x| {
        let n = c.get::<usize>("n")[0];
        let [a, b, e, f] = ["a", "b", "e", "f"].map(|key| conv::<f64>(&c.get(key)));
        let tau = Interaction::new(n, &a, &b, &e, &f)?;
        let mut work = vec![
            0.0;
            c.get::<usize>("work")
                .first()
                .copied()
                .unwrap_or(NRTL_WORK * n)
        ];
        let mut out = vec![0.0; c.get::<usize>("out").first().copied().unwrap_or(n)];
        nrtl_ln_gamma(&tau, &c.get::<f64>("alpha"), t, x, &mut work, &mut out)?;
        Ok(out)
    })
    .counts();
    assert_eq!(counts, (286, 22));
}

#[test]
fn symmetry_gibbs_duhem_and_central_difference() {
    let cases = common::cases();
    for (cid, x) in [
        (101, vec![0.3, 0.7]),
        (102, vec![0.2, 0.3, 0.5]),
        (105, vec![1.0; 6]),
        (140, vec![0.3, 0.7]),
        (141, vec![3.0, 7.0]),
        (101, vec![0.0, 1.0]),
        (102, vec![1.0, 0.0, 0.0]),
    ] {
        let c = &cases[&cid];
        let out = evaluate(c, 330.0, &x, "-", true).unwrap();
        let n = x.len();
        let s: f64 = x.iter().sum();
        let max = out.iter().fold(0.0_f64, |a, b| a.max(b.abs()));
        let bound = 256.0 * f64::EPSILON * max;
        for i in 0..n {
            let row: f64 = (0..n).map(|j| x[j] / s * out[i * n + j]).sum();
            let col: f64 = (0..n).map(|j| x[j] / s * out[j * n + i]).sum();
            assert!(
                row.abs() <= bound && col.abs() <= bound,
                "{cid}: {row} {col}"
            );
            for j in 0..n {
                assert!((out[i * n + j] - out[j * n + i]).abs() <= bound);
                if x[j] == 0.0 {
                    continue;
                }
                let (mut up, mut down) = (x.clone(), x.clone());
                up[j] += 1e-6;
                down[j] -= 1e-6;
                let u = evaluate(c, 330.0, &up, "-", false).unwrap();
                let d = evaluate(c, 330.0, &down, "-", false).unwrap();
                let numeric = s * (u[i] - d[i]) / 2e-6;
                assert!((numeric - out[i * n + j]).abs() <= 1e-6);
            }
        }
    }
}

#[test]
fn ideal_derivative() {
    let tau = Interaction::new(2, &[0.0_f64; 4], &[], &[], &[]).unwrap();
    let mut out = [1.0; 4];
    nrtl_ln_gamma_dn(
        &tau,
        &[0.3; 4],
        300.0,
        &[0.0, 1.0],
        &mut [0.0; NRTL_DN_WORK * 2],
        &mut out,
    )
    .unwrap();
    assert!(out.iter().all(|v| *v == 0.0));
}
