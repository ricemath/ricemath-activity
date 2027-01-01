//! The remaining activity models document why independent uncertainty forms are unsuitable.
#![cfg(test)]

use std::fs;
use std::path::Path;

const FUNCTIONS: [(&str, &str); 19] = [
    ("derivatives_n", "wilson_ln_gamma_dn"),
    ("derivatives_t", "nrtl_ln_gamma_dt"),
    ("derivatives_t", "uniquac_ln_gamma_dt"),
    ("derivatives_t", "wilson_ln_gamma_dt"),
    ("nrtl", "nrtl_ln_gamma"),
    ("nrtl", "nrtl_ln_gamma_dn"),
    ("regular", "regular_flory_huggins_ln_gamma"),
    ("regular", "regular_flory_huggins_ln_gamma_dn"),
    ("regular", "regular_ln_gamma"),
    ("regular", "regular_ln_gamma_dn"),
    ("unifac", "unifac_ln_gamma"),
    ("unifac_derivatives", "unifac_dortmund_ln_gamma_dn"),
    ("unifac_derivatives", "unifac_dortmund_ln_gamma_dt"),
    ("unifac_derivatives", "unifac_ln_gamma_dn"),
    ("unifac_derivatives", "unifac_ln_gamma_dt"),
    ("unifac_dortmund", "unifac_dortmund_ln_gamma"),
    ("uniquac", "uniquac_ln_gamma"),
    ("uniquac", "uniquac_ln_gamma_dn"),
    ("wilson", "wilson_ln_gamma"),
];

#[test]
fn given_named_functions_when_marks_are_read_then_each_has_a_reason_without_to_do() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/number-forms");
    if !root.is_dir() {
        eprintln!("skipped: number-form lists are absent from the unpacked package");
        return;
    }
    for (module, name) in FUNCTIONS {
        let text = fs::read_to_string(root.join(format!("{module}.tsv"))).unwrap();
        let mut lines = text.lines();
        let header = lines.next().expect("number-form list has a header");
        let reason_column = header.split('\t').position(|s| s == "reason").unwrap();
        let row = lines
            .find(|line| line.split('\t').next() == Some(name))
            .unwrap_or_else(|| panic!("{module}::{name}: missing number-form row"));
        let reason = row.split('\t').nth(reason_column).unwrap();
        assert!(
            !reason.to_lowercase().contains("to do"),
            "{module}::{name}: unfinished reason: {reason}"
        );
        assert!(
            reason.contains("uncertain: list input, use Monte Carlo of the caller"),
            "{module}::{name}: missing list-input uncertainty reason: {reason}"
        );
    }
}
