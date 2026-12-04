//! Regression tests for mutation boundaries, using exact limits and scaling identities.
use ricemath_activity::nrtl::nrtl_ln_gamma_dn;
use ricemath_activity::{Error, Groups, Interaction, dew_pressure, unifac_ln_gamma};

#[test]
fn nrtl_derivative_checks_the_scratch_boundary() {
    // Given two components, when scratch is one entry short, then reject work.
    let single = Interaction::new(1, &[], &[], &[], &[]).unwrap();
    nrtl_ln_gamma_dn(&single, &[0.0], 300.0, &[1.0], &mut [0.0; 2], &mut [0.0]).unwrap();
    let tau = Interaction::new(2, &[], &[], &[], &[]).unwrap();
    assert!(matches!(
        nrtl_ln_gamma_dn(
            &tau,
            &[0.0; 4],
            300.0,
            &[1.0; 2],
            &mut [0.0; 3],
            &mut [0.0; 4]
        ),
        Err(Error::InvalidInput { name: "work", .. })
    ));
    nrtl_ln_gamma_dn(
        &tau,
        &[0.0; 4],
        300.0,
        &[1.0; 2],
        &mut [0.0; 4],
        &mut [0.0; 4],
    )
    .unwrap();
}

#[test]
fn unifac_large_amounts_preserve_the_identical_component_limit() {
    // Given identical components, when amounts are large, then ln gamma remains exactly zero.
    let groups = Groups::new(2, 1, &[1.0], &[1.0], &[0], &[2.0, 2.0]).unwrap();
    let psi = Interaction::new(1, &[], &[], &[], &[]).unwrap();
    for x in [[1.0, 1.0], [1e200, 1e200]] {
        let mut out = [1.0; 2];
        unifac_ln_gamma(&groups, &psi, 300.0, &x, &mut [0.0; 5], &mut out).unwrap();
        assert_eq!(out.map(f64::to_bits), [0.0_f64.to_bits(); 2]);
    }
}

#[test]
fn dew_pressure_requires_relative_pressure_convergence() {
    // Given a pressure change above 16 eps, when x is already fixed, then evaluate twice.
    let mut calls = 0;
    let logarithm = libm::log(1.0 + 32.0 * f64::EPSILON);
    let p = dew_pressure(
        &[0.125],
        &[1.0],
        |_, lg| {
            calls += 1;
            lg.fill(logarithm);
            Ok(())
        },
        &mut [0.0],
        &mut [0.0],
    )
    .unwrap();
    assert_eq!(calls, 2);
    assert_eq!(p.to_bits(), (0.125 * (1.0 + 32.0 * f64::EPSILON)).to_bits());
}
