//! Tests that pin boundary and scaling behaviour of `vle`, `binary` and `unifac`.
use ricemath_activity::vle::dew_pressure;
use ricemath_activity::{
    Error, Groups, Interaction, unifac_ln_gamma, van_laar_gibbs_excess, van_laar_ln_gamma,
};

fn sign_error() -> Error {
    Error::InvalidInput {
        name: "a21",
        reason: "parameters must both be zero or nonzero with the same sign",
    }
}

#[test]
fn van_laar_rejects_one_zero_parameter_with_any_sign() {
    for (a12, a21) in [
        (0.0, -1.0),
        (-1.0, 0.0),
        (0.0, 1.0),
        (1.0, 0.0),
        (1.0, -1.0),
    ] {
        for x1 in [0.0, 0.3, 1.0] {
            assert_eq!(van_laar_ln_gamma(a12, a21, x1), Err(sign_error()));
            assert_eq!(van_laar_gibbs_excess(a12, a21, x1), Err(sign_error()));
        }
    }
    assert_eq!(van_laar_ln_gamma(0.0, 0.0, 0.5), Ok([0.0, 0.0]));
    assert_eq!(van_laar_gibbs_excess(0.0, 0.0, 0.5), Ok(0.0));
}

#[test]
fn dew_pressure_ideal_start_and_unnormalized_y() {
    // y is given as amounts with sum 4; ideal start p = 1 / (0.25/2 + 0.75/4) = 3.2.
    let (psat, y) = ([2.0, 4.0], [1.0, 3.0]);
    let mut seen: Vec<Vec<f64>> = Vec::new();
    let gamma = |x: &[f64], lg: &mut [f64]| {
        seen.push(x.to_vec());
        lg.fill(0.0);
        Ok(())
    };
    let (mut work, mut x) = ([0.0; 2], [0.0; 2]);
    let p = dew_pressure(&psat, &y, gamma, &mut work, &mut x).unwrap();
    assert_eq!(seen.len(), 1, "converges at the first step");
    for (got, want) in seen[0].iter().zip([0.4, 0.6]) {
        assert!((got - want).abs() < 1e-14, "{got} {want}");
    }
    assert!((p - 3.2).abs() < 1e-14);
    for (got, want) in x.iter().zip([0.4, 0.6]) {
        assert!((got - want).abs() < 1e-14, "{got} {want}");
    }
}

#[test]
fn dew_pressure_output_uses_gamma_in_denominator() {
    // Constant gamma = (2, 4): x_i = (y_i p) / (gamma_i psat_i).
    let (psat, y) = ([3.0, 5.0], [0.5, 0.5]);
    let gamma = |_: &[f64], lg: &mut [f64]| {
        lg[0] = 2.0_f64.ln();
        lg[1] = 4.0_f64.ln();
        Ok(())
    };
    let (mut work, mut x) = ([0.0; 2], [0.0; 2]);
    let p = dew_pressure(&psat, &y, gamma, &mut work, &mut x).unwrap();
    let want_p = 1.0 / (0.5 / 6.0 + 0.5 / 20.0);
    assert!((p - want_p).abs() < 1e-12 * want_p);
    assert!((x[0] - 0.5 * want_p / 6.0).abs() < 1e-12);
    assert!((x[1] - 0.5 * want_p / 20.0).abs() < 1e-12);
}

#[test]
fn unifac_amounts_are_normalized_by_their_sum() {
    let r = [0.9, 0.67, 1.0];
    let q = [0.85, 0.54, 1.2];
    let nu = [2.0, 4.0, 0.0, 1.0, 1.0, 1.0, 0.0, 2.0, 2.0];
    let groups = Groups::new(3, 2, &r, &q, &[0, 0, 1], &nu).unwrap();
    let psi = Interaction::new(2, &[], &[0.0, -200.0, 100.0, 0.0], &[], &[]).unwrap();
    let (mut work, mut a, mut b) = ([0.0; 12], [0.0_f64; 3], [0.0_f64; 3]);
    unifac_ln_gamma(&groups, &psi, 330.0, &[0.2, 0.3, 0.5], &mut work, &mut a).unwrap();
    unifac_ln_gamma(&groups, &psi, 330.0, &[2.0, 3.0, 5.0], &mut work, &mut b).unwrap();
    for (u, v) in a.iter().zip(b) {
        assert!((u - v).abs() < 1e-13, "{u} {v}");
    }
}
