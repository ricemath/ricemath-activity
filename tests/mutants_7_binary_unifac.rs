//! Boundary checks for the mutants listed in `docs/mutants/7-binary-unifac.md`.
//!
//! All four mutants are equivalent; these tests pin the facts the document relies on.
use ricemath_activity::Error;
use ricemath_activity::binary::{van_laar_gibbs_excess, van_laar_ln_gamma, van_laar_ln_gamma_dx};

#[test]
fn van_laar_one_zero_parameter_is_rejected_at_composition_ends() {
    // Given exactly one zero parameter, when each van Laar function runs at x1 of 0 or 1,
    // then `InvalidInput` named `a21` returns, so the zero guard never sees a mixed pair.
    for (a12, a21) in [(0.0_f64, 2.0), (2.0, 0.0)] {
        for x1 in [0.0_f64, 1.0] {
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

#[test]
fn van_laar_both_zero_gives_exact_zero() {
    // Given both parameters zero, when the functions run, then every result is exactly zero.
    assert_eq!(van_laar_ln_gamma(0.0_f64, 0.0, 0.3).unwrap(), [0.0, 0.0]);
    assert_eq!(van_laar_gibbs_excess(0.0_f64, 0.0, 0.3).unwrap(), 0.0);
    assert_eq!(van_laar_ln_gamma_dx(0.0_f64, 0.0, 0.3).unwrap(), [0.0, 0.0]);
}
