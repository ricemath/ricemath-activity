//! Checks the documented COBOL calls for the functions added to language coverage.

use std::{fs, path::Path};

const FUNCTIONS: [&str; 13] = [
    "nrtl_ln_gamma_dn",
    "regular_flory_huggins_ln_gamma_dn",
    "regular_ln_gamma_dn",
    "unifac_dn_work_len",
    "unifac_dortmund_excess_enthalpy",
    "unifac_dortmund_ln_gamma_dn",
    "unifac_dortmund_ln_gamma_dt",
    "unifac_dt_work_len",
    "unifac_excess_enthalpy",
    "unifac_ln_gamma_dn",
    "unifac_ln_gamma_dt",
    "uniquac_ln_gamma_dn",
    "version",
];

#[test]
fn given_cobol_when_read_then_each_function_has_a_public_call() -> std::io::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("cobol").is_dir() {
        assert!(!root.join(".git").exists());
        return Ok(());
    }
    let page = fs::read_to_string(root.join("cobol/README.md"))?;
    for name in FUNCTIONS {
        let heading = format!("### {name}\n");
        let section = page
            .split_once(&heading)
            .map(|(_, rest)| rest)
            .and_then(|rest| rest.split("\n### ").next());
        let section = section.unwrap_or("");
        assert!(
            section.contains(&format!("CALL \"rm_activity_{name}\"")),
            "{name}"
        );
        assert!(section.contains("**Inputs:**"), "{name}");
        assert!(section.contains("**Result:**"), "{name}");
    }
    Ok(())
}

#[test]
fn given_generated_gaps_when_read_then_task_functions_are_absent() -> std::io::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("cobol").is_dir() {
        assert!(!root.join(".git").exists());
        return Ok(());
    }
    let gaps = fs::read_to_string(root.join("tools/language_gaps/cobol.txt"))?;
    for name in FUNCTIONS {
        assert!(!gaps.lines().any(|line| line == name), "{name}");
    }
    Ok(())
}
