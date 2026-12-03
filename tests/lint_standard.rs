//! Regression checks for the optional JavaScript lint gate.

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
    let output = javascript_step("step() { :; }\nfind() { :; }\nhave() { return 1; }");
    assert!(output.status.success());
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("SKIPPED: no JavaScript files")
    );
}

#[test]
fn given_javascript_without_node_when_gate_runs_then_it_skips_successfully() {
    let output = javascript_step(
        "step() { :; }\nfind() { if [ \"$1\" = wasm ]; then echo tools/probe.js; fi; }\n\
         have() { echo \"SKIPPED: $1 is not installed\"; return 1; }",
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("SKIPPED: node is not installed")
    );
}

#[test]
fn given_invalid_javascript_when_node_checks_it_then_gate_fails() {
    let output = javascript_step(
        "step() { :; }\nfind() { if [ \"$1\" = wasm ]; then echo tools/probe.js; fi; }\n\
         have() { return 0; }\nnode() { echo syntax-error >&2; return 1; }",
    );
    assert!(!output.status.success());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("syntax-error")
    );
}

#[test]
fn given_valid_lint_standard_when_mutations_are_checked_then_regressions_are_rejected() {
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
