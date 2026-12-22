//! Given UNIFAC groups with temperature-dependent interactions, when differentiated in
//! temperature or amounts, then independent 60-digit references and identities agree.
mod common;
use common::{Case, conv};
use ricemath_activity::unifac::{unifac_gibbs_excess, unifac_work_len};
use ricemath_activity::unifac_derivatives::{
    unifac_dn_work_len, unifac_dortmund_excess_enthalpy, unifac_dortmund_ln_gamma_dn,
    unifac_dortmund_ln_gamma_dt, unifac_dt_work_len, unifac_excess_enthalpy, unifac_ln_gamma_dn,
    unifac_ln_gamma_dt,
};
use ricemath_activity::{Error, Float, Groups, Interaction, unifac_dortmund_gibbs_excess};

const GAS: f64 = 8.314_462_618_153_24;

fn eval<T: Float>(c: &Case, name: &str, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let n = c.get::<usize>("n")[0];
    let m = c.get::<usize>("m")[0];
    let [r, q, nu] = ["R", "Q", "nu"].map(|key| conv::<T>(&c.get(key)));
    let main = c.get::<usize>("main");
    let groups = Groups::new(n, m, &r, &q, &main, &nu)?;
    let [a, b, e, f] = ["a", "b", "e", "f"].map(|key| conv::<T>(&c.get(key)));
    let psi = Interaction::new(m, &a, &b, &e, &f)?;
    let g = r.len();
    let mut work = vec![0.0; unifac_dt_work_len(g).max(unifac_dn_work_len(g))];
    let mut out = vec![T::from_f64(0.0); n * n];
    match name {
        "unifac_ln_gamma_dt" => {
            unifac_ln_gamma_dt(&groups, &psi, t, x, &mut work, &mut out[..n])?;
        }
        "unifac_dortmund_ln_gamma_dt" => {
            unifac_dortmund_ln_gamma_dt(&groups, &psi, t, x, &mut work, &mut out[..n])?;
        }
        "unifac_excess_enthalpy" => {
            return Ok(vec![unifac_excess_enthalpy(
                &groups, &psi, t, x, &mut work,
            )?]);
        }
        "unifac_dortmund_excess_enthalpy" => {
            return Ok(vec![unifac_dortmund_excess_enthalpy(
                &groups, &psi, t, x, &mut work,
            )?]);
        }
        "unifac_ln_gamma_dn" => unifac_ln_gamma_dn(&groups, &psi, t, x, &mut work, &mut out)?,
        "unifac_dortmund_ln_gamma_dn" => {
            unifac_dortmund_ln_gamma_dn(&groups, &psi, t, x, &mut work, &mut out)?;
        }
        _ => panic!("unknown function"),
    }
    out.truncate(if name.ends_with("_dn") { n * n } else { n });
    Ok(out)
}
fn numbers(s: &str) -> Vec<f64> {
    s.split(',').map(|v| v.parse().unwrap()).collect()
}
fn replay<T: Float>(data: &str) -> usize {
    let cases = common::cases();
    let mut count = 0;
    for line in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let row: Vec<_> = line.split('\t').collect();
        let c = &cases[&row[1].parse().unwrap()];
        let t = T::from_f64(row[2].parse().unwrap());
        let x = conv::<T>(&numbers(row[3]));
        let got = eval(c, row[0], t, &x).unwrap();
        let expected = numbers(row[4]);
        assert_eq!(got.len(), expected.len(), "{line}");
        let bound =
            row[5].parse::<f64>().unwrap() * row[6].parse::<f64>().unwrap() * T::EPSILON.to_f64();
        for (v, o) in got.iter().zip(expected) {
            assert!((v.to_f64() - o).abs() <= bound, "{line}: {v:?} vs {o}");
        }
        count += 1;
    }
    count
}
#[test]
fn independent_references_for_both_forms_and_types() {
    let data = include_str!("data/unifac_derivatives.tsv");
    assert!(replay::<f64>(data) >= 60);
    assert!(replay::<f32>(data) >= 60);
}

fn gibbs(c: &Case, dortmund: bool, t: f64, x: &[f64]) -> f64 {
    let n = c.get::<usize>("n")[0];
    let m = c.get::<usize>("m")[0];
    let [r, q, nu] = ["R", "Q", "nu"].map(|key| c.get::<f64>(key));
    let main = c.get::<usize>("main");
    let groups = Groups::new(n, m, &r, &q, &main, &nu).unwrap();
    let [a, b, e, f] = ["a", "b", "e", "f"].map(|key| c.get::<f64>(key));
    let psi = Interaction::new(m, &a, &b, &e, &f).unwrap();
    let mut work = vec![0.0; unifac_work_len(n, r.len())];
    if dortmund {
        unifac_dortmund_gibbs_excess(&groups, &psi, t, x, &mut work).unwrap()
    } else {
        unifac_gibbs_excess(&groups, &psi, t, x, &mut work).unwrap()
    }
}
#[test]
fn enthalpy_matches_numerical_derivative_of_gibbs_energy() {
    let cases = common::cases();
    for (dortmund, name) in [
        (false, "unifac_excess_enthalpy"),
        (true, "unifac_dortmund_excess_enthalpy"),
    ] {
        for id in [301, 302, 305, 306] {
            let c = &cases[&id];
            let n = c.get::<usize>("n")[0];
            let x: Vec<f64> = (1..=n)
                .map(|v| f64::from(u32::try_from(v).unwrap()))
                .collect();
            let (t, h) = (320.0, 1e-3);
            let dg = (gibbs(c, dortmund, t + h, &x) - gibbs(c, dortmund, t - h, &x)) / (2.0 * h);
            let want = -GAS * t * t * dg;
            let got = eval(c, name, t, &x).unwrap()[0];
            assert!(
                (got - want).abs() <= 1e-5 * want.abs().max(1.0),
                "{name} {id}: {got} {want}"
            );
        }
    }
}
#[test]
fn composition_matrix_obeys_gibbs_duhem_and_scaling() {
    let cases = common::cases();
    for name in ["unifac_ln_gamma_dn", "unifac_dortmund_ln_gamma_dn"] {
        for id in [302, 305, 306] {
            let c = &cases[&id];
            let n = c.get::<usize>("n")[0];
            let x: Vec<f64> = (1..=n)
                .map(|v| f64::from(u32::try_from(v).unwrap()) / 3.0)
                .collect();
            let a = eval(c, name, 330.0, &x).unwrap();
            for i in 0..n {
                let null: f64 = (0..n).map(|j| x[j] * a[i * n + j]).sum();
                assert!(null.abs() < 1e-12, "{name} {id} row {i}: {null}");
            }
            let big: Vec<f64> = x.iter().map(|v| v * 4.0).collect();
            let b = eval(c, name, 330.0, &big).unwrap();
            for (u, v) in a.iter().zip(&b) {
                assert!((u - v).abs() < 1e-12 * u.abs().max(1.0));
            }
        }
    }
}
#[test]
fn invalid_inputs_are_named() {
    let g = Groups::new(1, 1, &[1.0_f64], &[1.0], &[0], &[1.0]).unwrap();
    let p = Interaction::new(1, &[], &[], &[], &[]).unwrap();
    let name = |e: Result<(), Error>| match e {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("unexpected {other:?}"),
    };
    let (mut w, mut o) = ([0.0; 7], [0.0; 1]);
    assert_eq!(
        name(unifac_ln_gamma_dt(&g, &p, 0.0, &[1.0], &mut w, &mut o)),
        "t"
    );
    assert_eq!(
        name(unifac_ln_gamma_dt(&g, &p, 300.0, &[0.0], &mut w, &mut o)),
        "x"
    );
    assert_eq!(
        name(unifac_ln_gamma_dt(
            &g,
            &p,
            300.0,
            &[1.0],
            &mut w[..6],
            &mut o
        )),
        "work"
    );
    assert_eq!(
        name(unifac_ln_gamma_dt(
            &g,
            &p,
            300.0,
            &[1.0],
            &mut w,
            &mut [0.0; 2]
        )),
        "out"
    );
    assert_eq!(
        name(unifac_ln_gamma_dn(
            &g,
            &p,
            300.0,
            &[1.0],
            &mut w[..5],
            &mut o
        )),
        "work"
    );
    assert_eq!(
        name(unifac_dortmund_ln_gamma_dn(
            &g,
            &p,
            300.0,
            &[1.0],
            &mut w,
            &mut [0.0; 2]
        )),
        "out"
    );
    let bad = Interaction::new(2, &[0.0; 4], &[], &[], &[]).unwrap();
    assert_eq!(
        name(unifac_ln_gamma_dt(&g, &bad, 300.0, &[1.0], &mut w, &mut o)),
        "psi"
    );
    assert!(unifac_excess_enthalpy(&g, &p, f64::NAN, &[1.0], &mut w).is_err());
}

#[test]
fn original_unifac_gibbs_references_are_unchanged() {
    let counts = common::replay::<f64, _>("unifac_gibbs_excess", |c, t, x| {
        let n = c.get::<usize>("n")[0];
        let m = c.get::<usize>("m")[0];
        let [r, q, nu] = ["R", "Q", "nu"].map(|key| c.get::<f64>(key));
        let main = c.get::<usize>("main");
        let groups = Groups::new(n, m, &r, &q, &main, &nu)?;
        let [a, b, e, f] = ["a", "b", "e", "f"].map(|key| c.get::<f64>(key));
        let pm = c.get::<usize>("pm").first().copied().unwrap_or(m);
        let psi = Interaction::new(pm, &a, &b, &e, &f)?;
        let len = c
            .get::<usize>("work")
            .first()
            .copied()
            .unwrap_or(unifac_work_len(n, r.len()));
        let mut work = vec![0.0; len];
        Ok(vec![unifac_gibbs_excess(&groups, &psi, t, x, &mut work)?])
    })
    .counts();
    assert_eq!(counts, (83, 18));
}
