//! Boundary checks for the four mutations listed in `docs/mutants/5-binary-unifac.md`.
//!
//! The four mutations are equivalent. Row 4 checks the `f64` facts; these tests add the `f32`
//! path of the van Laar functions and the UNIFAC case where a whole subgroup is absent from the
//! mixture, which is where the reversed sum gives a negative zero group fraction.
use ricemath_activity::binary::{van_laar_gibbs_excess, van_laar_ln_gamma, van_laar_ln_gamma_dx};
use ricemath_activity::{Error, Groups, Interaction, unifac_gibbs_excess, unifac_ln_gamma};

#[test]
fn van_laar_f32_one_zero_parameter_is_rejected() {
    // Given `f32` inputs with exactly one zero parameter (either sign of zero), when the three
    // van Laar functions run, then each one rejects the pair as `a21` before the zero branch.
    for other in [f32::MIN_POSITIVE, -f32::MIN_POSITIVE, f32::MAX, -f32::MAX] {
        for (a12, a21) in [(0.0, other), (other, 0.0), (-0.0, other), (other, -0.0)] {
            for x1 in [0.0_f32, 0.5, 1.0] {
                assert!(matches!(
                    van_laar_ln_gamma(a12, a21, x1),
                    Err(Error::InvalidInput { name: "a21", .. })
                ));
                assert!(matches!(
                    van_laar_gibbs_excess(a12, a21, x1),
                    Err(Error::InvalidInput { name: "a21", .. })
                ));
                assert!(matches!(
                    van_laar_ln_gamma_dx(a12, a21, x1),
                    Err(Error::InvalidInput { name: "a21", .. })
                ));
            }
        }
    }
}

#[test]
fn van_laar_f32_two_zeros_give_positive_zero() {
    // Given `f32` parameters that are both zero with any sign, when the three functions run,
    // then each result is positive zero.
    let zero = 0.0_f32.to_bits();
    for (a12, a21) in [(0.0_f32, 0.0), (0.0, -0.0), (-0.0, 0.0), (-0.0, -0.0)] {
        for x1 in [0.0_f32, 0.5, 1.0] {
            assert_eq!(
                van_laar_ln_gamma(a12, a21, x1).unwrap().map(f32::to_bits),
                [zero; 2]
            );
            assert_eq!(van_laar_gibbs_excess(a12, a21, x1).unwrap().to_bits(), zero);
            assert_eq!(
                van_laar_ln_gamma_dx(a12, a21, x1)
                    .unwrap()
                    .map(f32::to_bits),
                [zero; 2]
            );
        }
    }
}

#[test]
fn van_laar_f32_same_sign_parameters_give_the_pure_endpoint_limits() {
    // Given same-sign `f32` parameters that are powers of two, when x1 is a pure endpoint,
    // then ln gamma of the dilute component is its parameter and gE is zero (exact limits).
    for sign in [1.0_f32, -1.0] {
        let (a12, a21) = (sign * 0.5, sign * 2.0);
        assert_eq!(van_laar_ln_gamma(a12, a21, 1.0).unwrap()[1], a21);
        assert_eq!(van_laar_ln_gamma(a12, a21, 0.0).unwrap()[0], a12);
        for x1 in [0.0_f32, 1.0] {
            assert_eq!(van_laar_gibbs_excess(a12, a21, x1).unwrap(), 0.0);
        }
    }
}

#[test]
fn unifac_absent_component_gives_the_pure_component_limit() {
    // Given a mixture where the second component has mole fraction zero, so one subgroup has
    // zero amount in the mixture, when UNIFAC runs, then ln gamma of the present component is
    // positive zero and gE is zero (a pure liquid has no excess property).
    let groups = Groups::new(
        2,
        3,
        &[1.0, 2.0, 0.5],
        &[1.0, 1.5, 0.75],
        &[0, 1, 2],
        &[2.0, 0.0, 1.0, 0.0, 3.0, 0.0],
    )
    .unwrap();
    let a = [0.0, 50.0, -20.0, 80.0, 0.0, 10.0, 30.0, -40.0, 0.0];
    let psi = Interaction::new(3, &a, &[], &[], &[]).unwrap();
    let mut work = [0.0; 64];
    for scale in [1.0, 2.0_f64.powi(-600), 2.0_f64.powi(600)] {
        let x = [scale, 0.0];
        let mut out = [1.0; 2];
        unifac_ln_gamma(&groups, &psi, 320.0, &x, &mut work, &mut out).unwrap();
        assert_eq!(out[0].to_bits(), 0.0_f64.to_bits());
        assert!(out[1].is_finite() && out[1] != 0.0);
        let ge = unifac_gibbs_excess(&groups, &psi, 320.0, &x, &mut work).unwrap();
        assert_eq!(ge, 0.0);
    }
}
