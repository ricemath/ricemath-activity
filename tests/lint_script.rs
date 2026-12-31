//! Tests of `tools/lint.sh` in a temporary git repository with a false linter on its own small PATH.
//! The crate package holds no `tools/` folder and no git: then the tests print a message and pass.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn run(dir: &Path, path: &str, program: &str, args: &[&str]) -> Output {
    Command::new(program)
        .args(args)
        .current_dir(dir)
        .env("PATH", path)
        .env("HOME", "/nonexistent")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .output()
        .unwrap_or_else(|e| panic!("cannot run {program}: {e}"))
}

fn git(dir: &Path, args: &[&str]) {
    let out = run(dir, "/usr/bin:/bin", "git", args);
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

struct Setup {
    repo: PathBuf,
    path: String,
}

fn setup(name: &str) -> Option<Setup> {
    let script = root().join("tools/lint.sh");
    let required = std::env::var("RICEMATH_REPO_TESTS").as_deref() == Ok("1");
    assert!(script.is_file() || !required, "tools/lint.sh is missing");
    if !root().join("tools").is_dir() {
        println!("lint_script: no tools/ folder (crate package), test skipped");
        return None;
    }
    let text = fs::read_to_string(&script).expect("tools/lint.sh is missing");
    if Command::new("git").arg("--version").output().is_err() {
        assert!(!required, "MISSING TOOL: git");
        println!("lint_script: no git, test skipped");
        return None;
    }
    let base = std::env::temp_dir().join(format!("ricemath-lint-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let repo = base.join("repo");
    let fake = base.join("bin");
    fs::create_dir_all(repo.join("tools")).unwrap();
    fs::create_dir_all(repo.join("capi/include")).unwrap();
    fs::create_dir_all(repo.join("go")).unwrap();
    fs::create_dir_all(&fake).unwrap();
    fs::write(repo.join("tools/lint.sh"), text).unwrap();
    fs::write(repo.join("capi/a.c"), "int a;\n").unwrap();
    fs::write(repo.join("go/a.go"), "package a\n").unwrap();
    // A false linter: it fails when the file FAIL_NOW is in the working folder of the repository.
    let tool = "#!/bin/sh\n[ -e \"$FAIL_FILE\" ] && exit 1\nexit 0\n";
    for program in ["cc", "c++", "go", "golangci-lint"] {
        let file = fake.join(program);
        fs::write(
            &file,
            tool.replace("$FAIL_FILE", &repo.join("FAIL_NOW").display().to_string()),
        )
        .unwrap();
        run(
            &base,
            "/usr/bin:/bin",
            "chmod",
            &["+x", file.to_str().unwrap()],
        );
    }
    fs::write(fake.join("gofmt"), "#!/bin/sh\nexit 0\n").unwrap();
    run(
        &base,
        "/usr/bin:/bin",
        "chmod",
        &["+x", fake.join("gofmt").to_str().unwrap()],
    );
    git(&repo, &["init", "-q"]);
    git(
        &repo,
        &["-c", "user.name=t", "-c", "user.email=t@t", "add", "-A"],
    );
    git(
        &repo,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-q",
            "-m",
            "start",
        ],
    );
    git(&repo, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    Some(Setup {
        repo,
        path: format!("{}:/usr/bin:/bin", fake.display()),
    })
}

fn lint(s: &Setup, args: &[&str]) -> (bool, String) {
    let mut all = vec!["tools/lint.sh"];
    all.extend_from_slice(args);
    let out = run(&s.repo, &s.path, "sh", &all);
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.success(), text)
}

#[test]
fn clean_branch_names_no_language() {
    let Some(s) = setup("clean") else { return };
    let (ok, text) = lint(&s, &[]);
    assert!(ok, "{text}");
    assert!(!text.contains("lint:"), "{text}");
}

#[test]
fn new_file_lints_only_its_language() {
    let Some(s) = setup("new") else { return };
    fs::write(s.repo.join("go/b.go"), "package b\n").unwrap();
    let (ok, text) = lint(&s, &[]);
    assert!(ok, "{text}");
    assert!(text.contains("lint: go is done"), "{text}");
    assert!(!text.contains("capi"), "{text}");
}

#[test]
fn finding_exits_1_and_names_language() {
    let Some(s) = setup("finding") else { return };
    fs::write(s.repo.join("FAIL_NOW"), "").unwrap();
    fs::write(s.repo.join("go/b.go"), "package b\n").unwrap();
    let (ok, text) = lint(&s, &[]);
    assert!(!ok, "{text}");
    assert!(text.contains("lint: go has findings"), "{text}");
}

#[test]
fn missing_tool_fails() {
    let Some(s) = setup("missing") else { return };
    fs::remove_file(
        s.path
            .split(':')
            .next()
            .map(|p| Path::new(p).join("golangci-lint"))
            .unwrap(),
    )
    .unwrap();
    let (ok, text) = lint(&s, &["go"]);
    assert!(!ok, "{text}");
    assert!(text.contains("lint: go has findings"), "{text}");
    assert!(text.contains("MISSING TOOL: golangci-lint"), "{text}");
}
