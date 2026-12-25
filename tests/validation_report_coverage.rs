//! Given the documented functions, when compared with the validation report, then each is in it or listed with a reason.

/// Documented names that are not in the report, each with the reason.
const NOT_IN_REPORT: &[(&str, &str)] = &[
    ("Interaction::new", "constructor; no reference rows"),
    ("Interaction::count", "accessor; no reference rows"),
    ("Groups::new", "constructor; no reference rows"),
    ("Groups::components", "accessor; no reference rows"),
    ("Groups::subgroups", "accessor; no reference rows"),
    ("Groups::main_groups", "accessor; no reference rows"),
    ("Groups::r", "accessor; no reference rows"),
    ("Groups::q", "accessor; no reference rows"),
    ("Groups::main", "accessor; no reference rows"),
    ("Groups::nu", "accessor; no reference rows"),
    (
        "unifac_work_len",
        "helper for the work length; no reference rows",
    ),
];

fn documented() -> Vec<String> {
    include_str!("../docs/pages/functions.md")
        .lines()
        .filter_map(|l| l.strip_prefix("### "))
        .map(|l| l.trim().to_string())
        .collect()
}

fn reported() -> Vec<String> {
    include_str!("../docs/validation-report.json")
        .lines()
        .filter_map(|l| l.split("\"key\":\"").nth(1))
        .filter_map(|l| l.split('"').next())
        .map(str::to_string)
        .collect()
}

#[test]
fn every_documented_function_is_reported_or_listed_with_a_reason() {
    let report = reported();
    let docs = documented();
    assert!(docs.len() >= 27, "functions page was not read");
    for name in &docs {
        let listed = NOT_IN_REPORT.iter().find(|(n, _)| n == name);
        match listed {
            Some((_, reason)) => assert!(!reason.is_empty(), "{name}: no reason"),
            None => assert!(
                report.contains(name),
                "{name} is neither reported nor listed"
            ),
        }
    }
}

#[test]
fn a_listed_function_is_not_in_the_report() {
    let report = reported();
    let docs = documented();
    for (name, _) in NOT_IN_REPORT {
        assert!(
            !report.iter().any(|k| k == name),
            "{name} is in the report too"
        );
        assert!(docs.iter().any(|d| d == name), "{name} is not documented");
    }
}

#[test]
fn each_reported_function_has_both_float_types_and_a_section() {
    let docs = documented();
    let text = include_str!("../docs/validation-report.json");
    for key in reported() {
        assert!(docs.contains(&key), "{key} has no section");
        for ty in ["f64", "f32"] {
            let needle = format!("\"key\":\"{key}\",\"type\":\"{ty}\"");
            assert!(text.contains(&needle), "{key} lacks {ty}");
        }
    }
}
