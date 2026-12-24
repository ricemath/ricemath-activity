//! Checks that Ada and COBOL give an uncertain form for each function that
//! docs/uncertainty-scope.md marks as in scope, and that the reference rows cover each of them.
//! The Ada and COBOL programs replay the rows (see `tools/gate.sh`); this test fails when a
//! function in scope has no uncertain form in the source files of the two languages.

const SCOPE: &str = include_str!("../docs/uncertainty-scope.md");
const COBOL_COPY: &str = include_str!("../cobol/copy/RMUNCERT.cpy");
const COBOL_CALLS: &str = include_str!("../cobol/copy/RMUNCALL.cpy");
const COBOL_TEST: &str = include_str!("../cobol/tests/uncertain.cob");
const ADA_SPEC: &str = include_str!("../ada/src/ricemath_activity-uncertain.ads");
const ADA_BODY: &str = include_str!("../ada/src/ricemath_activity-uncertain.adb");
const ADA_TEST: &str = include_str!("../ada/tests/uncertain_check.adb");
const REFERENCE: &str = include_str!("data/uncertain_reference.tsv");

fn in_scope(doc: &str) -> Vec<String> {
    doc.lines()
        .filter(|l| l.starts_with("| `") && l.contains("| in scope |"))
        .map(|l| l.split('`').nth(1).unwrap().to_string())
        .collect()
}

fn ada_name(name: &str) -> String {
    name.split('_')
        .map(|p| {
            let mut c = p.chars();
            c.next().unwrap().to_uppercase().collect::<String>() + c.as_str()
        })
        .collect::<Vec<_>>()
        .join("_")
}

/// Functions in scope without an uncertain form, or without a reference row.
fn missing(
    scope: &[String],
    cobol_copy: &str,
    cobol_calls: &str,
    ada_spec: &str,
    reference: &str,
) -> Vec<String> {
    let mut out = Vec::new();
    for name in scope {
        let group = format!("01 {}-U.", name.replace('_', "-").to_uppercase());
        if !cobol_copy.contains(&group) {
            out.push(format!("cobol copybook entry for {name}"));
        }
        if !cobol_calls.contains(&format!("\"rm_activity_{name}_propagate\"")) {
            out.push(format!("cobol call for {name}"));
        }
        let decl = format!("function {}\n     (", ada_name(name));
        if !ada_spec.contains(&decl) || !ada_spec.contains("Measured") {
            out.push(format!("ada overload for {name}"));
        }
        if !reference
            .lines()
            .any(|l| l.split('\t').next() == Some(name))
        {
            out.push(format!("reference row for {name}"));
        }
    }
    out
}

#[test]
fn given_the_scope_when_ada_and_cobol_are_read_then_each_function_has_an_uncertain_form() {
    let scope = in_scope(SCOPE);
    assert_eq!(scope.len(), 13, "scope table changed: {scope:?}");
    let gaps = missing(&scope, COBOL_COPY, COBOL_CALLS, ADA_SPEC, REFERENCE);
    assert!(gaps.is_empty(), "missing: {gaps:?}");
}

#[test]
fn given_a_function_without_a_form_when_checked_then_the_check_fails() {
    let scope = in_scope(SCOPE);
    let cobol = COBOL_COPY.replace("01 PITZER-LN-GAMMA-U.", "01 OTHER.");
    let calls = COBOL_CALLS.replace("\"rm_activity_dhll_ln_gamma_propagate\"", "\"x\"");
    let ada = ADA_SPEC.replace("function Edh_Ln_Gamma\n", "function Edh_Other\n");
    let reference = REFERENCE.replace("davies_ln_gamma", "other");
    let gaps = missing(&scope, &cobol, &calls, &ada, &reference);
    assert_eq!(gaps.len(), 4, "{gaps:?}");
}

#[test]
fn given_the_programs_when_read_then_they_read_the_reference_file_and_check_each_name() {
    assert!(COBOL_TEST.contains("tests/data/uncertain_reference.tsv"));
    assert!(COBOL_TEST.contains("NO UNCERTAIN FORM CALLED FOR"));
    assert!(ADA_TEST.contains("tests/data/uncertain_reference.tsv"));
    assert!(ADA_TEST.contains("NO UNCERTAIN FORM CALLED FOR"));
    for name in in_scope(SCOPE) {
        assert!(ADA_TEST.contains(&name), "ada test misses {name}");
        assert!(ADA_BODY.contains(&format!("rm_activity_{name}_propagate")));
    }
}

#[test]
fn given_the_ada_test_when_read_then_it_calls_plain_literals_next_to_the_overload() {
    assert!(ADA_TEST.contains("Margules_Ln_Gamma (1.2, 0.8, 0.3)"));
    assert!(ADA_TEST.contains("Margules_Ln_Gamma ((1.2, 0.01)"));
}
