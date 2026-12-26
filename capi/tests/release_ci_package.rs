//! Checks that each job of `release-ci.yml` tests the unpacked crate package.
#![cfg(test)]
use std::fs;

fn workflow() -> String {
    let path = format!(
        "{}/../.github/workflows/release-ci.yml",
        env!("CARGO_MANIFEST_DIR")
    );
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
}

/// The text of one job: from its `  name:` line to the next job or the end.
fn job<'a>(w: &'a str, name: &str) -> &'a str {
    let head = format!("\n  {name}:\n");
    let start = w.find(&head).unwrap_or_else(|| panic!("no job {name}"));
    let rest = &w[start + head.len()..];
    let end = rest
        .lines()
        .scan(0usize, |at, l| {
            let here = *at;
            *at += l.len() + 1;
            Some((here, l))
        })
        .find(|(_, l)| l.starts_with("  ") && !l.starts_with("   ") && l.ends_with(':'))
        .map_or(rest.len(), |(i, _)| i);
    &rest[..end]
}

#[test]
fn each_job_tests_the_unpacked_package() {
    let w = workflow();
    for name in ["native", "musl", "emulated"] {
        let j = job(&w, name);
        assert!(
            j.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}: no package step"
        );
        assert!(
            j.contains("tar -xzf"),
            "{name}: the package is not unpacked"
        );
        assert!(j.contains("unpacked"), "{name}: no unpacked folder");
        assert!(
            !j.contains("cargo test --release --locked --workspace\n"),
            "{name}: tests the repository"
        );
    }
    assert!(job(&w, "emulated").contains("cross test --release --target"));
    assert!(job(&w, "emulated").contains("CROSS_CONFIG"));
}

#[test]
fn native_and_alpine_check_for_exactly_one_crate_file() {
    let w = workflow();
    for name in ["native", "musl"] {
        let j = job(&w, name);
        assert!(
            j.contains("expected exactly one .crate file"),
            "{name}: no count check"
        );
    }
}

#[test]
fn windows_path_goes_through_cygpath() {
    let w = workflow();
    assert!(job(&w, "native").contains("cygpath -u"));
}
