//! Composition derivatives: oracle replay and independent thermodynamic properties.
mod common;
use ricemath_activity::regular::{regular_ln_gamma, regular_flory_huggins_ln_gamma,
    regular_ln_gamma_dn, regular_flory_huggins_ln_gamma_dn};
use ricemath_activity::{Error, Float};

fn eval<T: Float>(v: &[T], d: &[T], t: T, x: &[T], flory: bool) -> Vec<T> {
    let mut out = vec![T::from_f64(0.0); v.len() * v.len()];
    if flory { regular_flory_huggins_ln_gamma_dn(v, d, t, x, &mut out) }
    else { regular_ln_gamma_dn(v, d, t, x, &mut out) }.unwrap();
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
            if pure { x.fill(0.0); x[0] = 1.0; }
            for flory in [false, true] {
                let a = eval(&v, &d, 300.0, &x, flory);
                let b = eval(&v, &d, 300.0, &x.iter().map(|v| v * 2.0).collect::<Vec<_>>(), flory);
                let n = v.len();
                let bound = 64.0 * f64::EPSILON * a.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
                for i in 0..n {
                    let mut row = 0.0;
                    let mut col = 0.0;
                    for j in 0..n {
                        assert!((a[i*n+j] - a[j*n+i]).abs() <= bound);
                        row += x[j] / x.iter().sum::<f64>() * a[i*n+j];
                        col += x[j] / x.iter().sum::<f64>() * a[j*n+i];
                    }
                    assert!(row.abs() <= bound && col.abs() <= bound);
                }
                for (a, b) in a.iter().zip(b) { assert_eq!(a.to_bits(), b.to_bits()); }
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
        for (a, b) in a.iter().zip(b) { assert_eq!(<f32 as Float>::from_f64(*a).to_bits(), b.to_bits()); }
        for j in 0..3 {
            let (mut up, mut down) = (x, x);
            up[j] += 1e-6;
            down[j] -= 1e-6;
            let (mut u, mut l) = ([0.0; 3], [0.0; 3]);
            let f = if flory { regular_flory_huggins_ln_gamma } else { regular_ln_gamma };
            f(&v, &d, 300.0, &up, &mut u).unwrap();
            f(&v, &d, 300.0, &down, &mut l).unwrap();
            for i in 0..3 { assert!((a[i*3+j] - 10.0*(u[i]-l[i])/2e-6).abs() < 1e-6); }
        }
    }
}
