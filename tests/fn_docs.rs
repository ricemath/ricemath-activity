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
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lint/check_fn_docs.py");
    let mut child = Command::new("python3")
        .args(["-I", "-c", "import pathlib, runpy, sys; m = runpy.run_path(sys.argv[1]); faults = m['check_source'](sys.stdin.read(), 'src/nested/sample.rs'); print('\\n'.join(faults)); sys.exit(bool(faults))"])
        .arg(script)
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
