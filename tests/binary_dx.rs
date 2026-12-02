//! Binary composition derivatives: generated O/S rows and route P properties.
mod common;
use ricemath_activity::binary::{
    margules_ln_gamma_dx, margules_stability, van_laar_ln_gamma_dx, van_laar_stability,
};
use ricemath_activity::{Error, Float};

fn call<T: Float>(key: &str, a: T, b: T, x: T) -> Result<Vec<T>, Error> {
    match key {
        "margules_ln_gamma_dx" => Ok(margules_ln_gamma_dx(a, b, x)?.to_vec()),
        "van_laar_ln_gamma_dx" => Ok(van_laar_ln_gamma_dx(a, b, x)?.to_vec()),
        "margules_stability" => Ok(vec![margules_stability(a, b, x)?]),
        "van_laar_stability" => Ok(vec![van_laar_stability(a, b, x)?]),
        _ => panic!("unknown function {key}"),
    }
}

fn replay<T: Float>(text: &str) {
    let cases = common::cases();
    let mut counts = [(0, 0); 4];
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 9);
        let c = &cases[&f[1].parse::<usize>().unwrap()];
        let a = T::from_f64(c.get::<f64>("a12")[0]);
        let b = T::from_f64(c.get::<f64>("a21")[0]);
        let x = T::from_f64(f[3].parse().unwrap());
        let index = [
            "margules_ln_gamma_dx",
            "van_laar_ln_gamma_dx",
            "margules_stability",
            "van_laar_stability",
        ]
        .iter()
        .position(|key| *key == f[0])
        .unwrap();
        let got = call(f[0], a, b, x);
        if f[5] == "-" {
            counts[index].0 += 1;
            let got = got.unwrap();
            let want: Vec<f64> = f[6].split(',').map(|v| v.parse().unwrap()).collect();
            assert_eq!(got.len(), want.len());
            let bound =
                f[7].parse::<f64>().unwrap() * f[8].parse::<f64>().unwrap() * T::EPSILON.to_f64();
            for (y, o) in got.iter().zip(want) {
                assert!((y.to_f64() - o).abs() <= bound, "{line}: {y:?} != {o}");
            }
        } else {
            counts[index].1 += 1;
            assert!(
                matches!(got, Err(Error::InvalidInput {name, ..})
                if Some(name) == f[5].strip_prefix("InvalidInput:")),
                "{line}: {got:?}"
            );
        }
    }
    assert_eq!(counts, [(38, 7), (35, 10), (38, 7), (35, 10)]);
}

/// Given generated O/S rows, when both types run, then all bounds and errors hold.
#[test]
fn oracle_rows_and_errors() {
    replay::<f64>(include_str!("data/binary_dx.tsv"));
    replay::<f32>(include_str!("data/binary_dx_f32.tsv"));
    // Exercise the shared replay helper with the existing binary baseline as well.
    assert_eq!(
        common::replay::<f64, _>("margules_ln_gamma", |c, _, x| {
            Ok(ricemath_activity::binary::margules_ln_gamma(
                c.get::<f64>("a12")[0],
                c.get::<f64>("a21")[0],
                x[0],
            )?
            .to_vec())
        })
        .counts(),
        (93, 5)
    );
}

/// Given valid cases, when differentiated, then Gibbs-Duhem and stability limits hold.
#[test]
fn gibbs_duhem_and_stability() {
    let cases = common::cases();
    for cid in 501..=505 {
        let c = &cases[&cid];
        let (a, b) = (c.get::<f64>("a12")[0], c.get::<f64>("a21")[0]);
        for x in [0.0, 0.1, 0.3, 0.5, 0.7, 0.9, 1.0] {
            for f in [margules_ln_gamma_dx, van_laar_ln_gamma_dx] {
                let [d1, d2] = f(a, b, x).unwrap();
                let bound = 64.0 * f64::EPSILON * d1.abs().max(d2.abs()).max(1.0);
                assert!((x * d1 + (1.0 - x) * d2).abs() <= bound);
            }
        }
        for f in [margules_stability, van_laar_stability] {
            assert_eq!(f(a, b, 0.0).unwrap(), 1.0);
        }
    }
    let a = cases[&504].get::<f64>("a12")[0];
    let d = margules_stability(a, a, 0.5).unwrap();
    assert!((d - (1.0 - a / 2.0)).abs() <= 8.0 * f64::EPSILON);
    assert!(d < 0.0);
}

/// Given f32 inputs, when evaluated, then each output rounds the f64 result once.
#[test]
fn f32_is_rounded_f64() {
    for key in [
        "margules_ln_gamma_dx",
        "van_laar_ln_gamma_dx",
        "margules_stability",
        "van_laar_stability",
    ] {
        for cid in 501..=505 {
            let c = &common::cases()[&cid];
            let a = common::conv::<f32>(&c.get("a12"))[0];
            let b = common::conv::<f32>(&c.get("a21"))[0];
            for x in [0.0_f32, 0.1, 0.3, 0.5, 0.7, 0.9, 1.0] {
                let small = call(key, a, b, x).unwrap();
                let wide = call(key, f64::from(a), f64::from(b), f64::from(x)).unwrap();
                for (s, w) in small.into_iter().zip(wide) {
                    assert_eq!(s.to_bits(), <f32 as Float>::from_f64(w).to_bits());
                }
            }
        }
    }
}
