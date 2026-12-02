//! Composition derivatives: generated routes O/S and thermodynamic route P.
mod common;

use ricemath_activity::nrtl::{NRTL_DN_WORK, nrtl_ln_gamma_dn};
use ricemath_activity::Interaction;

#[test]
fn ideal_derivative() {
    let tau = Interaction::new(2, &[0.0_f64; 4], &[], &[], &[]).unwrap();
    let mut out = [1.0; 4];
    nrtl_ln_gamma_dn(&tau, &[0.3; 4], 300.0, &[0.0, 1.0], &mut [0.0; NRTL_DN_WORK * 2], &mut out).unwrap();
    assert!(out.iter().all(|v| *v == 0.0));
}
