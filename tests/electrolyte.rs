//! Electrolyte models against mpmath values (`tools/oracle/gen_electrolyte.py`).

use ricemath_activity::Error;
use ricemath_activity::electrolyte::{
    PITZER_B, PitzerSalt, davies_ln_gamma, dhll_ln_gamma, edh_ln_gamma, pitzer_ln_gamma,
    pitzer_osmotic_coefficient,
};

const TABLE: &str = include_str!("data/electrolyte.tsv");
/// `a_phi, beta0, beta1, c_phi, alpha, b, z_m, z_x, nu_m, nu_x` of an invented 1-1 salt.
const GOOD: [f64; 10] = [0.39, 0.1, 0.2, 0.0, 2.0, PITZER_B, 1.0, 1.0, 1.0, 1.0];

fn charge(v: f64) -> u32 {
    format!("{v}").parse().unwrap()
}

fn salt(a: &[f64]) -> PitzerSalt<f64> {
    assert!((a[5] - PITZER_B).abs() < 1e-15);
    let [z_m, z_x, nu_m, nu_x] = [a[6], a[7], a[8], a[9]].map(charge);
    let [a_phi, beta0, beta1, c_phi, alpha] = [a[0], a[1], a[2], a[3], a[4]];
    PitzerSalt {
        a_phi,
        beta0,
        beta1,
        c_phi,
        alpha,
        z_m,
        z_x,
        nu_m,
        nu_x,
    }
}

fn call(name: &str, a: &[f64]) -> Result<f64, Error> {
    match name {
        "dhll_ln_gamma" => dhll_ln_gamma(a[0], charge(a[1]), charge(a[2]), a[3]),
        "edh_ln_gamma" => edh_ln_gamma(a[0], a[1], charge(a[2]), charge(a[3]), a[4]),
        "davies_ln_gamma" => davies_ln_gamma(a[0], charge(a[1]), charge(a[2]), a[3]),
        "pitzer_ln_gamma" => pitzer_ln_gamma(&salt(a), a[10]),
        "pitzer_osmotic_coefficient" => pitzer_osmotic_coefficient(&salt(a), a[10]),
        other => panic!("unknown function {other}"),
    }
}

#[test]
fn matches_the_mpmath_values() {
    let mut seen = std::collections::BTreeSet::new();
    let skip = |l: &&str| !l.starts_with('#') && !l.starts_with("function");
    for line in TABLE.lines().filter(skip) {
        let f: Vec<&str> = line.split('\t').collect();
        let args: Vec<f64> = f[1].split(',').map(|v| v.parse().unwrap()).collect();
        let want: f64 = f[2].parse().unwrap();
        let got = call(f[0], &args).unwrap();
        let tol = 1e-12 * want.abs().max(1.0);
        assert!((got - want).abs() <= tol, "{line}: got {got}");
        seen.insert(f[0]);
    }
    assert_eq!(seen.len(), 5, "{seen:?}");
}

fn invalid(r: Result<f64, Error>, want: &str) {
    match r {
        Err(Error::InvalidInput { name, .. }) => assert_eq!(name, want),
        other => panic!("expected InvalidInput {want}, got {other:?}"),
    }
}

#[test]
fn invalid_inputs_give_the_crate_error() {
    invalid(dhll_ln_gamma(0.0, 1, 1, 0.1), "a");
    invalid(dhll_ln_gamma(f64::NAN, 1, 1, 0.1), "a");
    invalid(dhll_ln_gamma(1.0, 0, 1, 0.1), "z_plus");
    invalid(dhll_ln_gamma(1.0, 1, 0, 0.1), "z_minus");
    invalid(dhll_ln_gamma(1.0, 1, 1, -0.1), "ionic_strength");
    invalid(edh_ln_gamma(1.0, -1.0, 1, 1, 0.1), "ba");
    let infinite = edh_ln_gamma(1.0, 1.0, 1, 1, f64::INFINITY);
    invalid(infinite, "ionic_strength");
    invalid(davies_ln_gamma(-1.0, 1, 1, 0.1), "a");
    invalid(davies_ln_gamma(1.0, 1, 1, f64::NAN), "ionic_strength");

    // (position in GOOD, bad value, name in the error)
    let cases = [
        (0, 0.0, "a_phi"),
        (1, f64::NAN, "beta0"),
        (2, f64::INFINITY, "beta1"),
        (3, f64::NAN, "c_phi"),
        (4, 0.0, "alpha"),
        (6, 0.0, "z_m"),
        (7, 0.0, "z_x"),
        (8, 0.0, "nu_m"),
        (9, 0.0, "nu_x"),
        (9, 2.0, "nu_x"),
    ];
    for (at, v, name) in cases {
        let mut a = GOOD;
        a[at] = v;
        invalid(pitzer_ln_gamma(&salt(&a), 1.0), name);
        invalid(pitzer_osmotic_coefficient(&salt(&a), 1.0), name);
    }
    invalid(pitzer_ln_gamma(&salt(&GOOD), -1.0), "molality");
    let nan = pitzer_osmotic_coefficient(&salt(&GOOD), f64::NAN);
    invalid(nan, "molality");
}

#[test]
fn overflow_is_no_value_and_extremes_do_not_panic() {
    let overflows = [
        dhll_ln_gamma(f64::MAX, 3, 3, 4.0),
        dhll_ln_gamma(1e30_f32, 3, 3, 1e30).map(f64::from),
        pitzer_ln_gamma(&salt(&GOOD), f64::MAX),
    ];
    for r in overflows {
        assert!(matches!(r, Err(Error::NoValue { .. })), "{r:?}");
    }
    let _ = dhll_ln_gamma(1.0, u32::MAX, u32::MAX, f64::MAX);
    let _ = pitzer_osmotic_coefficient(&salt(&GOOD), f64::MIN_POSITIVE);
}

#[test]
fn f32_is_the_rounded_f64_result() {
    let (a, i) = (1.17_f32, 0.3_f32);
    let wide = davies_ln_gamma(f64::from(a), 2, 1, f64::from(i)).unwrap();
    let narrow = davies_ln_gamma(a, 2, 1, i).unwrap();
    assert!((f64::from(narrow) - wide).abs() <= f64::from(f32::EPSILON) * wide.abs());
}
