//! Boundary checks for the four mutations listed in `docs/mutants/6-binary-unifac.md`.
//!
//! The four mutations are equivalent (see the document). Rows 4 and 5 check normal-range and
//! `f32` inputs; these tests add `f64` subnormal parameters next to a zero parameter, and UNIFAC
//! mixtures whose group fractions do not depend on composition, where the sign of the summed
//! group amounts is the only thing the mutation changes.
use ricemath_activity::binary::{van_laar_gibbs_excess, van_laar_ln_gamma, van_laar_ln_gamma_dx};
use ricemath_activity::{Error, Groups, Interaction, unifac_gibbs_excess, unifac_ln_gamma};

const TINY: f64 = f64::MIN_POSITIVE / 4.0;

#[test]
fn van_laar_subnormal_beside_zero_is_rejected() {
    // Given `f64` inputs where one parameter is zero and the other is the smallest subnormal or
    // a subnormal of either sign, when the three van Laar functions run, then each returns
    // `InvalidInput` named `a21`, so the zero branch never sees a pair with exactly one zero.
    let tiny = f64::from_bits(1);
    for other in [tiny, -tiny, TINY, -TINY] {
        for (a12, a21) in [(0.0, other), (other, 0.0), (-0.0, other), (other, -0.0)] {
            for x1 in [0.0_f64, tiny, 0.5, 1.0] {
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
fn van_laar_equal_subnormal_parameters_are_not_the_zero_branch() {
    // Given two equal same-sign subnormal parameters (nonzero, so the zero branch is not taken),
    // when x1 is a pure endpoint, then ln gamma of the dilute component equals its parameter
    // bit for bit and gE is zero (exact van Laar limits).
    for a in [TINY, -TINY] {
        assert_eq!(
            van_laar_ln_gamma(a, a, 1.0).unwrap()[1].to_bits(),
            a.to_bits()
        );
        assert_eq!(
            van_laar_ln_gamma(a, a, 0.0).unwrap()[0].to_bits(),
            a.to_bits()
        );
        for x1 in [0.0_f64, 1.0] {
            assert_eq!(van_laar_gibbs_excess(a, a, x1).unwrap(), 0.0);
        }
    }
}

#[test]
fn unifac_identical_components_have_no_excess() {
    // Given two components built from the same groups in the same counts, when UNIFAC runs at
    // several compositions, then each ln gamma and gE are zero within rounding (an ideal pair).
    let groups = Groups::new(
        2,
        3,
        &[1.0, 2.0, 0.5],
        &[1.0, 1.5, 0.75],
        &[0, 1, 2],
        &[2.0, 1.0, 3.0, 2.0, 1.0, 3.0],
    )
    .unwrap();
    let a = [0.0, 50.0, -20.0, 80.0, 0.0, 10.0, 30.0, -40.0, 0.0];
    let psi = Interaction::new(3, &a, &[], &[], &[]).unwrap();
    let mut work = [0.0; 64];
    for x in [[0.5, 0.5], [0.25, 0.75], [3.0, 1.0], [1.0, 0.0_f64]] {
        let mut out = [1.0_f64; 2];
        unifac_ln_gamma(&groups, &psi, 320.0, &x, &mut work, &mut out).unwrap();
        assert!(out[0].abs() < 1e-14 && out[1].abs() < 1e-14, "{out:?}");
        let ge = unifac_gibbs_excess(&groups, &psi, 320.0, &x, &mut work).unwrap();
        assert!(ge.abs() < 1e-14, "{ge}");
    }
}

#[test]
fn unifac_one_group_mixture_has_no_residual_part() {
    // Given two components that each have only the same single group type (counts 1 and 2),
    // when UNIFAC runs, then the group fraction is 1 in every mixture, the residual part is
    // zero, and only the combinatorial part (which has no temperature) is left: the result at
    // 300 K has the same bits as the result at 400 K.
    let groups = Groups::new(2, 1, &[1.0], &[1.0], &[0], &[1.0, 2.0]).unwrap();
    let psi = Interaction::new(1, &[0.0], &[], &[], &[]).unwrap();
    let mut work = [0.0; 64];
    for x in [[0.5, 0.5], [0.1, 0.9], [0.0, 1.0]] {
        let (mut o0, mut o1) = ([1.0; 2], [2.0; 2]);
        unifac_ln_gamma(&groups, &psi, 300.0, &x, &mut work, &mut o0).unwrap();
        unifac_ln_gamma(&groups, &psi, 400.0, &x, &mut work, &mut o1).unwrap();
        assert_eq!(o0.map(f64::to_bits), o1.map(f64::to_bits));
    }
}
