//! Checks on Linux that the shared library has the SONAME `lib<name>.so`, and that a program
//! linked with the full path of the file records only the short name.
#![cfg(all(test, target_os = "linux"))]
use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT_NAME: &str = "libricemath_activity_capi.so";

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn shared_library() -> PathBuf {
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| repo().join("target"));
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    // Cargo builds the cdylib for a test of the package only on request, so build it here.
    let mut build = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    build.args([
        "build",
        "--offline",
        "-p",
        "ricemath-activity-capi",
        "--lib",
    ]);
    if profile == "release" {
        build.arg("--release");
    }
    let status = build.status().expect("cargo must run");
    assert!(status.success(), "building the shared library failed");
    let path = target.join(profile).join(SHORT_NAME);
    assert!(
        path.exists(),
        "shared library not built: {}",
        path.display()
    );
    path
}

fn dynamic_entries(file: &Path, kind: &str) -> Vec<String> {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(file)
        .output()
        .expect("readelf must run");
    assert!(out.status.success(), "readelf failed on {}", file.display());
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| l.contains(kind))
        .filter_map(|l| {
            let start = l.find('[')?;
            let end = l.rfind(']')?;
            Some(l[start + 1..end].to_string())
        })
        .collect()
}

#[test]
fn shared_library_has_short_soname() {
    let lib = shared_library();
    let soname = dynamic_entries(&lib, "(SONAME)");
    assert_eq!(
        soname,
        vec![SHORT_NAME.to_string()],
        "SONAME of {}",
        lib.display()
    );
}

#[test]
fn program_linked_by_full_path_needs_only_short_name() {
    let lib = shared_library();
    let exe = Path::new(env!("CARGO_TARGET_TMPDIR")).join("soname-smoke");
    let status = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Werror", "-I"])
        .arg(repo().join("capi/include"))
        .arg(repo().join("capi/tests/smoke.c"))
        .arg(&lib)
        .arg("-lm")
        .arg("-o")
        .arg(&exe)
        .status()
        .expect("cc must run");
    assert!(status.success(), "linking by full path failed");
    let needed = dynamic_entries(&exe, "(NEEDED)");
    assert!(
        needed.iter().any(|n| n == SHORT_NAME),
        "NEEDED {needed:?} lacks {SHORT_NAME}"
    );
    assert!(
        needed.iter().all(|n| !n.contains('/')),
        "NEEDED {needed:?} holds a path"
    );
}
