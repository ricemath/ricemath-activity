//! Regression checks for the required JavaScript lint gate and lint standard.

use std::process::Command;

fn javascript_step(setup: &str) -> std::process::Output {
    let gate = include_str!("../tools/gate.sh");
    let start = gate.find("step \"JavaScript lint v1\"").unwrap();
    let end = gate[start..].find("step \"Python lint v1\"").unwrap() + start;
    Command::new("bash")
        .args([
            "-c",
            &format!("set -euo pipefail\n{setup}\n{}", &gate[start..end]),
        ])
        .output()
        .unwrap()
}

#[test]
fn given_no_javascript_when_gate_runs_then_skip_reason_is_printed() {
    let output = javascript_step("step() { :; }\nfind() { :; }");
    assert!(output.status.success());
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("No JavaScript files")
    );
}

#[test]
fn given_javascript_without_node_when_gate_runs_then_it_fails() {
    let output = javascript_step(
        "step() { :; }\nfind() { if [ \"$1\" = wasm ]; then echo tools/probe.js; fi; }\n\
         node() { echo 'node: command not found' >&2; return 127; }",
    );
    assert!(
        output.status.code() == Some(127),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("node: command not found")
    );
    assert!(
        !String::from_utf8(output.stdout)
            .unwrap()
            .contains("SKIPPED")
    );
}

#[test]
fn given_invalid_javascript_when_node_checks_it_then_gate_fails() {
    let output = javascript_step(
        "step() { :; }\nfind() { if [ \"$1\" = wasm ]; then echo tools/probe.js; fi; }\n\
         node() { echo syntax-error >&2; return 1; }",
    );
    assert!(!output.status.success());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("syntax-error")
    );
}

fn repository_tool_available(tool: &str, required: bool) -> bool {
    if Command::new(tool)
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success())
    {
        return true;
    }
    assert!(!required, "MISSING TOOL: {tool}");
    eprintln!("skipped: {tool} is unavailable, and this test checks a repository tool");
    false
}

#[test]
fn given_valid_lint_standard_when_mutations_are_checked_then_regressions_are_rejected() {
    let required = std::env::var("RICEMATH_REPO_TESTS").as_deref() == Ok("1");
    // Cross-target crate tests may lack host lint tools; the repository gate requires both.
    for tool in ["python3", "ruff"] {
        if !repository_tool_available(tool, required) {
            return;
        }
    }
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_lints.py", "--self-test"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("lint standard v1: ok,")
    );
}

#[test]
fn given_no_aunit_when_gate_runs_ada_tests_then_it_fails_and_names_the_tool() {
    let gate = include_str!("../tools/gate.sh");
    let start = gate
        .find("step \"Ada: AUnit tests for Float and Long_Float\"")
        .unwrap();
    let end = gate[start..]
        .find("step \"Ada: uncertain overloads")
        .unwrap()
        + start;
    let setup = "set -euo pipefail\nstep() { :; }\n\
         fail() { printf 'gate: ERROR: %s\\n' \"$*\" >&2; exit 1; }\n\
         gprbuild() { :; }\ngprls() { return 1; }\n";
    let output = Command::new("bash")
        .args(["-c", &format!("{setup}{}", &gate[start..end])])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("AUnit"), "{stderr}");
    assert!(
        !String::from_utf8(output.stdout)
            .unwrap()
            .contains("SKIPPED")
    );
}

#[test]
fn given_missing_repository_tool_when_optional_then_it_is_skipped() {
    assert!(!repository_tool_available(
        "ricemath-missing-lint-tool",
        false
    ));
}

#[test]
#[should_panic(expected = "MISSING TOOL: ricemath-missing-lint-tool")]
fn given_missing_repository_tool_when_required_then_it_fails_and_names_the_tool() {
    repository_tool_available("ricemath-missing-lint-tool", true);
}
