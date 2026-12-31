//! Given exact inputs, the retained number forms preserve the plain models and errors.

use std::fs;
use std::path::Path;
use std::process::Command;

use ricemath_activity::binary::{margules_stability, margules_stability_ratio};
use ricemath_activity::{
    Error, ExactNumber, Fraction, margules_gibbs_excess, margules_gibbs_excess_ratio,
    margules_ln_gamma_ratio, van_laar_gibbs_excess_ratio,
};

#[test]
fn given_integer_inputs_when_converted_then_unrepresentable_values_are_refused() {
    assert_eq!(
        9_007_199_254_740_992_i64.to_f64(),
        Some(9_007_199_254_740_992.0)
    );
    assert_eq!(9_007_199_254_740_993_i64.to_f64(), None);
    assert_eq!(u64::MAX.to_f64(), None);
    assert_eq!(i32::MIN.to_f64(), Some(-2_147_483_648.0));
    assert_eq!(7_u32.to_f64(), Some(7.0));
    assert_eq!(
        (1, 3).to_f64(),
        Fraction::new(1, 3).and_then(Fraction::to_float)
    );
    assert_eq!((1, 0).to_f64(), None);
}

fn tool(root: &Path, args: &[&str]) -> (bool, String) {
    let run = Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/gen_number_forms.py"))
        .args(args)
        .output()
        .unwrap();
    let text = [run.stdout, run.stderr].concat();
    (
        run.status.success(),
        String::from_utf8_lossy(&text).into_owned(),
    )
}

#[test]
fn given_a_new_function_or_open_cell_when_checked_then_the_tool_names_it() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !here.join("tools").is_dir() || Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipped: repository tool files or python3 are unavailable");
        return;
    }
    let root = std::env::temp_dir().join(format!("rm_number_forms_{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("tools")).unwrap();
    fs::create_dir_all(root.join("src")).unwrap();
    fs::copy(
        here.join("tools/gen_number_forms.py"),
        root.join("tools/gen_number_forms.py"),
    )
    .unwrap();
    let source = root.join("src/a.rs");
    fs::write(
        &source,
        "/// `half(1.0)`\npub fn half(x: f64) -> Result<f64, Error> {}\npub fn half_u() {}\n",
    )
    .unwrap();
    assert!(tool(&root, &["--write", "a"]).0);
    assert!(tool(&root, &["--join"]).0);
    assert!(tool(&root, &["--check", "--complete"]).0);

    let text = fs::read_to_string(&source).unwrap();
    fs::write(
        &source,
        format!("{text}\npub fn twice(x: f64) -> f64 {{}}\n"),
    )
    .unwrap();
    let (ok, message) = tool(&root, &["--check", "--complete"]);
    assert!(!ok && message.contains("a.tsv: is old"), "{message}");
    assert!(tool(&root, &["--write", "a"]).0);
    let (ok, message) = tool(&root, &["--check", "--complete"]);
    assert!(
        !ok && message.contains("twice: replace the `?`"),
        "{message}"
    );
    fs::remove_dir_all(root).unwrap();
}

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

// Given the twelve mixture functions, when their number-form rows are read, then each
// records the list-input exclusion and tells the caller how to propagate uncertainty.
#[test]
fn given_mixture_lists_when_indexed_then_uncertainty_has_a_caller_route() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/number-forms").is_dir() {
        eprintln!("skipped: repository number-form lists are unavailable");
        return;
    }
    let functions = [
        ("derivatives_t", "wilson_excess_enthalpy"),
        ("derivatives_t", "nrtl_excess_enthalpy"),
        ("derivatives_t", "uniquac_excess_enthalpy"),
        ("nrtl", "nrtl_gibbs_excess"),
        ("regular", "regular_gibbs_excess"),
        ("regular", "regular_flory_huggins_gibbs_excess"),
        ("unifac", "unifac_gibbs_excess"),
        ("unifac_derivatives", "unifac_excess_enthalpy"),
        ("unifac_derivatives", "unifac_dortmund_excess_enthalpy"),
        ("unifac_dortmund", "unifac_dortmund_gibbs_excess"),
        ("uniquac", "uniquac_gibbs_excess"),
        ("wilson", "wilson_gibbs_excess"),
    ];
    for (module, name) in functions {
        let list =
            fs::read_to_string(root.join(format!("docs/number-forms/{module}.tsv"))).unwrap();
        let mut rows = list
            .lines()
            .skip(1)
            .filter(|line| line.split('\t').next() == Some(name));
        let row = rows
            .next()
            .unwrap_or_else(|| panic!("{module}::{name}: missing row"));
        assert!(rows.next().is_none(), "{module}::{name}: repeated row");
        let cells: Vec<_> = row.split('\t').collect();
        assert_eq!(cells.len(), 9, "{module}::{name}: malformed row");
        let reason = cells.last().unwrap();
        assert!(
            reason.starts_with("uncertain: list input, use Monte Carlo of the caller"),
            "{module}::{name}: {reason}"
        );
        assert!(!reason.contains("to do"), "{module}::{name}: {reason}");
    }
}
