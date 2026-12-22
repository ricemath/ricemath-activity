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
fn replay<T: Float>() {
    let cases = common::cases();
    let mut count = 0;
    for line in include_str!("data/derivatives_t.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
    {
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
    replay::<f64>();
    replay::<f32>();
}
