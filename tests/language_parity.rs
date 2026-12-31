//! Language gap files preserve strict checks and allow independent updates.

use core::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

type TestResult = Result<(), Box<dyn Error>>;
const HEADER: &str =
    "# Functions of the C header that this language does not have yet. Write them; add no line.\n";

struct Tree(PathBuf);

impl Tree {
    fn new(name: &str) -> Result<Option<Self>, Box<dyn Error>> {
        let source =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/check_language_functions.py");
        if !source.is_file() {
            assert!(!Path::new(env!("CARGO_MANIFEST_DIR")).join(".git").exists());
            return Ok(None);
        }
        let tree = Self(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("target")
                .join(format!("language_gaps_{name}_{}", std::process::id())),
        );
        fs::create_dir_all(tree.0.join("tools"))?;
        fs::copy(source, tree.0.join("tools/check_language_functions.py"))?;
        tree.put(
            "capi/include/activity.h",
            "int rm_activity_alpha(void);\nint rm_activity_beta(void);\n",
        )?;
        tree.put("go/api.go", "package activity\n")?;
        tree.put("java/Api.java", "class Api {}\n")?;
        Ok(Some(tree))
    }

    fn put(&self, name: &str, text: &str) -> TestResult {
        let path = self.0.join(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, text)?;
        Ok(())
    }

    fn run(&self, args: &[&str]) -> Result<Output, Box<dyn Error>> {
        Ok(Command::new("python3")
            .arg("-I")
            .arg(self.0.join("tools/check_language_functions.py"))
            .args(args)
            .output()?)
    }

    fn good(&self, args: &[&str]) -> TestResult {
        let out = self.run(args)?;
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        Ok(())
    }

    fn bad(&self, args: &[&str], message: &str) -> TestResult {
        let out = self.run(args)?;
        assert!(!out.status.success());
        assert!(
            String::from_utf8_lossy(&out.stderr).contains(message),
            "{out:?}"
        );
        Ok(())
    }

    fn git(&self, args: &[&str]) -> TestResult {
        let out = Command::new("git")
            .arg("-C")
            .arg(&self.0)
            .args([
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.invalid",
                "-c",
                "commit.gpgsign=false",
                "-c",
                "core.hooksPath=/dev/null",
            ])
            .args(args)
            .output()?;
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        Ok(())
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn separate_files_only_shrink_and_leave_other_bytes_unchanged() -> TestResult {
    // Given two languages lack the same functions, initialization creates two files.
    let Some(tree) = Tree::new("shrink")? else {
        return Ok(());
    };
    tree.good(&["--write"])?;
    let go = tree.0.join("tools/language_gaps/go.txt");
    let java = tree.0.join("tools/language_gaps/java.txt");
    assert_eq!(fs::read_to_string(&go)?, format!("{HEADER}alpha\nbeta\n"));
    assert_eq!(fs::read_to_string(&java)?, format!("{HEADER}alpha\nbeta\n"));
    let other = format!("{HEADER}# Preserve these bytes.\nalpha\nbeta\n");
    tree.put("tools/language_gaps/java.txt", &other)?;
    let modified = fs::metadata(&java)?.modified()?;
    // When Go gains alpha, checking fails and writing changes only Go's file.
    tree.put("go/api.go", "package activity\nfunc Alpha() {}\n")?;
    tree.bad(&[], "go: alpha is there: run --write")?;
    tree.good(&["--write"])?;
    assert_eq!(fs::read_to_string(&go)?, format!("{HEADER}beta\n"));
    assert_eq!(fs::read_to_string(&java)?, other);
    assert_eq!(fs::metadata(&java)?.modified()?, modified);
    // Then an absent function cannot return to an existing list, even with --write.
    tree.put("go/api.go", "package activity\n")?;
    tree.bad(&["--write"], "go: alpha is absent")?;
    assert_eq!(fs::read_to_string(&go)?, format!("{HEADER}beta\n"));
    tree.put(
        "go/api.go",
        "package activity\nfunc Alpha() {}\nfunc Beta() {}\n",
    )?;
    tree.good(&["--write"])?;
    assert!(!go.exists());
    tree.put("go/api.go", "package activity\n")?;
    tree.bad(&["--write"], "go: alpha is absent")?;
    assert!(!go.exists());
    Ok(())
}

#[test]
fn rejects_unknown_files_legacy_list_and_unjustified_exceptions() -> TestResult {
    let Some(tree) = Tree::new("errors")? else {
        return Ok(());
    };
    tree.good(&["--write"])?;
    tree.put("tools/language_gaps/unknown.txt", "alpha\n")?;
    tree.bad(&[], "unknown.txt")?;
    tree.bad(&["--write"], "unknown.txt")?;
    fs::rename(
        tree.0.join("tools/language_gaps/unknown.txt"),
        tree.0.join("tools/language_gaps/go.md"),
    )?;
    tree.bad(&[], "go.md")?;
    fs::rename(
        tree.0.join("tools/language_gaps/go.md"),
        tree.0.join("tools/language_gaps/unknown.txt"),
    )?;
    fs::remove_file(tree.0.join("tools/language_gaps/unknown.txt"))?;
    tree.put("tools/language_gaps.txt", "alpha: go java\n")?;
    tree.bad(&[], "git rm tools/language_gaps.txt")?;
    tree.bad(
        &["--write"],
        "python3 -I tools/check_language_functions.py --write",
    )?;
    fs::remove_file(tree.0.join("tools/language_gaps.txt"))?;
    tree.put(
        "tools/language_gaps/go.txt",
        &format!("{HEADER}alpha: go\n"),
    )?;
    tree.bad(&["--write"], "invalid function name")?;
    tree.put(
        "tools/language_gaps/go.txt",
        &format!("{HEADER}alpha\nbeta\n"),
    )?;
    tree.put("docs/language-coverage.md", "| go | alpha | later |\n")?;
    tree.bad(&[], "this is no reason")?;
    tree.put(
        "docs/language-coverage.md",
        "| go | nonexistent | ABI restriction |\n",
    )?;
    tree.bad(&[], "the exception is not necessary")?;
    Ok(())
}

#[test]
fn independent_languages_merge_without_conflict() -> TestResult {
    if Command::new("git").arg("--version").output().is_err() {
        return Ok(());
    }
    // Given a common gap in two language files, commit a temporary common tree.
    let Some(tree) = Tree::new("merge")? else {
        return Ok(());
    };
    tree.good(&["--write"])?;
    tree.git(&["init", "-q"])?;
    tree.git(&["add", "."])?;
    tree.git(&["commit", "-qm", "Initial language gaps"])?;
    tree.git(&["branch", "other"])?;
    // When each update removes alpha from a different language, Git merges both.
    tree.put("go/api.go", "package activity\nfunc Alpha() {}\n")?;
    tree.good(&["--write"])?;
    tree.git(&["add", "."])?;
    tree.git(&["commit", "-qm", "Complete Go alpha"])?;
    tree.git(&["checkout", "-q", "other"])?;
    tree.put("java/Api.java", "class Api { void alpha() {} }\n")?;
    tree.good(&["--write"])?;
    tree.git(&["add", "."])?;
    tree.git(&["commit", "-qm", "Complete Java alpha"])?;
    tree.git(&["merge", "--no-edit", "@{-1}"])?;
    // Then both gap files retain only beta, and the merged checker passes.
    for language in ["go", "java"] {
        assert_eq!(
            fs::read_to_string(tree.0.join(format!("tools/language_gaps/{language}.txt")))?,
            format!("{HEADER}beta\n")
        );
    }
    tree.good(&[])?;
    Ok(())
}

#[test]
fn instructions_define_conflict_recovery_and_language_ownership() -> TestResult {
    // Given repository instructions, language writers get the same recovery command.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/check_language_functions.py").is_file() {
        assert!(!root.join(".git").exists());
        return Ok(());
    }
    for file in ["AGENTS.md", "docs/language-coverage.md"] {
        let text = fs::read_to_string(root.join(file))?;
        assert!(text.contains("tools/language_gaps/LANGUAGE.txt"), "{file}");
        assert!(
            text.contains("change only the file of your language"),
            "{file}"
        );
        assert!(
            text.contains("python3 -I tools/check_language_functions.py --write"),
            "{file}"
        );
        assert!(text.contains("take the version of the base"), "{file}");
        assert!(text.contains("`git rm`"), "{file}");
        assert!(text.contains("Never join both sides"), "{file}");
    }
    Ok(())
}
