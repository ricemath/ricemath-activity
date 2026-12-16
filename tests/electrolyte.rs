//! Electrolyte models against mpmath values (`tools/oracle/gen_electrolyte.py`).

use ricemath_activity::Error;
use ricemath_activity::electrolyte::{
    PITZER_B, PitzerSalt, davies_ln_gamma, dhll_ln_gamma, edh_ln_gamma, pitzer_ln_gamma,
    pitzer_osmotic_coefficient,
};

const TABLE: &str = include_str!("data/electrolyte.tsv");

fn charge(v: f64) -> u32 {
    format!("{v}").parse().unwrap()
}

fn salt(a: &[f64]) -> PitzerSalt<f64> {
    assert!((a[5] - PITZER_B).abs() < 1e-15);
    PitzerSalt {
        a_phi: a[0],
        beta0: a[1],
        beta1: a[2],
        c_phi: a[3],
        alpha: a[4],
        z_m: charge(a[6]),
        z_x: charge(a[7]),
        nu_m: charge(a[8]),
        nu_x: charge(a[9]),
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
    let mut seen = [0_usize; 5];
    let names = [
        "dhll_ln_gamma",
        "edh_ln_gamma",
        "davies_ln_gamma",
        "pitzer_ln_gamma",
        "pitzer_osmotic_coefficient",
    ];
    for line in TABLE.lines() {
        if line.starts_with('#') || line.starts_with("function") {
            continue;
        }
        let mut f = line.split('\t');
        let name = f.next().unwrap();
        let args: Vec<f64> = f
            .next()
            .unwrap()
            .split(',')
            .map(|v| v.parse().unwrap())
            .collect();
        let want: f64 = f.next().unwrap().parse().unwrap();
        let got = call(name, &args).unwrap();
        let tol = 1e-12 * want.abs().max(1.0);
        assert!(
            (got - want).abs() <= tol,
            "{name} {args:?}: {got} != {want}"
        );
        seen[names.iter().position(|&n| n == name).unwrap()] += 1;
    }
    assert!(seen.iter().all(|&n| n > 0), "{seen:?}");
}

fn nacl_like() -> PitzerSalt<f64> {
    PitzerSalt {
        a_phi: 0.39,
        beta0: 0.1,
        beta1: 0.2,
        c_phi: 0.0,
        alpha: 2.0,
        z_m: 1,
        z_x: 1,
        nu_m: 1,
        nu_x: 1,
    }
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
    invalid(
        edh_ln_gamma(1.0, 1.0, 1, 1, f64::INFINITY),
        "ionic_strength",
    );
    invalid(davies_ln_gamma(-1.0, 1, 1, 0.1), "a");
    invalid(davies_ln_gamma(1.0, 1, 1, f64::NAN), "ionic_strength");

    let good = nacl_like();
    let cases = [
        (PitzerSalt { a_phi: 0.0, ..good }, "a_phi"),
        (
            PitzerSalt {
                beta0: f64::NAN,
                ..good
            },
            "beta0",
        ),
        (
            PitzerSalt {
                beta1: f64::INFINITY,
                ..good
            },
            "beta1",
        ),
        (
            PitzerSalt {
                c_phi: f64::NAN,
                ..good
            },
            "c_phi",
        ),
        (PitzerSalt { alpha: 0.0, ..good }, "alpha"),
        (PitzerSalt { z_m: 0, ..good }, "z_m"),
        (PitzerSalt { z_x: 0, ..good }, "z_x"),
        (PitzerSalt { nu_m: 0, ..good }, "nu_m"),
        (PitzerSalt { nu_x: 0, ..good }, "nu_x"),
        (PitzerSalt { nu_x: 2, ..good }, "nu_x"),
    ];
    for (bad, name) in cases {
        invalid(pitzer_ln_gamma(&bad, 1.0), name);
        invalid(pitzer_osmotic_coefficient(&bad, 1.0), name);
    }
    invalid(pitzer_ln_gamma(&good, -1.0), "molality");
    invalid(pitzer_osmotic_coefficient(&good, f64::NAN), "molality");
}

#[test]
fn overflow_is_no_value_and_extremes_do_not_panic() {
    assert!(matches!(
        dhll_ln_gamma(f64::MAX, 3, 3, 4.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        dhll_ln_gamma(1e30_f32, 3, 3, 1e30),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        pitzer_ln_gamma(&nacl_like(), f64::MAX),
        Err(Error::NoValue { .. })
    ));
    let _ = dhll_ln_gamma(1.0, u32::MAX, u32::MAX, f64::MAX);
    let _ = pitzer_osmotic_coefficient(&nacl_like(), f64::MIN_POSITIVE);
}

#[test]
fn f32_is_the_rounded_f64_result() {
    let (a, i) = (1.17_f32, 0.3_f32);
    let wide = davies_ln_gamma(f64::from(a), 2, 1, f64::from(i)).unwrap();
    let narrow = davies_ln_gamma(a, 2, 1, i).unwrap();
    assert!((f64::from(narrow) - wide).abs() <= f64::from(f32::EPSILON) * wide.abs());
}
