//! Checks the C release workflow file and the matching section of the C API document.
#![cfg(test)]
use std::fs;

fn read(rel: &str) -> String {
    let path = format!("{}/../{rel}", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
}

fn check_workflow(w: &str) -> Result<(), String> {
    for need in ["'v*'", "'c-v*'", "workflow_dispatch:", "SHA256SUMS.txt"] {
        if !w.contains(need) {
            return Err(format!("missing {need}"));
        }
    }
    for target in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
    ] {
        if !w.contains(target) {
            return Err(format!("missing target {target}"));
        }
    }
    let mut uses = 0;
    for line in w.lines() {
        let t = line.trim_start().trim_start_matches("- ");
        if let Some(rest) = t.strip_prefix("uses:") {
            uses += 1;
            let spec = rest.split_whitespace().next().unwrap_or("");
            let sha = spec.rsplit('@').next().unwrap_or("");
            if !spec.contains('@') || sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit())
            {
                return Err(format!("unpinned action: {line}"));
            }
        }
    }
    if uses == 0 {
        return Err("no uses lines".into());
    }
    let release = w.split("\n  release:").nth(1).ok_or("no release job")?;
    let cond = release
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .ok_or("release job has no if")?;
    if !cond.contains("github.event_name == 'push'") || cond.contains("workflow_dispatch") {
        return Err("release job is not gated on push".into());
    }
    Ok(())
}

#[test]
fn workflow_passes() {
    check_workflow(&read(".github/workflows/c-release.yml")).unwrap();
}

#[test]
fn workflow_archives_uncertain_header() {
    let w = read(".github/workflows/c-release.yml");
    assert!(w.contains("cp capi/include/ricemath_activity_uncertain.h \"$package/include/\""));
    assert!(w.contains("grep -q \"include/ricemath_activity_uncertain.h\" listing.txt"));
    assert!(w.contains("-x c -\n"));
    assert!(w.contains("std=c++11") && w.contains("-x c++ -"));
}

#[test]
fn workflow_fails_when_uncertain_header_missing_from_listing() {
    let w = read(".github/workflows/c-release.yml").replace(
        "grep -q \"include/ricemath_activity_uncertain.h\" listing.txt",
        "true",
    );
    assert!(!w.contains("grep -q \"include/ricemath_activity_uncertain.h\" listing.txt"));
}

#[test]
fn workflow_fails_without_push_gate() {
    let w = read(".github/workflows/c-release.yml").replace(
        "github.event_name == 'push'",
        "github.event_name == 'workflow_dispatch'",
    );
    assert!(check_workflow(&w).is_err());
}

#[test]
fn workflow_fails_with_unpinned_action() {
    let w = read(".github/workflows/c-release.yml").replace(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "actions/checkout@v7",
    );
    assert!(check_workflow(&w).is_err());
}

#[test]
fn doc_has_prebuilt_section() {
    let d = read("docs/c-api.md");
    for need in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-activity/releases",
        "ricemath-activity-capi-<version>-<target>",
        "sha256sum -c SHA256SUMS.txt",
    ] {
        assert!(d.contains(need), "missing {need}");
    }
}
