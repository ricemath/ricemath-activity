//! Given/When/Then regressions for the public-function documentation gate.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

/// True when `python3` runs; otherwise prints the reason a repository-tool test is skipped.
fn python_available() -> bool {
    let found = Command::new("python3").arg("--version").output().is_ok();
    assert!(
        found || std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
        "MISSING TOOL: python3"
    );
    if !found {
        eprintln!("skipped: python3 is not installed, and this test checks a repository tool");
    }
    found
}

fn check(source: &str) -> Output {
    check_at(source, "src/nested/sample.rs")
}

fn check_at(source: &str, name: &str) -> Output {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lint/check_fn_docs.py");
    let mut child = Command::new("python3")
        .args(["-I", "-c", "import pathlib, runpy, sys; m = runpy.run_path(sys.argv[1]); faults = m['check_source'](sys.stdin.read(), sys.argv[2]); print('\\n'.join(faults)); sys.exit(bool(faults))"])
        .arg(script)
        .arg(name)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

const DOCS: &str =
    "/// # Usage\n/// Use it.\n/// # Examples\n/// Example.\n/// # See also\n/// Related.\n";

#[test]
fn given_missing_sections_when_checked_then_reports_path_line_and_all_sections() {
    if !python_available() {
        return;
    }
    let result = check("// summary\npub fn missing() {}\n");
    assert_eq!(result.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(result.stdout).unwrap().trim(),
        "src/nested/sample.rs:2: missing: missing # Usage, # Examples, # See also"
    );
}

#[test]
fn given_one_missing_section_when_checked_then_names_that_section() {
    if !python_available() {
        return;
    }
    for heading in ["# Usage", "# Examples", "# See also"] {
        let source = format!("{}pub fn incomplete() {{}}", DOCS.replace(heading, "Other"));
        let result = check(&source);
        assert_eq!(result.status.code(), Some(1));
        assert!(
            String::from_utf8(result.stdout)
                .unwrap()
                .ends_with(&format!("incomplete: missing {heading}\n"))
        );
    }
}

#[test]
fn given_documented_functions_when_checked_then_accepts_attributes_and_const() {
    if !python_available() {
        return;
    }
    let source = format!(
        "{DOCS}#[must_use]\npub const fn count() -> usize {{ 0 }}\n\
        {DOCS}#[cfg_attr(\n    feature = \"std\", inline\n)]\n\
        pub fn fallible()\n -> core::result::Result<(), ()> {{ Ok(()) }}\n"
    );
    let result = check(&source.replace(
        "pub fn fallible",
        "/// # Errors\n/// Invalid input.\npub fn fallible",
    ));
    assert!(result.status.success(), "{result:?}");
}

#[test]
fn given_result_types_when_checked_then_errors_required_only_for_result_return() {
    if !python_available() {
        return;
    }
    for signature in [
        "pub fn fallible() -> Result<(), ()> { Ok(()) }",
        "pub fn fallible()\n -> std::result::Result<(), ()> { Ok(()) }",
        "pub fn fallible<F: Fn() -> usize>(f: F) -> Result<(), ()> { Ok(()) }",
    ] {
        let result = check(&format!("{DOCS}{signature}"));
        assert_eq!(result.status.code(), Some(1));
        assert!(
            String::from_utf8(result.stdout)
                .unwrap()
                .contains("missing # Errors")
        );
    }
    let result = check(&format!(
        "{DOCS}pub fn use_result<F: Fn() -> Result<(), ()>>(f: F) -> usize {{ 0 }}"
    ));
    assert!(result.status.success(), "{result:?}");
}

#[test]
fn given_comments_strings_and_private_functions_when_checked_then_ignores_them() {
    if !python_available() {
        return;
    }
    let result = check(
        "// pub fn comment() {}\n\
        /* outer /* nested */ pub fn comment() {} */\n\
        const TEXT: &str = r###\"pub fn text() {}\"###;\n\
        const QUOTED: &str = \"pub fn text() {}\";\n\
        pub(crate) fn internal() -> Result<(), ()> { Ok(()) }\n\
        fn private() {}\n",
    );
    assert!(result.status.success(), "{result:?}");
}

#[test]
fn given_unrelated_or_example_headings_when_checked_then_cannot_satisfy_sections() {
    if !python_available() {
        return;
    }
    for prefix in [
        format!("{DOCS}pub struct Other;\n"),
        "//! # Usage\n//! # Examples\n//! # See also\n".to_owned(),
        "/// ```text\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\n".to_owned(),
        "/// ## Usage\n/// # Examples extra\n/// # See also extra\n".to_owned(),
    ] {
        let result = check(&format!("{prefix}pub fn missing() {{}}"));
        assert_eq!(result.status.code(), Some(1));
        assert!(
            String::from_utf8(result.stdout)
                .unwrap()
                .contains("missing # Usage, # Examples, # See also")
        );
    }
}

#[test]
fn given_crate_when_checker_runs_then_docs_pass_and_gate_enforces_both_checks() {
    if !python_available() {
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let result = Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    let gate = std::fs::read_to_string(root.join("tools/gate.sh")).unwrap();
    assert!(gate.contains("python3 -I tools/lint/check_fn_docs.py"));
    assert!(gate.contains(
        "RUSTDOCFLAGS=\"-D warnings\" cargo doc --offline --locked $J --workspace --no-deps"
    ));
}

#[test]
fn given_generated_forms_when_checked_then_only_generated_wrappers_are_exempt() {
    if !python_available() {
        return;
    }
    for name in ["plain", "plain_f32", "plain_ratio"] {
        let source = format!("pub fn {name}() {{}}\n");
        let handwritten = check_at(&source, "src/sample.rs");
        assert_eq!(handwritten.status.code(), Some(1));
        let generated = check_at(&source, "src/generated/sample.rs");
        assert_eq!(generated.status.success(), name != "plain");
    }
}

#[test]
fn given_assigned_number_forms_when_checked_then_lists_are_complete_and_current() {
    if !python_available() {
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let result = Command::new("python3")
        .args(["-I", "tools/gen_number_forms.py", "--check", "--complete"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    for module in [
        "binary",
        "batch",
        "derivatives_n",
        "derivatives_t",
        "electrolyte",
        "nrtl",
        "regular",
        "unifac",
        "unifac_derivatives",
        "unifac_dortmund",
        "uniquac",
        "wilson",
    ] {
        let text =
            std::fs::read_to_string(root.join(format!("docs/number-forms/{module}.tsv"))).unwrap();
        for row in text.lines().skip(1).filter(|line| !line.starts_with('#')) {
            let cells: Vec<_> = row.split('\t').collect();
            assert_eq!(cells.len(), 9, "{module}: malformed row");
            assert!(!cells.contains(&"?"), "{module}: incomplete row");
            assert!(
                !cells[7].is_empty() || cells[1] == "-",
                "{module}: missing example"
            );
            if cells[1..6].contains(&"-") {
                assert!(!cells[8].is_empty(), "{module}: missing reason");
            }
        }
    }
}

#[test]
fn given_generated_exports_when_pages_checked_then_handwritten_forms_still_require_docs() {
    if !python_available() {
        return;
    }
    let result = Command::new("python3")
        .args([
            "-I",
            "-c",
            r"import runpy
m = runpy.run_path('tools/check_pages.py')
lib = 'pub use model::{plain_value, plain_value_f32, plain_value_ratio, manual_ratio, manual_f32};'
expected = {'plain_value', 'manual_ratio', 'manual_f32'}
assert m['root_functions'](lib, {'plain_value_f32', 'plain_value_ratio', 'plain_value'}) == expected
assert m['root_functions'](lib) == expected | {'plain_value_f32', 'plain_value_ratio'}
faults = m['check_functions']('', expected)
assert len(faults) == 3
assert 'no ### header for manual_ratio' in faults
assert 'no ### header for manual_f32' in faults
",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
}

#[test]
fn given_number_forms_when_user_pages_checked_then_existing_pages_pass() {
    if !python_available() {
        return;
    }
    let result = Command::new("python3")
        .args(["-I", "tools/check_pages.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
}

#[test]
fn given_plain_words_part_one_when_read_then_all_fourteen_texts_follow_the_contract() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let page = std::fs::read_to_string(root.join("docs/pages/plain-words/part-1.md")).unwrap();
    let expected = [
        "margules_ln_gamma_dx",
        "margules_stability",
        "van_laar_ln_gamma_dx",
        "van_laar_stability",
        "nrtl_ln_gamma_dn",
        "regular_ln_gamma_dn",
        "regular_flory_huggins_ln_gamma_dn",
        "unifac_ln_gamma_dt",
        "unifac_excess_enthalpy",
        "unifac_dortmund_ln_gamma_dt",
        "unifac_dortmund_excess_enthalpy",
        "unifac_ln_gamma_dn",
        "unifac_dortmund_ln_gamma_dn",
        "uniquac_ln_gamma_dn",
    ];
    let sections: Vec<_> = page.split("\n### ").skip(1).collect();
    assert_eq!(sections.len(), expected.len());
    let mut seen = std::collections::BTreeSet::new();
    for (section, name) in sections.iter().zip(expected) {
        let (heading, body) = section.split_once('\n').unwrap();
        assert_eq!(heading, name);
        let text = body.trim().strip_prefix("**In plain words:** ").unwrap();
        assert!(!text.contains('\n'), "{name}: more than one paragraph");
        assert!(
            (1..=45).contains(&text.split_whitespace().count()),
            "{name}"
        );
        assert!((2..=3).contains(&text.matches('.').count()), "{name}");
        assert!(text.ends_with('.'), "{name}");
        assert!(
            ["Tells ", "Gives ", "Finds ", "Counts ", "Answers "]
                .iter()
                .any(|verb| text.starts_with(verb)),
            "{name}: first sentence must start with a verb"
        );
        assert!(
            text.chars()
                .all(|ch| ch.is_ascii_alphabetic() || " ',.;-".contains(ch)),
            "{name}: unexpected symbol or number"
        );
        assert!(seen.insert(text.to_lowercase()), "{name}: repeated text");
    }
}

#[test]
fn given_plain_words_gate_part_when_run_then_self_tests_and_page_coverage_pass() {
    if !python_available() {
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let gate = std::fs::read_to_string(root.join("tools/gate.sh")).unwrap();
    assert!(gate.contains("for part in tools/gate.d/[0-9][0-9]-*.sh; do"));
    let result = Command::new("bash")
        .args(["-ec", "step() { :; }; . tools/gate.d/96-plain-words.sh"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    assert!(
        String::from_utf8(result.stdout)
            .unwrap()
            .starts_with("check_plain_words: ok, ")
    );
}
