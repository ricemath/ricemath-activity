//! Given temperature-dependent interactions, when differentiated, then independent references agree.
mod common;
use common::{Case, conv};
use ricemath_activity::derivatives_t::{
    nrtl_excess_enthalpy, nrtl_ln_gamma_dt, uniquac_excess_enthalpy, uniquac_ln_gamma_dt,
    wilson_excess_enthalpy, wilson_ln_gamma_dt,
};
use ricemath_activity::{Error, Float, Interaction};

fn eval<T: Float>(c: &Case, name: &str, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let n = x.len();
    let [a, b, e, f] = ["a", "b", "e", "f"].map(|key| conv::<T>(&c.get(key)));
    let p = Interaction::new(n, &a, &b, &e, &f)?;
    let alpha = conv::<T>(&c.get("alpha"));
    let da: Vec<_> = alpha
        .iter()
        .map(|v| T::from_f64(v.to_f64() / 1024.0))
        .collect();
    let [r, q] = ["r", "q"].map(|key| conv::<T>(&c.get(key)));
    let mut work = vec![0.0; 4 * n];
    let mut out = vec![T::from_f64(0.0); n];
    match name {
        "wilson_ln_gamma_dt" => wilson_ln_gamma_dt(&p, t, x, &mut work, &mut out)?,
        "nrtl_ln_gamma_dt" => nrtl_ln_gamma_dt(&p, &alpha, &da, t, x, &mut work, &mut out)?,
        "uniquac_ln_gamma_dt" => uniquac_ln_gamma_dt(&r, &q, &p, t, x, &mut work, &mut out)?,
        "wilson_excess_enthalpy" => return Ok(vec![wilson_excess_enthalpy(&p, t, x, &mut work)?]),
        "nrtl_excess_enthalpy" => {
            return Ok(vec![nrtl_excess_enthalpy(
                &p, &alpha, &da, t, x, &mut work,
            )?]);
        }
        "uniquac_excess_enthalpy" => {
            return Ok(vec![uniquac_excess_enthalpy(&r, &q, &p, t, x, &mut work)?]);
        }
        _ => panic!("unknown function"),
    }
    Ok(out)
}
fn numbers(s: &str) -> Vec<f64> {
    s.split(',').map(|v| v.parse().unwrap()).collect()
}
fn replay<T: Float>(data: &str) {
    let cases = common::cases();
    let mut count = 0;
    for line in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let row: Vec<_> = line.split('\t').collect();
        let c = &cases[&row[1].parse().unwrap()];
        let t = T::from_f64(row[2].parse().unwrap());
        let x = conv::<T>(&numbers(row[3]));
        let got = eval(c, row[0], t, &x).unwrap();
        let exact = eval(
            c,
            row[0],
            t.to_f64(),
            &x.iter().map(|v| v.to_f64()).collect::<Vec<_>>(),
        )
        .unwrap();
        for ((v, o), f64_value) in got.iter().zip(numbers(row[4])).zip(exact) {
            let bound = row[5].parse::<f64>().unwrap()
                * row[6].parse::<f64>().unwrap()
                * T::EPSILON.to_f64();
            assert!((v.to_f64() - o).abs() <= bound, "{line}: {v:?} vs {o}");
            assert_eq!(
                v.to_f64().to_bits(),
                T::from_f64(f64_value).to_f64().to_bits()
            );
        }
        count += 1;
    }
    assert!(count >= 30);
}
#[test]
fn independent_temperature_references_and_rounding() {
    let data = include_str!("data/derivatives_t.tsv");
    replay::<f64>(data);
    replay::<f32>(data);
}

#[test]
fn existing_references_are_unchanged() {
    for name in ["wilson_ln_gamma", "nrtl_ln_gamma", "uniquac_ln_gamma"] {
        let counts = common::replay::<f64, _>(name, |c, t, x| {
            let n = c.get::<usize>("n")[0];
            let [a, b, e, f] = ["a", "b", "e", "f"].map(|key| c.get::<f64>(key));
            let p = Interaction::new(n, &a, &b, &e, &f)?;
            let mut work = vec![0.0; c.get::<usize>("work").first().copied().unwrap_or(4 * n)];
            let mut out = vec![0.0; c.get::<usize>("out").first().copied().unwrap_or(n)];
            match name {
                "wilson_ln_gamma" => {
                    ricemath_activity::wilson_ln_gamma(&p, t, x, &mut work, &mut out)?;
                }
                "nrtl_ln_gamma" => ricemath_activity::nrtl_ln_gamma(
                    &p,
                    &c.get("alpha"),
                    t,
                    x,
                    &mut work,
                    &mut out,
                )?,
                "uniquac_ln_gamma" => ricemath_activity::uniquac_ln_gamma(
                    &c.get("r"),
                    &c.get("q"),
                    &p,
                    t,
                    x,
                    &mut work,
                    &mut out,
                )?,
                _ => panic!("unknown model"),
            }
            Ok(out)
        })
        .counts();
        assert!(counts.0 > 100 && counts.1 > 0);
    }
}

#[test]
fn invalid_inputs_and_nonfinite_calculations() {
    let p = Interaction::new(2, &[0.0_f64; 4], &[], &[], &[]).unwrap();
    for t in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_name(
            wilson_ln_gamma_dt(&p, t, &[1.0, 1.0], &mut [0.0; 4], &mut [0.0; 2]),
            "t",
        );
        assert!(wilson_excess_enthalpy(&p, t, &[1.0, 1.0], &mut [0.0; 4]).is_err());
    }
    for x in [
        &[0.0, 0.0][..],
        &[-1.0, 1.0],
        &[f64::NAN, 1.0],
        &[f64::INFINITY, 1.0],
        &[f64::MAX, f64::MAX],
        &[1.0],
    ] {
        assert_name(
            wilson_ln_gamma_dt(&p, 300.0, x, &mut [0.0; 4], &mut [0.0; 2]),
            "x",
        );
        assert!(nrtl_excess_enthalpy(&p, &[0.0; 4], &[0.0; 4], 300.0, x, &mut [0.0; 8]).is_err());
        assert!(
            uniquac_excess_enthalpy(&[1.0; 2], &[1.0; 2], &p, 300.0, x, &mut [0.0; 4]).is_err()
        );
    }
    assert_name(
        wilson_ln_gamma_dt(&p, 300.0, &[1.0; 2], &mut [0.0; 3], &mut [0.0; 2]),
        "work",
    );
    assert_name(
        wilson_ln_gamma_dt(&p, 300.0, &[1.0; 2], &mut [0.0; 4], &mut [0.0; 1]),
        "out",
    );
}

#[test]
fn invalid_nrtl_parameters() {
    let p = Interaction::new(2, &[0.0_f64; 4], &[], &[], &[]).unwrap();
    for bad in [&[0.0][..], &[-1.0; 4], &[f64::NAN; 4]] {
        assert_name(
            nrtl_ln_gamma_dt(
                &p,
                bad,
                &[0.0; 4],
                300.0,
                &[1.0; 2],
                &mut [0.0; 8],
                &mut [0.0; 2],
            ),
            "alpha",
        );
    }
    for bad in [&[0.0][..], &[f64::NAN; 4], &[f64::INFINITY; 4]] {
        assert_name(
            nrtl_ln_gamma_dt(
                &p,
                &[0.0; 4],
                bad,
                300.0,
                &[1.0; 2],
                &mut [0.0; 8],
                &mut [0.0; 2],
            ),
            "alpha_dt",
        );
    }
    assert_name(
        nrtl_ln_gamma_dt(
            &p,
            &[0.0; 4],
            &[0.0; 4],
            0.0,
            &[1.0; 2],
            &mut [0.0; 8],
            &mut [0.0; 2],
        ),
        "t",
    );
    assert_name(
        nrtl_ln_gamma_dt(
            &p,
            &[0.0; 4],
            &[0.0; 4],
            300.0,
            &[1.0; 2],
            &mut [0.0; 7],
            &mut [0.0; 2],
        ),
        "work",
    );
    assert_name(
        nrtl_ln_gamma_dt(
            &p,
            &[0.0; 4],
            &[0.0; 4],
            300.0,
            &[1.0; 2],
            &mut [0.0; 8],
            &mut [0.0; 1],
        ),
        "out",
    );
}

#[test]
fn invalid_uniquac_parameters() {
    let p = Interaction::new(2, &[0.0_f64; 4], &[], &[], &[]).unwrap();
    for bad in [
        &[1.0][..],
        &[0.0; 2],
        &[-1.0; 2],
        &[f64::NAN; 2],
        &[f64::INFINITY; 2],
    ] {
        assert_name(
            uniquac_ln_gamma_dt(
                bad,
                &[1.0; 2],
                &p,
                300.0,
                &[1.0; 2],
                &mut [0.0; 4],
                &mut [0.0; 2],
            ),
            "r",
        );
        assert_name(
            uniquac_ln_gamma_dt(
                &[1.0; 2],
                bad,
                &p,
                300.0,
                &[1.0; 2],
                &mut [0.0; 4],
                &mut [0.0; 2],
            ),
            "q",
        );
    }
    assert_name(
        uniquac_ln_gamma_dt(
            &[1.0; 2],
            &[1.0; 2],
            &p,
            0.0,
            &[1.0; 2],
            &mut [0.0; 4],
            &mut [0.0; 2],
        ),
        "t",
    );
    assert_name(
        uniquac_ln_gamma_dt(
            &[1.0; 2],
            &[1.0; 2],
            &p,
            300.0,
            &[1.0; 2],
            &mut [0.0; 3],
            &mut [0.0; 2],
        ),
        "work",
    );
    assert_name(
        uniquac_ln_gamma_dt(
            &[1.0; 2],
            &[1.0; 2],
            &p,
            300.0,
            &[1.0; 2],
            &mut [0.0; 4],
            &mut [0.0; 1],
        ),
        "out",
    );
    let overflow = Interaction::new(2, &[0.0, 800.0, 0.0, 0.0], &[], &[], &[]).unwrap();
    assert!(matches!(
        wilson_excess_enthalpy(&overflow, 300.0, &[1.0; 2], &mut [0.0; 4]),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn finite_difference_and_enthalpy_identity() {
    let cases = common::cases();
    for (model, cid) in [("wilson", 2), ("nrtl", 102), ("uniquac", 202)] {
        let c = &cases[&cid];
        let x = [1.0, 2.0, 3.0];
        let t = 320.0;
        let h = 0.001;
        let [a, b, e, f] = ["a", "b", "e", "f"].map(|key| c.get::<f64>(key));
        let p = Interaction::new(3, &a, &b, &e, &f).unwrap();
        let alpha = c.get::<f64>("alpha");
        let base = |temp: f64| {
            let mut out = [0.0; 3];
            let mut work = [0.0; 6];
            match model {
                "wilson" => {
                    ricemath_activity::wilson_ln_gamma(&p, temp, &x, &mut work, &mut out).unwrap();
                }
                "nrtl" => {
                    let at: Vec<_> = alpha
                        .iter()
                        .map(|v| v * (1.0 + (temp - t) / 1024.0))
                        .collect();
                    ricemath_activity::nrtl_ln_gamma(&p, &at, temp, &x, &mut work, &mut out)
                        .unwrap();
                }
                "uniquac" => ricemath_activity::uniquac_ln_gamma(
                    &c.get("r"),
                    &c.get("q"),
                    &p,
                    temp,
                    &x,
                    &mut work,
                    &mut out,
                )
                .unwrap(),
                _ => panic!("unknown model"),
            }
            out
        };
        let u = base(t + h);
        let d = base(t - h);
        let analytic = eval(c, &format!("{model}_ln_gamma_dt"), t, &x).unwrap();
        for i in 0..3 {
            assert!(((u[i] - d[i]) / (2.0 * h) - analytic[i]).abs() < 1e-10);
        }
        let energy = eval(c, &format!("{model}_excess_enthalpy"), t, &x).unwrap()[0];
        let identity = -ricemath_activity::GAS_CONSTANT
            * t
            * t
            * x.iter()
                .zip(&analytic)
                .map(|(a, b)| a / 6.0 * b)
                .sum::<f64>();
        assert!((energy - identity).abs() < 1e-10);
        let scaled = eval(c, &format!("{model}_ln_gamma_dt"), t, &[2.0, 4.0, 6.0]).unwrap();
        assert_eq!(analytic, scaled);
        // Given composition perturbations, the temperature derivative also obeys Gibbs-Duhem.
        for j in 0..3 {
            let (mut up, mut down) = (x, x);
            up[j] += 1e-5;
            down[j] -= 1e-5;
            let u = eval(c, &format!("{model}_ln_gamma_dt"), t, &up).unwrap();
            let d = eval(c, &format!("{model}_ln_gamma_dt"), t, &down).unwrap();
            let residual: f64 = x
                .iter()
                .zip(u.iter().zip(&d))
                .map(|(xi, (a, b))| xi / 6.0 * (a - b) / 2e-5)
                .sum();
            assert!(residual.abs() < 1e-10, "{model}: {residual}");
        }
    }
}

fn assert_name(error: Result<(), Error>, want: &str) {
    assert!(
        matches!(error, Err(Error::InvalidInput {name,..}) if name == want),
        "{error:?}"
    );
}
