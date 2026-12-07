//! Boundary checks for the four mutations listed in `docs/mutants/4-binary-unifac.md`.
//!
//! The four mutations are equivalent; these tests check the code facts named there.
use ricemath_activity::binary::{van_laar_gibbs_excess, van_laar_ln_gamma, van_laar_ln_gamma_dx};
use ricemath_activity::{Error, Groups, Interaction, unifac_gibbs_excess, unifac_ln_gamma};

const TINY: f64 = f64::MIN_POSITIVE;

#[test]
fn van_laar_one_zero_parameter_is_rejected_before_the_zero_branch() {
    // Given exactly one zero parameter next to the smallest normal value of either sign,
    // when the three van Laar functions run, then each one rejects the pair as `a21`.
    for other in [TINY, -TINY, f64::MAX, -f64::MAX] {
        for (a12, a21) in [(0.0, other), (other, 0.0), (-0.0, other), (other, -0.0)] {
            for x1 in [0.0, 0.25, 1.0] {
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
fn van_laar_smallest_same_sign_parameters_reach_the_nonideal_branch() {
    // Given the smallest normal parameters of one sign, when x1 is a pure endpoint,
    // then ln gamma of the dilute component is its parameter and gE is zero (exact limits).
    for sign in [1.0, -1.0] {
        let (a12, a21) = (sign * TINY, sign * 2.0 * TINY);
        // The zero entry compares by value: a negative parameter gives negative zero.
        assert_eq!(van_laar_ln_gamma(a12, a21, 1.0).unwrap(), [0.0, a21]);
        assert_eq!(van_laar_ln_gamma(a12, a21, 0.0).unwrap(), [a12, 0.0]);
        for x1 in [0.0, 1.0] {
            assert_eq!(van_laar_gibbs_excess(a12, a21, x1).unwrap(), 0.0);
        }
        // At x1 = 1 the derivative of ln gamma_1 is zero: u = 0 there.
        assert_eq!(van_laar_ln_gamma_dx(a12, a21, 1.0).unwrap()[0], 0.0);
    }
}

#[test]
fn van_laar_two_signed_zeros_give_positive_zero() {
    // Given both parameters zero with any sign, when the three functions run at a pure endpoint
    // and inside, then each result is positive zero.
    for (a12, a21) in [(0.0, -0.0), (-0.0, 0.0), (-0.0, -0.0)] {
        for x1 in [0.0, 0.75, 1.0] {
            assert_eq!(
                van_laar_ln_gamma(a12, a21, x1).unwrap().map(f64::to_bits),
                [0.0_f64.to_bits(); 2]
            );
            assert_eq!(
                van_laar_gibbs_excess(a12, a21, x1).unwrap().to_bits(),
                0.0_f64.to_bits()
            );
            assert_eq!(
                van_laar_ln_gamma_dx(a12, a21, x1)
                    .unwrap()
                    .map(f64::to_bits),
                [0.0_f64.to_bits(); 2]
            );
        }
    }
}

#[test]
fn unifac_results_depend_only_on_mole_amount_ratios() {
    // Given two different components and a subgroup absent from the mixture side of one,
    // when the mole amounts are scaled by powers of two, then both public results keep their bits
    // (the residual normalizes group amounts by their weighted sum, so a common factor cancels).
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
    let mut base_out = [0.0_f64; 2];
    let mut work = [0.0; 64];
    let base = [0.25, 0.75];
    unifac_ln_gamma(&groups, &psi, 320.0, &base, &mut work, &mut base_out).unwrap();
    let base_ge = unifac_gibbs_excess(&groups, &psi, 320.0, &base, &mut work).unwrap();
    assert!(base_out.iter().all(|v| v.is_finite() && *v != 0.0));
    for scale in [0.5, 4.0, 2.0_f64.powi(-900), 2.0_f64.powi(900)] {
        let x = base.map(|v| v * scale);
        let mut out = [1.0; 2];
        unifac_ln_gamma(&groups, &psi, 320.0, &x, &mut work, &mut out).unwrap();
        assert_eq!(out.map(f64::to_bits), base_out.map(f64::to_bits));
        assert_eq!(
            unifac_gibbs_excess(&groups, &psi, 320.0, &x, &mut work)
                .unwrap()
                .to_bits(),
            base_ge.to_bits()
        );
    }
}
