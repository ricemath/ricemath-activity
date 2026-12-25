//! Coverage of the UNIFAC functions in the Ada folder.
//!
//! The C header names each UNIFAC function. Each one must have a function in
//! `ada/src/ricemath_activity-unifac.ads` (or `-unifac_support.ads` for the work length),
//! under the Ada name listed in `ADA_NAMES`. The `_f32` forms need no entry: the Ada
//! package is generic over `Real`, so one function serves `Float` and `Long_Float`.

use std::fs;
use std::path::Path;

/// C name (without the `rm_activity_` prefix) and the Ada function name.
const ADA_NAMES: [(&str, &str); 5] = [
    ("unifac_ln_gamma", "Unifac_Ln_Gamma"),
    ("unifac_gibbs_excess", "Unifac_Gibbs_Excess"),
    ("unifac_dortmund_ln_gamma", "Dortmund_Ln_Gamma"),
    ("unifac_dortmund_gibbs_excess", "Dortmund_Gibbs_Excess"),
    ("unifac_work_len", "Unifac_Work_Len"),
];

/// Reason for the Ada exceptions.
const REASON: &str =
    "the Ada package has no temperature-derivative or enthalpy solver; the Ada page names this";

/// C names that are not checked here, each with its reason.
const EXCEPTIONS: [(&str, &str); 8] = [
    ("unifac_ln_gamma_dt", REASON),
    ("unifac_ln_gamma_dn", REASON),
    ("unifac_excess_enthalpy", REASON),
    ("unifac_dortmund_ln_gamma_dt", REASON),
    ("unifac_dortmund_ln_gamma_dn", REASON),
    ("unifac_dortmund_excess_enthalpy", REASON),
    ("unifac_dt_work_len", REASON),
    ("unifac_dn_work_len", REASON),
];

/// Ada names that must be found in the given Ada source text.
fn missing_in(ada_text: &str, names: &[(&str, &str)]) -> Vec<String> {
    let lower = ada_text.to_ascii_lowercase();
    names
        .iter()
        .filter(|(_, ada)| !lower.contains(&format!("function {}", ada.to_ascii_lowercase())))
        .map(|(c, _)| format!("rm_activity_{c}"))
        .collect()
}

/// C function names with the `unifac` prefix, without `_f32` forms.
fn header_unifac_names(header: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for part in header.split("rm_activity_unifac").skip(1) {
        if !part.starts_with('_') {
            continue; // a type name such as rm_activity_unifac, not a function
        }
        let end = part
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(part.len());
        let name = format!("unifac{}", &part[..end]);
        if !name.ends_with("_f32") && !found.contains(&name) {
            found.push(name);
        }
    }
    found
}

fn read(rel: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

#[test]
fn every_header_unifac_function_has_an_ada_function() {
    let header = read("capi/include/ricemath_activity.h");
    let ada = format!(
        "{}\n{}",
        read("ada/src/ricemath_activity-unifac.ads"),
        read("ada/src/ricemath_activity-unifac_support.ads")
    );
    let mut missing = Vec::new();
    for c in header_unifac_names(&header) {
        let known = ADA_NAMES.iter().any(|(n, _)| *n == c);
        let excepted = EXCEPTIONS.iter().any(|(n, _)| *n == c);
        if !known && !excepted {
            missing.push(format!("rm_activity_{c}"));
        }
    }
    assert!(missing.is_empty(), "no Ada entry for: {missing:?}");
    let not_in_ada = missing_in(&ada, &ADA_NAMES);
    assert!(not_in_ada.is_empty(), "Ada folder lacks: {not_in_ada:?}");
}

#[test]
fn a_copy_without_one_function_names_it() {
    let ada = format!(
        "{}\n{}",
        read("ada/src/ricemath_activity-unifac.ads"),
        read("ada/src/ricemath_activity-unifac_support.ads")
    );
    let full = missing_in(&ada, &ADA_NAMES);
    assert!(full.is_empty(), "the full Ada folder lacks: {full:?}");
    let cut = ada.replace("function Dortmund_Gibbs_Excess", "function Removed_Name");
    let missing = missing_in(&cut, &ADA_NAMES);
    assert_eq!(
        missing,
        vec!["rm_activity_unifac_dortmund_gibbs_excess".to_string()]
    );
}

#[test]
fn header_names_are_read_without_f32_forms() {
    let names = header_unifac_names(
        "int32_t rm_activity_unifac_ln_gamma(x); int32_t rm_activity_unifac_ln_gamma_f32(y);",
    );
    assert_eq!(names, vec!["unifac_ln_gamma".to_string()]);
}
