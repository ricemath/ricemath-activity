//! Boundary checks supporting the equivalence analysis of four surviving mutations.
use ricemath_activity::binary::{van_laar_gibbs_excess, van_laar_ln_gamma, van_laar_ln_gamma_dx};
use ricemath_activity::{Error, Float, Groups, Interaction, unifac_gibbs_excess, unifac_ln_gamma};

fn check_zero_parameters<T: Float>() {
    for zero in [0.0, -0.0] {
        for other in [0.0, -0.0, 1.0, -1.0] {
            for (a12, a21) in [(zero, other), (other, zero)] {
                for fraction in [0.0, 0.5, 1.0] {
                    let (a12, a21, x) = (T::from_f64(a12), T::from_f64(a21), T::from_f64(fraction));
                    let gamma = van_laar_ln_gamma(a12, a21, x);
                    let energy = van_laar_gibbs_excess(a12, a21, x);
                    let derivative = van_laar_ln_gamma_dx(a12, a21, x);
                    if other == 0.0 {
                        assert_eq!(
                            gamma.unwrap().map(|v| v.to_f64().to_bits()),
                            [0.0_f64.to_bits(); 2]
                        );
                        assert_eq!(energy.unwrap().to_f64().to_bits(), 0.0_f64.to_bits());
                        assert_eq!(
                            derivative.unwrap().map(|v| v.to_f64().to_bits()),
                            [0.0_f64.to_bits(); 2]
                        );
                    } else {
                        assert!(matches!(
                            gamma,
                            Err(Error::InvalidInput { name: "a21", .. })
                        ));
                        assert!(matches!(
                            energy,
                            Err(Error::InvalidInput { name: "a21", .. })
                        ));
                        assert!(matches!(
                            derivative,
                            Err(Error::InvalidInput { name: "a21", .. })
                        ));
                    }
                }
            }
        }
    }
}

#[test]
fn van_laar_zero_branch_is_reached_only_with_two_zero_parameters() {
    // Given signed zero parameters, when either alone is zero, then all three APIs reject a21.
    check_zero_parameters::<f64>();
    check_zero_parameters::<f32>();
}

#[test]
fn van_laar_equal_nonzero_parameters_reach_the_nonideal_branch() {
    // Given equal parameters at equimolar composition, when evaluated, then exact symmetric limits hold.
    for parameter in [1.0_f64, -1.0] {
        assert_eq!(
            van_laar_ln_gamma(parameter, parameter, 0.5)
                .unwrap()
                .map(f64::to_bits),
            [(parameter / 4.0).to_bits(); 2]
        );
        assert_eq!(
            van_laar_gibbs_excess(parameter, parameter, 0.5)
                .unwrap()
                .to_bits(),
            (parameter / 4.0).to_bits()
        );
        assert_eq!(
            van_laar_ln_gamma_dx(parameter, parameter, 0.5)
                .unwrap()
                .map(f64::to_bits),
            [(-parameter).to_bits(), parameter.to_bits()]
        );
    }
}

#[test]
fn unifac_normalization_preserves_the_identical_component_limit_with_absent_groups() {
    // Given identical components and an absent subgroup, when amounts span the finite range,
    // then both public results retain the exact ideal limit, including pure endpoints.
    let groups = Groups::new(
        2,
        2,
        &[1.0, 1.0],
        &[1.0, 1.0],
        &[0, 1],
        &[1.0, 0.0, 1.0, 0.0],
    )
    .unwrap();
    let psi = Interaction::new(2, &[0.0, 1.0, -1.0, 0.0], &[], &[], &[]).unwrap();
    for x in [
        [0.0, 1.0],
        [1.0, 0.0],
        [1.0, 1.0],
        [f64::from_bits(1), f64::from_bits(1)],
        [f64::MAX / 2.0, f64::MAX / 2.0],
    ] {
        let mut work = [0.0; 8];
        let mut out = [1.0; 2];
        unifac_ln_gamma(&groups, &psi, 300.0, &x, &mut work, &mut out).unwrap();
        assert_eq!(out.map(f64::to_bits), [0.0_f64.to_bits(); 2]);
        assert_eq!(
            unifac_gibbs_excess(&groups, &psi, 300.0, &x, &mut work)
                .unwrap()
                .to_bits(),
            0.0_f64.to_bits()
        );
    }
}
