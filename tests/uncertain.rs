//! Tests of the `_u` and `_propagate` forms: bits, derivatives, warnings, unavailable outputs,
//! correlation and a fixed-seed Monte Carlo run.

use ricemath_activity::binary::{
    margules_gibbs_excess, margules_ln_gamma, margules_ln_gamma_dx, margules_stability,
    van_laar_gibbs_excess, van_laar_ln_gamma, van_laar_ln_gamma_dx, van_laar_stability,
};
use ricemath_activity::electrolyte::{
    PitzerSalt, davies_ln_gamma, dhll_ln_gamma, edh_ln_gamma, pitzer_ln_gamma,
    pitzer_osmotic_coefficient,
};
use ricemath_activity::uncertain::{Measured, UncertainError, WarningKind};
use ricemath_activity::uncertain_binary::*;
use ricemath_activity::uncertain_electrolyte::*;

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

/// Central difference of a plain function with respect to input `i` (test oracle only).
fn fd<const N: usize>(f: &dyn Fn(&[f64; N]) -> f64, x: &[f64; N], i: usize) -> f64 {
    let h = 1e-6 * (1.0 + x[i].abs());
    let (mut a, mut b) = (*x, *x);
    a[i] += h;
    b[i] -= h;
    (f(&a) - f(&b)) / (2.0 * h)
}

fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol * (1.0 + b.abs()), "{a} vs {b}");
}

const X: [f64; 3] = [1.3, 0.7, 0.35];
const S: [f64; 3] = [0.05, 0.04, 0.01];

type Plain = fn(f64, f64, f64) -> Result<[f64; 2], ricemath_activity::Error>;

fn one(f: fn(f64, f64, f64) -> Result<f64, ricemath_activity::Error>) -> impl Fn(&[f64; 3]) -> f64 {
    move |x| f(x[0], x[1], x[2]).unwrap()
}

fn check_pair(
    plain: Plain,
    pr: fn(
        [f64; 3],
        [f64; 3],
        Option<&[[f64; 3]; 3]>,
    ) -> Result<
        [Result<
            ricemath_activity::uncertain::Propagated<f64, 3>,
            ricemath_activity::uncertain::Unavailable,
        >; 2],
        UncertainError,
    >,
    u: fn(
        Measured<f64>,
        Measured<f64>,
        Measured<f64>,
    ) -> Result<[ricemath_activity::uncertain::Field<f64>; 2], UncertainError>,
) {
    let res = pr(X, S, None).unwrap();
    let out = u(m(X[0], S[0]), m(X[1], S[1]), m(X[2], S[2])).unwrap();
    let want = plain(X[0], X[1], X[2]).unwrap();
    for k in 0..2 {
        let p = res[k].unwrap();
        let f = |x: &[f64; 3]| plain(x[0], x[1], x[2]).unwrap()[k];
        let mut var = 0.0;
        for i in 0..3 {
            let g = fd(&f, &X, i);
            close(p.gradient[i], g, 1e-7);
            var += (g * S[i]) * (g * S[i]);
        }
        close(p.output.std_dev, var.sqrt(), 1e-7);
        let o = out[k].unwrap();
        assert_eq!(o.value.to_bits(), want[k].to_bits());
        assert_eq!(o.std_dev.to_bits(), p.output.std_dev.to_bits());
        assert_eq!(o.warning, None);
    }
}

fn check_one(
    plain: fn(f64, f64, f64) -> Result<f64, ricemath_activity::Error>,
    pr: fn(
        [f64; 3],
        [f64; 3],
        Option<&[[f64; 3]; 3]>,
    ) -> Result<ricemath_activity::uncertain::Propagated<f64, 3>, UncertainError>,
    u: fn(
        Measured<f64>,
        Measured<f64>,
        Measured<f64>,
    ) -> Result<ricemath_activity::uncertain::Uncertain<f64>, UncertainError>,
) {
    let p = pr(X, S, None).unwrap();
    let o = u(m(X[0], S[0]), m(X[1], S[1]), m(X[2], S[2])).unwrap();
    let f = one(plain);
    let mut var = 0.0;
    for i in 0..3 {
        let g = fd(&f, &X, i);
        close(p.gradient[i], g, 1e-7);
        var += (g * S[i]) * (g * S[i]);
    }
    close(o.std_dev, var.sqrt(), 1e-7);
    assert_eq!(
        o.value.to_bits(),
        plain(X[0], X[1], X[2]).unwrap().to_bits()
    );
    // all inputs exact: std_dev 0
    let e = u(m(X[0], 0.0), m(X[1], 0.0), m(X[2], 0.0)).unwrap();
    assert_eq!(e.std_dev, 0.0);
}

#[test]
fn binary_derivatives_bits_and_exact_inputs() {
    check_pair(
        margules_ln_gamma,
        margules_ln_gamma_propagate,
        margules_ln_gamma_u,
    );
    check_pair(
        margules_ln_gamma_dx,
        margules_ln_gamma_dx_propagate,
        margules_ln_gamma_dx_u,
    );
    check_pair(
        van_laar_ln_gamma,
        van_laar_ln_gamma_propagate,
        van_laar_ln_gamma_u,
    );
    check_pair(
        van_laar_ln_gamma_dx,
        van_laar_ln_gamma_dx_propagate,
        van_laar_ln_gamma_dx_u,
    );
    check_one(
        margules_gibbs_excess,
        margules_gibbs_excess_propagate,
        margules_gibbs_excess_u,
    );
    check_one(
        margules_stability,
        margules_stability_propagate,
        margules_stability_u,
    );
    check_one(
        van_laar_gibbs_excess,
        van_laar_gibbs_excess_propagate,
        van_laar_gibbs_excess_u,
    );
    check_one(
        van_laar_stability,
        van_laar_stability_propagate,
        van_laar_stability_u,
    );
    let e = margules_ln_gamma_u(m(1.0, 0.0), m(1.0, 0.0), m(0.5, 0.0)).unwrap();
    assert_eq!(e[0].unwrap().std_dev, 0.0);
}

#[test]
fn f32_form_rounds_once() {
    let a = Measured::new(1.3_f32, 0.05).unwrap();
    let b = Measured::new(0.7_f32, 0.04).unwrap();
    let x = Measured::new(0.35_f32, 0.01).unwrap();
    let o = margules_gibbs_excess_u(a, b, x).unwrap();
    assert_eq!(
        o.value.to_bits(),
        margules_gibbs_excess(1.3_f32, 0.7, 0.35).unwrap().to_bits()
    );
    let o64 = margules_gibbs_excess_u(
        m(1.3_f32 as f64, 0.05_f32 as f64),
        m(0.7_f32 as f64, 0.04_f32 as f64),
        m(0.35_f32 as f64, 0.01_f32 as f64),
    )
    .unwrap();
    assert_eq!(o.std_dev, o64.std_dev as f32);
}

#[test]
fn near_limit_warning_names_the_input() {
    let o = margules_gibbs_excess_u(m(1.0, 0.1), m(1.0, 0.1), m(0.98, 0.02)).unwrap();
    let w = o.warning.unwrap();
    assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "x1"));
    let o = margules_gibbs_excess_u(m(1.0, 0.1), m(1.0, 0.1), m(0.5, 0.02)).unwrap();
    assert!(o.warning.is_none());
    // a nominal value outside the range is an error as in the plain call
    assert!(matches!(
        margules_gibbs_excess_u(m(1.0, 0.1), m(1.0, 0.1), m(1.5, 0.02)),
        Err(UncertainError::Plain(_))
    ));
    let o = dhll_ln_gamma_u(m(1.2, 0.1), 1, 1, m(0.01, 0.01)).unwrap();
    assert_eq!(o.warning.unwrap().input, "ionic_strength");
    assert_eq!(
        format!("{}", o.warning.unwrap()),
        "near_limit: ionic_strength"
    );
    let o = davies_ln_gamma_u(m(0.3, 0.2), 1, 1, m(0.5, 0.01)).unwrap();
    assert_eq!(o.warning.unwrap().input, "a");
}

#[test]
fn bad_std_dev_and_correlation() {
    assert!(Measured::new(1.0, f64::NAN).is_err());
    assert!(Measured::new(1.0, f64::INFINITY).is_err());
    assert_eq!(
        format!("{}", Measured::new(1.0, -1.0).unwrap_err()),
        "std_dev is negative, infinite or NaN"
    );
    let e = margules_gibbs_excess_propagate(X, [0.1, -0.1, 0.1], None).unwrap_err();
    assert_eq!(e, UncertainError::BadStdDev { input: "a21" });
    let mut r = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    assert!(margules_gibbs_excess_propagate(X, S, Some(&r)).is_ok());
    r[0][1] = 0.5;
    assert!(matches!(
        margules_gibbs_excess_propagate(X, S, Some(&r)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    r[1][0] = 0.5;
    r[2][2] = 2.0;
    assert!(matches!(
        margules_gibbs_excess_propagate(X, S, Some(&r)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    let bad = [[1.0, 0.9, -0.9], [0.9, 1.0, 0.9], [-0.9, 0.9, 1.0]];
    assert!(matches!(
        margules_gibbs_excess_propagate(X, S, Some(&bad)),
        Err(UncertainError::BadCorrelation { .. })
    ));
}

#[test]
fn van_laar_zero_parameters_have_no_slope() {
    // uncertain a12, a21 at the point: all outputs unavailable, naming the input
    let o = van_laar_ln_gamma_u(m(0.0, 0.1), m(0.0, 0.1), m(0.5, 0.0)).unwrap();
    for f in o {
        assert!(f.unwrap_err().reason.contains("a12"));
    }
    // within 2 standard deviations of the point
    let o = van_laar_ln_gamma_u(m(0.1, 0.1), m(0.15, 0.1), m(0.5, 0.0)).unwrap();
    assert!(o[0].is_err() && o[1].is_err());
    assert!(matches!(
        van_laar_gibbs_excess_u(m(0.1, 0.1), m(0.15, 0.1), m(0.5, 0.0)),
        Err(UncertainError::Unavailable(_))
    ));
    // only x1 uncertain: normal result, std_dev 0 and the plain value
    let o = van_laar_ln_gamma_u(m(0.0, 0.0), m(0.0, 0.0), m(0.5, 0.1)).unwrap();
    assert_eq!(o[0].unwrap().std_dev, 0.0);
    let o = van_laar_stability_u(m(0.0, 0.0), m(0.0, 0.0), m(0.5, 0.1)).unwrap();
    assert_eq!((o.value, o.std_dev), (1.0, 0.0));
    // all exact: plain value, std_dev 0
    let o = van_laar_gibbs_excess_u(m(0.0, 0.0), m(0.0, 0.0), m(0.5, 0.0)).unwrap();
    assert_eq!((o.value, o.std_dev), (0.0, 0.0));
    // _propagate promises the full gradient: unavailable also with exact inputs
    let p = van_laar_ln_gamma_propagate([0.0, 0.0, 0.5], [0.0; 3], None).unwrap();
    assert!(p[0].is_err() && p[1].is_err());
    // far from the point the result is normal
    let o = van_laar_ln_gamma_u(m(1.0, 0.1), m(2.0, 0.1), m(0.5, 0.0)).unwrap();
    assert!(o[0].is_ok());
}

#[test]
fn zero_ionic_strength_and_molality() {
    let e = dhll_ln_gamma_u(m(1.2, 0.1), 1, 1, m(0.0, 0.1)).unwrap_err();
    assert!(matches!(e, UncertainError::Unavailable(u) if u.reason.contains("ionic_strength")));
    let o = dhll_ln_gamma_u(m(1.2, 0.1), 1, 1, m(0.0, 0.0)).unwrap();
    assert_eq!((o.value, o.std_dev), (0.0, 0.0));
    assert!(edh_ln_gamma_u(m(1.2, 0.1), m(1.5, 0.1), 1, 1, m(0.0, 0.1)).is_err());
    assert!(davies_ln_gamma_propagate([1.2, 0.0], [0.0, 0.0], 1, 1, None).is_err());
    let salt = PitzerSaltU {
        a_phi: m(0.39, 0.01),
        beta0: m(0.0765, 0.01),
        beta1: m(0.2664, 0.01),
        c_phi: m(0.00127, 0.0),
        alpha: m(2.0, 0.0),
        z_m: 1,
        z_x: 1,
        nu_m: 1,
        nu_x: 1,
    };
    assert!(pitzer_ln_gamma_u(&salt, m(0.0, 0.1)).is_err());
    assert!(pitzer_osmotic_coefficient_u(&salt, m(0.0, 0.1)).is_err());
    // molality exact 0: parameters have slope 0
    let o = pitzer_osmotic_coefficient_u(&salt, m(0.0, 0.0)).unwrap();
    assert_eq!((o.value, o.std_dev), (1.0, 0.0));
    // nominal above 0: normal result with near_limit
    let o = pitzer_ln_gamma_u(&salt, m(0.05, 0.1)).unwrap();
    assert_eq!(o.warning.unwrap().input, "molality");
    assert!(o.std_dev.is_finite());
}

#[test]
fn electrolyte_derivatives_match_central_differences() {
    let x = [1.17, 1.5, 0.3];
    let s = [0.02, 0.1, 0.03];
    let p = edh_ln_gamma_propagate(x, s, 2, 1, None).unwrap();
    let f = |v: &[f64; 3]| edh_ln_gamma(v[0], v[1], 2, 1, v[2]).unwrap();
    for i in 0..3 {
        close(p.gradient[i], fd(&f, &x, i), 1e-7);
    }
    let x2 = [1.17, 0.3];
    for (k, plain) in [dhll_ln_gamma::<f64>, davies_ln_gamma::<f64>]
        .iter()
        .enumerate()
    {
        let p = if k == 0 {
            dhll_ln_gamma_propagate(x2, [0.01, 0.02], 2, 1, None).unwrap()
        } else {
            davies_ln_gamma_propagate(x2, [0.01, 0.02], 2, 1, None).unwrap()
        };
        let f = |v: &[f64; 2]| plain(v[0], 2, 1, v[1]).unwrap();
        for i in 0..2 {
            close(p.gradient[i], fd(&f, &x2, i), 1e-7);
        }
        let u = if k == 0 {
            dhll_ln_gamma_u(m(1.17, 0.01), 2, 1, m(0.3, 0.02)).unwrap()
        } else {
            davies_ln_gamma_u(m(1.17, 0.01), 2, 1, m(0.3, 0.02)).unwrap()
        };
        assert_eq!(u.value.to_bits(), plain(1.17, 2, 1, 0.3).unwrap().to_bits());
        close(u.std_dev, p.output.std_dev, 1e-15);
    }
    // Pitzer, both outputs
    let v = [0.39, 0.0765, 0.2664, 0.00127, 2.0, 0.8];
    let sd = [0.01, 0.005, 0.01, 0.0002, 0.0, 0.02];
    for which in 0..2 {
        let (p, plain): (_, fn(&PitzerSalt<f64>, f64) -> _) = if which == 0 {
            (
                pitzer_ln_gamma_propagate(v, sd, 1, 1, 1, 1, None).unwrap(),
                pitzer_ln_gamma,
            )
        } else {
            (
                pitzer_osmotic_coefficient_propagate(v, sd, 1, 1, 1, 1, None).unwrap(),
                pitzer_osmotic_coefficient,
            )
        };
        let f = |w: &[f64; 6]| {
            let salt = PitzerSalt {
                a_phi: w[0],
                beta0: w[1],
                beta1: w[2],
                c_phi: w[3],
                alpha: w[4],
                z_m: 1,
                z_x: 1,
                nu_m: 1,
                nu_x: 1,
            };
            plain(&salt, w[5]).unwrap()
        };
        for i in 0..6 {
            close(p.gradient[i], fd(&f, &v, i), 1e-6);
        }
    }
}

/// Fixed-seed generator (xorshift) with normal deviates (Box-Muller).
struct Rng(u64);
impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 11) as f64 + 0.5) / (1u64 << 53) as f64
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (self.uniform(), self.uniform());
        (-2.0 * a.ln()).sqrt() * (2.0 * core::f64::consts::PI * b).cos()
    }
}

fn mc_std(f: &dyn Fn(f64, f64, f64) -> f64, mean: [f64; 3], s: [f64; 3], rho_01: f64) -> f64 {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let (mut sum, mut sq, n) = (0.0, 0.0, 200_000);
    for _ in 0..n {
        let (z0, z1, z2) = (rng.normal(), rng.normal(), rng.normal());
        let w1 = rho_01 * z0 + (1.0 - rho_01 * rho_01).sqrt() * z1;
        let y = f(
            mean[0] + s[0] * z0,
            mean[1] + s[1] * w1,
            mean[2] + s[2] * z2,
        );
        sum += y;
        sq += y * y;
    }
    let mu = sum / f64::from(n);
    (sq / f64::from(n) - mu * mu).sqrt()
}

#[test]
fn monte_carlo_agrees_with_correlated_inputs() {
    let s = [0.02, 0.03, 0.01];
    let rho = 0.6;
    let r = [[1.0, rho, 0.0], [rho, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let funcs: [(
        &dyn Fn(f64, f64, f64) -> f64,
        fn(
            [f64; 3],
            [f64; 3],
            Option<&[[f64; 3]; 3]>,
        ) -> Result<ricemath_activity::uncertain::Propagated<f64, 3>, UncertainError>,
    ); 3] = [
        (
            &|a, b, x| margules_gibbs_excess(a, b, x).unwrap(),
            margules_gibbs_excess_propagate,
        ),
        (
            &|a, b, x| van_laar_gibbs_excess(a, b, x).unwrap(),
            van_laar_gibbs_excess_propagate,
        ),
        (
            &|a, b, x| margules_stability(a, b, x).unwrap(),
            margules_stability_propagate,
        ),
    ];
    for (plain, prop) in funcs {
        let p = prop(X, s, Some(&r)).unwrap();
        let mc = mc_std(plain, X, s, rho);
        assert!(
            (p.output.std_dev / mc - 1.0).abs() < 0.02,
            "{} vs {mc}",
            p.output.std_dev
        );
        // the correlation changes the answer
        let q = prop(X, s, None).unwrap();
        assert!((q.output.std_dev - p.output.std_dev).abs() > 1e-6);
    }
    let salt_mc = |a: f64, b: f64, i: f64| edh_ln_gamma(a, b, 1, 1, i).unwrap();
    let p = edh_ln_gamma_propagate([1.17, 1.5, 0.3], [0.02, 0.1, 0.03], 1, 1, None).unwrap();
    let mc = mc_std(&salt_mc, [1.17, 1.5, 0.3], [0.02, 0.1, 0.03], 0.0);
    assert!((p.output.std_dev / mc - 1.0).abs() < 0.02);
    let dx = |a: f64, b: f64, x: f64| van_laar_ln_gamma(a, b, x).unwrap()[0];
    let p = van_laar_ln_gamma_propagate(X, s, Some(&r)).unwrap()[0].unwrap();
    assert!((p.output.std_dev / mc_std(&dx, X, s, rho) - 1.0).abs() < 0.02);
}
