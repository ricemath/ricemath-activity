//! Composition derivatives: oracle replay and independent thermodynamic properties.
mod common;
use ricemath_activity::regular::{
    regular_flory_huggins_ln_gamma, regular_flory_huggins_ln_gamma_dn, regular_ln_gamma,
    regular_ln_gamma_dn,
};
use ricemath_activity::{Error, Float};

fn eval<T: Float>(v: &[T], d: &[T], t: T, x: &[T], flory: bool) -> Vec<T> {
    let mut out = vec![T::from_f64(0.0); v.len() * v.len()];
    if flory {
        regular_flory_huggins_ln_gamma_dn(v, d, t, x, &mut out)
    } else {
        regular_ln_gamma_dn(v, d, t, x, &mut out)
    }
    .unwrap();
    out
}

/// Given finite mole amounts, when differentiated, then both weighted sums vanish.
#[test]
fn symmetry_gibbs_duhem_and_scale() {
    let cases = common::cases();
    for id in [401, 402, 405] {
        let c = &cases[&id];
        let (v, d) = (c.get::<f64>("v"), c.get::<f64>("delta"));
        for pure in [false, true] {
            let mut x = vec![1.0; v.len()];
            if pure {
                x.fill(0.0);
                x[0] = 1.0;
            }
            for flory in [false, true] {
                let a = eval(&v, &d, 300.0, &x, flory);
                let b = eval(
                    &v,
                    &d,
                    300.0,
                    &x.iter().map(|v| v * 2.0).collect::<Vec<_>>(),
                    flory,
                );
                let n = v.len();
                let bound = 64.0 * f64::EPSILON * a.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
                for i in 0..n {
                    let mut row = 0.0;
                    let mut col = 0.0;
                    for j in 0..n {
                        assert!((a[i * n + j] - a[j * n + i]).abs() <= bound);
                        row += x[j] / x.iter().sum::<f64>() * a[i * n + j];
                        col += x[j] / x.iter().sum::<f64>() * a[j * n + i];
                    }
                    assert!(row.abs() <= bound && col.abs() <= bound);
                }
                for (a, b) in a.iter().zip(b) {
                    assert_eq!(a.to_bits(), b.to_bits());
                }
            }
        }
    }
}

/// Given interior amounts, when perturbed by 1e-6, then numerical derivatives agree.
#[test]
fn central_difference_and_rounding() {
    let c = &common::cases()[&402];
    let v32 = common::conv::<f32>(&c.get("v"));
    let d32 = common::conv::<f32>(&c.get("delta"));
    let v: Vec<_> = v32.iter().copied().map(f64::from).collect();
    let d: Vec<_> = d32.iter().copied().map(f64::from).collect();
    let x = [2.0, 3.0, 5.0];
    for flory in [false, true] {
        let a = eval(&v, &d, 300.0, &x, flory);
        let b = eval(&v32, &d32, 300.0, &[2.0, 3.0, 5.0], flory);
        for (a, b) in a.iter().zip(b) {
            assert_eq!(<f32 as Float>::from_f64(*a).to_bits(), b.to_bits());
        }
        for j in 0..3 {
            let (mut up, mut down) = (x, x);
            up[j] += 1e-6;
            down[j] -= 1e-6;
            let (mut u, mut l) = ([0.0; 3], [0.0; 3]);
            let f = if flory {
                regular_flory_huggins_ln_gamma
            } else {
                regular_ln_gamma
            };
            f(&v, &d, 300.0, &up, &mut u).unwrap();
            f(&v, &d, 300.0, &down, &mut l).unwrap();
            for i in 0..3 {
                assert!((a[i * 3 + j] - 10.0 * (u[i] - l[i]) / 2e-6).abs() < 1e-6);
            }
        }
    }
}

/// Given the generated O/S agreement rows, when replayed, then every bound and error holds.
fn replay<T: Float>(text: &str) {
    let cases = common::cases();
    let (mut good, mut errors) = (0, 0);
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 9);
        let c = &cases[&f[1].parse::<usize>().unwrap()];
        let (mut v, mut d) = (
            common::conv::<T>(&c.get("v")),
            common::conv::<T>(&c.get("delta")),
        );
        let mut x: Vec<T> = f[3]
            .split(',')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let mut t = T::from_f64(f[2].parse().unwrap());
        let n = v.len();
        let mut out = vec![T::from_f64(0.0); if f[4] == "out" { 0 } else { n * n }];
        match f[4] {
            "v" => v[0] = T::from_f64(f64::NAN),
            "delta" => d[0] = T::from_f64(f64::NAN),
            "t" => t = T::from_f64(f64::NAN),
            "x" => x[0] = T::from_f64(f64::NAN),
            _ => (),
        }
        let flory = f[0] == "regular_flory_huggins_ln_gamma_dn";
        assert!(flory || f[0] == "regular_ln_gamma_dn");
        let result = if flory {
            regular_flory_huggins_ln_gamma_dn(&v, &d, t, &x, &mut out)
        } else {
            regular_ln_gamma_dn(&v, &d, t, &x, &mut out)
        };
        if f[5] == "-" {
            good += 1;
            result.unwrap();
            let expected: Vec<f64> = f[6].split(',').map(|v| v.parse().unwrap()).collect();
            assert_eq!(expected.len(), n * n);
            let bound =
                f[7].parse::<f64>().unwrap() * f[8].parse::<f64>().unwrap() * T::EPSILON.to_f64();
            for (got, want) in out.iter().zip(expected) {
                assert!(
                    (got.to_f64() - want).abs() <= bound,
                    "{line}: {got:?} {want}"
                );
            }
        } else {
            errors += 1;
            assert!(
                matches!(result, Err(Error::InvalidInput {name, ..}) if Some(name) == f[5].strip_prefix("InvalidInput:"))
            );
        }
    }
    assert_eq!((good, errors), (18, 10));
}

#[test]
fn oracle_rows_and_errors() {
    replay::<f64>(include_str!("data/regular_dn.tsv"));
    replay::<f32>(include_str!("data/regular_dn_f32.tsv"));
    // Exercise the shared replay route too, keeping the original API covered.
    let counts = common::replay::<f64, _>("regular_ln_gamma", |c, t, x| {
        let v = c.get("v");
        let mut out = vec![0.0; c.get::<usize>("out").first().copied().unwrap_or(v.len())];
        regular_ln_gamma(&v, &c.get("delta"), t, x, &mut out)?;
        Ok(out)
    })
    .counts();
    assert_eq!(counts, (152, 14));
}
