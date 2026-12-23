//! Tests of the `_u` and `_propagate` forms: bits, derivatives, warnings, unavailable outputs,
//! correlation and a fixed-seed Monte Carlo run.

use ricemath_activity::electrolyte::PitzerSalt;
use ricemath_activity::uncertain::{Measured, UncertainError, WarningKind};
use ricemath_activity::uncertain_binary::*;
use ricemath_activity::uncertain_electrolyte::*;
use ricemath_activity::{
    davies_ln_gamma_plain_check as _unused, margules_gibbs_excess, margules_ln_gamma,
};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}
