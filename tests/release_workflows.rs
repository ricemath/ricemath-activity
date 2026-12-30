//! Given the release workflows, their text is checked for faults that only show on a runner.
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

/// The unpacked crate has no `.github/`: then the tests print a message and pass.
fn workflows_present() -> bool {
    let present = root().join(".github/workflows").is_dir();
    if !present {
        eprintln!("no .github/workflows folder here (unpacked crate): test skipped");
    }
    present
}

fn workflow(name: &str) -> String {
    fs::read_to_string(root().join(".github/workflows").join(name)).expect("read workflow")
}

fn all_workflows() -> Vec<(String, String)> {
    let mut out = Vec::new();
    let dir = root().join(".github/workflows");
    for entry in fs::read_dir(dir).expect("list workflows") {
        let path = entry.expect("entry").path();
        let name = path
            .file_name()
            .expect("name")
            .to_string_lossy()
            .to_string();
        if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("yml"))
        {
            let text = fs::read_to_string(&path).expect("read");
            out.push((name, text));
        }
    }
    out.sort();
    out
}

/// Names with the prefix `LIB_` that are used (read) in the text.
fn lib_names(text: &str) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while let Some(pos) = text[i..].find("LIB_") {
        let start = i + pos;
        let before_ok =
            start == 0 || !(bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_');
        let mut end = start + 4;
        while end < bytes.len()
            && (bytes[end].is_ascii_uppercase()
                || bytes[end].is_ascii_digit()
                || bytes[end] == b'_')
        {
            end += 1;
        }
        if before_ok && end > start + 4 {
            set.insert(text[start..end].to_string());
        }
        i = end;
    }
    set
}

/// Names defined as `  LIB_X: value` lines.
fn lib_defined(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter_map(|l| {
            let t = l.trim_start();
            let (name, _) = t.split_once(':')?;
            (name.starts_with("LIB_") && !name.contains(' ')).then(|| name.to_string())
        })
        .collect()
}

fn undefined_lib_names(text: &str) -> Vec<String> {
    let defined = lib_defined(text);
    lib_names(text)
        .into_iter()
        .filter(|n| !defined.contains(n))
        .collect()
}

/// Split a workflow into job blocks (text between two lines `  name:` under `jobs:`).
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let is_job = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && !line.trim_start().starts_with('#');
        if is_job {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn uses_word(text: &str, word: &str) -> bool {
    text.lines().any(|l| {
        let t = l.trim_start();
        if t.starts_with('#') {
            return false;
        }
        t.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '-' || c == '/'))
            .any(|w| w == word)
    })
}

#[test]
fn every_lib_name_is_defined() {
    if !workflows_present() {
        return;
    }
    for (name, text) in all_workflows() {
        let missing = undefined_lib_names(&text);
        assert!(missing.is_empty(), "{name}: undefined names {missing:?}");
    }
}

#[test]
fn an_undefined_lib_name_is_found_and_named() {
    let text = "env:\n  LIB_A: 1\njobs:\n  x:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    assert_eq!(undefined_lib_names(text), vec!["LIB_B".to_string()]);
}

#[test]
fn cpanm_and_pytest_are_installed_in_the_job() {
    if !workflows_present() {
        return;
    }
    for (name, text) in all_workflows() {
        for (job, body) in jobs(&text) {
            if uses_word(&body, "cpanm") {
                assert!(
                    body.contains("PERL5LIB=") && body.contains("GITHUB_ENV"),
                    "{name}/{job}: cpanm without PERL5LIB in GITHUB_ENV"
                );
            }
            if body.contains("-m pytest") || uses_word(&body, "pytest") {
                assert!(
                    body.contains("pip install") && body.contains("pytest"),
                    "{name}/{job}: pytest not installed"
                );
                let install = body.find("install").expect("install");
                let run = body.find("pytest -q").unwrap_or(body.len());
                assert!(install < run, "{name}/{job}: pytest installed after use");
            }
        }
    }
}

#[test]
fn java_jobs_have_setup_java() {
    if !workflows_present() {
        return;
    }
    for (name, text) in all_workflows() {
        for (job, body) in jobs(&text) {
            let needs = ["javac", "java", "mvn"].iter().any(|w| uses_word(&body, w));
            if needs {
                assert!(
                    body.contains("actions/setup-java@"),
                    "{name}/{job}: no setup-java step"
                );
                assert!(
                    !body.contains("JAVA_HOME_"),
                    "{name}/{job}: machine Java name used"
                );
            }
        }
    }
}

fn version_step_script() -> String {
    let text = workflow("cpan.yml");
    let start = text
        .find("Check the tag version against the tarball version")
        .expect("step");
    let rest = &text[start..];
    let run = rest.find("run: |\n").expect("run") + "run: |\n".len();
    let mut script = String::new();
    for line in rest[run..].lines() {
        if let Some(l) = line.strip_prefix("          ") {
            script.push_str(l);
            script.push('\n');
        } else {
            break;
        }
    }
    script
}

fn run_version_step(tag: &str) -> bool {
    let tmp = std::env::temp_dir().join(format!("rm_wf_{}_{}", std::process::id(), tag));
    let dist = tmp.join("dist");
    fs::create_dir_all(&dist).expect("make dist");
    fs::write(dist.join("Math-RiceMath-Activity-v0.2.0.tar.gz"), "").expect("tarball");
    let env_file = tmp.join("env");
    fs::write(&env_file, "").expect("env file");
    let status = Command::new("bash")
        .args(["-c", &version_step_script()])
        .env("TAG", tag)
        .env("GITHUB_ENV", &env_file)
        .current_dir(&tmp)
        .status()
        .expect("run bash");
    let ok = status.success();
    if ok {
        let env = fs::read_to_string(&env_file).expect("read env");
        assert!(env.contains("VERSION=v0.2.0"), "version with v: {env}");
    }
    let _ = fs::remove_dir_all(&tmp);
    ok
}

#[test]
fn cpan_version_step_accepts_matching_tags_and_rejects_others() {
    if !workflows_present() {
        return;
    }
    assert!(run_version_step("v0.2.0"));
    assert!(run_version_step("perl-v0.2.0"));
    assert!(!run_version_step("v0.2.1"));
}
