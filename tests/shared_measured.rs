//! The `Measured` type is the shared type of `ricemath-core`: it goes into a `_u` function with no
//! conversion, and `Measured::from_fraction` gives an input with no uncertainty.

use num_core::measured::Measured;
use ricemath_activity::uncertain::{Fraction, UncertainError};
use ricemath_activity::uncertain_binary::margules_ln_gamma_u;

#[test]
fn shared_measured_goes_into_a_u_function() {
    let a = Measured::new(1.0_f64, 0.05).unwrap();
    let b = Measured::new(1.0_f64, 0.05).unwrap();
    let x = Measured::new(0.5_f64, 0.01).unwrap();
    let r = margules_ln_gamma_u(a, b, x).unwrap();
    assert!(r[0].unwrap().std_dev > 0.0);
}

#[test]
fn from_fraction_gives_no_uncertainty() {
    let third = Fraction::new(1, 3).unwrap();
    let m = Measured::<f64>::from_fraction(third).unwrap();
    assert_eq!(m.value().to_bits(), (1.0_f64 / 3.0).to_bits());
    assert_eq!(m.std_dev(), 0.0);
    let r = margules_ln_gamma_u(m, Measured::exact(1.0), Measured::exact(0.5)).unwrap();
    assert!(r[0].is_ok());
}

#[test]
fn bad_std_dev_error_text_is_the_same() {
    fn convert() -> Result<(), UncertainError> {
        Measured::new(1.0_f64, -1.0)?;
        Ok(())
    }
    let e = convert().unwrap_err();
    assert_eq!(e, UncertainError::BadStdDev { input: "" });
    assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
}
