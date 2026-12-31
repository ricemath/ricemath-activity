//! Given exact inputs, the retained number forms preserve the plain models and errors.

use ricemath_activity::binary::{margules_stability, margules_stability_ratio};
use ricemath_activity::{
    Error, ExactNumber, Fraction, margules_gibbs_excess, margules_gibbs_excess_ratio,
    margules_ln_gamma_ratio, van_laar_gibbs_excess_ratio,
};

#[test]
fn given_rational_margules_inputs_when_evaluated_then_results_are_exact() {
    assert_eq!(
        margules_gibbs_excess_ratio(1_i32, 2_u32, (1, 3)).unwrap(),
        Fraction::new(8, 27).unwrap()
    );
    for x in [(0, 1), (1, 7), (1, 2), (6, 7), (1, 1)] {
        for (a, b) in [(0_i64, 0_u64), (1, 2), (-2, 3)] {
            let fraction = x.to_f64().unwrap();
            let energy = margules_gibbs_excess_ratio(a, b, x)
                .unwrap()
                .to_f64()
                .unwrap();
            let plain =
                margules_gibbs_excess(a.to_f64().unwrap(), b.to_f64().unwrap(), fraction).unwrap();
            assert!((energy - plain).abs() < 1e-14);
            let stability = margules_stability_ratio(a, b, x).unwrap().to_f64().unwrap();
            let plain =
                margules_stability(a.to_f64().unwrap(), b.to_f64().unwrap(), fraction).unwrap();
            assert!((stability - plain).abs() < 1e-14);
        }
    }
}

#[test]
fn given_invalid_exact_inputs_when_called_then_forms_preserve_errors() {
    assert!(matches!(
        margules_gibbs_excess_ratio(1, 2, (1, 0)),
        Err(Error::InvalidInput { name: "x1", .. })
    ));
    assert!(matches!(
        margules_stability_ratio(1, 2, (3, 2)),
        Err(Error::InvalidInput { name: "x1", .. })
    ));
    assert!(matches!(
        margules_ln_gamma_ratio(9_007_199_254_740_993_i64, 2, (1, 2)),
        Err(Error::InvalidInput { name: "a12", .. })
    ));
    assert_eq!(van_laar_gibbs_excess_ratio(0_i32, 0_u64, (1, 2)), Ok(0.0));
    assert!(matches!(
        van_laar_gibbs_excess_ratio(-1, 1, (1, 2)),
        Err(Error::InvalidInput { name: "a21", .. })
    ));
    // Exact forms retain the integer bit that a rounded f64 input would lose.
    assert_eq!(
        margules_gibbs_excess_ratio(9_007_199_254_740_993_i64, 0, (1, 2)).unwrap(),
        Fraction::new(9_007_199_254_740_993, 8).unwrap()
    );
}
