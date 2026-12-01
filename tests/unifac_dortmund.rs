//! Dortmund UNIFAC fixture replay (routes O and S) and route P properties.
mod common;
use common::{Case, conv};
use ricemath_activity::unifac::{unifac_ln_gamma, unifac_work_len};
use ricemath_activity::unifac_dortmund::{unifac_dortmund_gibbs_excess, unifac_dortmund_ln_gamma};
use ricemath_activity::{Error, Float, Groups, Interaction};
fn replay_case<T: Float>(c: &Case, t: T, x: &[T], gibbs: bool) -> Result<Vec<T>, Error> {
    let n = c.get::<usize>("n")[0];
    let m = c.get::<usize>("m")[0];
    let r = conv::<T>(&c.get("R"));
    let q = conv::<T>(&c.get("Q"));
    let main = c.get::<usize>("main");
    let nu = conv::<T>(&c.get("nu"));
    let groups = Groups::new(n, m, &r, &q, &main, &nu)?;
    let [a, b, e, f] = ["a", "b", "e", "f"].map(|key| conv::<T>(&c.get(key)));
    let pm = c.get::<usize>("pm").first().copied().unwrap_or(m);
    let psi = Interaction::new(pm, &a, &b, &e, &f)?;
    let mut work = vec![
        0.0;
        c.get::<usize>("work")
            .first()
            .copied()
            .unwrap_or(unifac_work_len(n, r.len()))
    ];
    if gibbs {
        return Ok(vec![unifac_dortmund_gibbs_excess(
            &groups, &psi, t, x, &mut work,
        )?]);
    }
    let mut out = vec![T::from_f64(0.0); c.get::<usize>("out").first().copied().unwrap_or(n)];
    unifac_dortmund_ln_gamma(&groups, &psi, t, x, &mut work, &mut out)?;
    Ok(out)
}
fn check_replay<T: Float>(gibbs: bool) {
    let (key, counts) = if gibbs {
        ("unifac_dortmund_gibbs_excess", (83, 18))
    } else {
        ("unifac_dortmund_ln_gamma", (180, 20))
    };
    assert_eq!(
        common::replay::<T, _>(key, |c, t, x| replay_case(c, t, x, gibbs)).counts(),
        counts
    );
}
#[test]
fn replay_ln_gamma_f64() {
    check_replay::<f64>(false);
}
#[test]
fn replay_ln_gamma_f32() {
    check_replay::<f32>(false);
}
#[test]
fn replay_gibbs_excess_f64() {
    check_replay::<f64>(true);
}
#[test]
fn replay_gibbs_excess_f32() {
    check_replay::<f32>(true);
}
const R: [f64; 3] = [0.9, 0.67, 1.0];
const Q: [f64; 3] = [0.85, 0.54, 1.2];
const NU: [f64; 9] = [2.0, 4.0, 0.0, 1.0, 1.0, 1.0, 0.0, 2.0, 2.0];
fn mixture(x: &[f64], main: &[usize], m: usize) -> ([f64; 3], f64) {
    let groups = Groups::new(3, m, &R, &Q, main, &NU).unwrap();
    let b = if m == 2 {
        vec![0.0, -200.0, 100.0, 0.0]
    } else {
        vec![]
    };
    let psi = Interaction::new(m, &[], &b, &[], &[]).unwrap();
    let (mut work, mut out) = ([0.0; 12], [0.0; 3]);
    unifac_dortmund_ln_gamma(&groups, &psi, 330.0, x, &mut work, &mut out).unwrap();
    (
        out,
        unifac_dortmund_gibbs_excess(&groups, &psi, 330.0, x, &mut work).unwrap(),
    )
}
#[test]
fn gibbs_is_the_mean_of_ln_gamma() {
    for x in [[0.2, 0.3, 0.5], [0.0, 0.0, 1.0], [0.01, 0.98, 0.01]] {
        let (lg, g) = mixture(&x, &[0, 0, 1], 2);
        let mean: f64 = x.iter().zip(lg).map(|(a, b)| a * b).sum();
        assert!((mean - g).abs() < 1e-14);
    }
}
#[test]
fn gibbs_duhem() {
    let h = 1e-6;
    for x0 in [0.1, 0.4, 0.7] {
        let x = [x0, 0.6 - x0 / 2.0, 0.4 - x0 / 2.0];
        let (up, _) = mixture(&[x[0] + h, x[1] - h / 2.0, x[2] - h / 2.0], &[0, 0, 1], 2);
        let (down, _) = mixture(&[x[0] - h, x[1] + h / 2.0, x[2] + h / 2.0], &[0, 0, 1], 2);
        let sum: f64 = (0..3).map(|i| x[i] * (up[i] - down[i]) / (2.0 * h)).sum();
        assert!(sum.abs() < 1e-8, "{sum:e}");
    }
}
/// Removing each model's combinatorial term leaves the same group residual.
#[test]
fn residual_matches_original() {
    let groups = Groups::new(3, 2, &R, &Q, &[0, 0, 1], &NU).unwrap();
    let b = [0.0, -200.0, 100.0, 0.0];
    let psi = Interaction::new(2, &[], &b, &[], &[]).unwrap();
    let r: Vec<f64> = NU
        .chunks(3)
        .map(|row| row.iter().zip(R).map(|(n, v)| n * v).sum())
        .collect();
    let q: Vec<f64> = NU
        .chunks(3)
        .map(|row| row.iter().zip(Q).map(|(n, v)| n * v).sum())
        .collect();
    for x in [[0.2, 0.3, 0.5], [0.0, 0.0, 1.0], [0.01, 0.98, 0.01]] {
        let (modified, _) = mixture(&x, &[0, 0, 1], 2);
        let (mut work, mut original) = ([0.0; 12], [0.0; 3]);
        unifac_ln_gamma(&groups, &psi, 330.0, &x, &mut work, &mut original).unwrap();
        let rs: f64 = x.iter().zip(&r).map(|(a, b)| a * b).sum();
        let qs: f64 = x.iter().zip(&q).map(|(a, b)| a * b).sum();
        let ws: f64 = x.iter().zip(&r).map(|(a, b)| a * libm::pow(*b, 0.75)).sum();
        for i in 0..3 {
            let v = r[i] / rs;
            let f = q[i] / qs;
            let w = libm::pow(r[i], 0.75) / ws;
            let surface = (5.0 * q[i]) * ((1.0 - v / f) + libm::log(v / f));
            let original_c = ((1.0 - v) + libm::log(v)) - surface;
            let modified_c = ((1.0 - w) + libm::log(w)) - surface;
            assert!(((modified[i] - modified_c) - (original[i] - original_c)).abs() < 1e-14);
        }
    }
}
#[test]
fn f32_is_the_rounded_f64() {
    let r = R.map(<f32 as Float>::from_f64);
    let q = Q.map(<f32 as Float>::from_f64);
    let nu = NU.map(<f32 as Float>::from_f64);
    let r64 = r.map(f64::from);
    let q64 = q.map(f64::from);
    let nu64 = nu.map(f64::from);
    let g32 = Groups::new(3, 2, &r, &q, &[0, 0, 1], &nu).unwrap();
    let g64 = Groups::new(3, 2, &r64, &q64, &[0, 0, 1], &nu64).unwrap();
    let b32 = [0.0_f32, -200.1, 100.2, 0.0];
    let b64 = b32.map(f64::from);
    let p32 = Interaction::new(2, &[], &b32, &[], &[]).unwrap();
    let p64 = Interaction::new(2, &[], &b64, &[], &[]).unwrap();
    let (mut w, mut o32, mut o64) = ([0.0; 12], [0.0_f32; 3], [0.0_f64; 3]);
    let x32 = [0.1_f32, 0.3, 0.6];
    let x64 = x32.map(f64::from);
    unifac_dortmund_ln_gamma(&g32, &p32, 330.0, &x32, &mut w, &mut o32).unwrap();
    unifac_dortmund_ln_gamma(&g64, &p64, 330.0, &x64, &mut w, &mut o64).unwrap();
    for (a, b) in o32.iter().zip(o64) {
        assert_eq!(a.to_bits(), <f32 as Float>::from_f64(b).to_bits());
    }
    let a = unifac_dortmund_gibbs_excess(&g32, &p32, 330.0, &x32, &mut w).unwrap();
    let b = unifac_dortmund_gibbs_excess(&g64, &p64, 330.0, &x64, &mut w).unwrap();
    assert_eq!(a.to_bits(), <f32 as Float>::from_f64(b).to_bits());
}
#[test]
fn input_checks_in_order() {
    let groups = Groups::new(3, 2, &R, &Q, &[0, 0, 1], &NU).unwrap();
    let good = Interaction::new(2, &[], &[], &[], &[]).unwrap();
    let bad = Interaction::new(1, &[], &[], &[], &[]).unwrap();
    let (mut w, mut out) = ([0.0; 12], [0.0; 3]);
    for (psi, t, x, wl, ol, expected) in [
        (&bad, 0.0, &[-1.0; 3], 0, 0, "psi"),
        (&good, 0.0, &[-1.0; 3], 0, 0, "t"),
        (&good, 300.0, &[-1.0; 3], 0, 0, "x"),
        (&good, 300.0, &[1.0; 3], 11, 0, "work"),
        (&good, 300.0, &[1.0; 3], 12, 2, "out"),
    ] {
        assert!(
            matches!(unifac_dortmund_ln_gamma(&groups, psi, t, x, &mut w[..wl], &mut out[..ol]), Err(Error::InvalidInput { name, .. }) if name == expected)
        );
        if expected != "out" {
            assert!(
                matches!(unifac_dortmund_gibbs_excess(&groups, psi, t, x, &mut w[..wl]), Err(Error::InvalidInput { name, .. }) if name == expected)
            );
        }
    }
}
