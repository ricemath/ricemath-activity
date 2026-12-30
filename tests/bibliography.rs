//! Tests of `tools/bibliography.py`: each failure of `--check` on a small sample tree.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const SRC: &str = "/// Alpha.\npub fn alpha(x: f64) -> f64 {\n    x\n}\n\n/// Beta.\npub fn beta(x: f64) -> f64 {\n    x\n}\n";
const WORKS: &str = "[w1999]\nkind = \"paper\"\nauthors = [\"Doe, J.\"]\ntitle = \"A title\"\nyear = 1999\nchecked = \"no\"\n";
const FUNCS: &str = "[\"alpha\"]\nkind = \"definition\"\nmethod = \"docs/methods/binary.md#alpha\"\n\n[\"beta\"]\nkind = \"published\"\nmethod = \"docs/methods/binary.md#beta\"\nrefs = [{ work = \"w1999\", locator = \"missing\", read = \"none\", role = \"formula\" }]\n";
const METHODS: &str = "# Methods\n\n## alpha\n\nReturns x.\n\n## beta\n\nReturns x.\n";
const SPEC: &str = "citations:\n  - source: \"Doe (1999)\"\n    work: \"w1999\"\n    locator: \"missing\"\n    read: none\n";

fn write(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    fs::write(path, text).expect("write");
}

fn read(root: &Path, rel: &str) -> String {
    fs::read_to_string(root.join(rel)).expect("read")
}

fn tool(root: &Path, flag: &str) -> (bool, String) {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py");
    let out = Command::new("python3")
        .arg("-I")
        .arg(script)
        .arg(flag)
        .arg("--root")
        .arg(root)
        .output()
        .expect("python3 runs");
    let text =
        String::from_utf8_lossy(&out.stderr).into_owned() + &String::from_utf8_lossy(&out.stdout);
    (out.status.success(), text)
}

/// A sample tree in which `--check` passes after `--write`.
fn sample(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("bib_{}_{name}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    write(&root, "src/binary.rs", SRC);
    write(&root, "docs/bibliography/works.toml", WORKS);
    write(&root, "docs/bibliography/functions.toml", FUNCS);
    write(
        &root,
        "docs/bibliography/first-gaps.txt",
        "beta\tsource not read\n",
    );
    write(
        &root,
        "docs/missing-citations.txt",
        "beta\tsource not read\n",
    );
    write(&root, "docs/methods/binary.md", METHODS);
    write(&root, "spec/binary.yaml", SPEC);
    assert!(tool(&root, "--write").0);
    root
}

fn fails_with(root: &Path, needle: &str) {
    let (ok, text) = tool(root, "--check");
    assert!(!ok, "the check must fail: {text}");
    assert!(text.contains(needle), "{needle:?} not in: {text}");
    let _ = fs::remove_dir_all(root);
}

#[test]
fn sample_passes() {
    let root = sample("pass");
    let (ok, text) = tool(&root, "--check");
    assert!(ok, "{text}");
    assert!(read(&root, "src/binary.rs").contains("# References"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn new_function_without_entry_fails_and_is_named() {
    let root = sample("noentry");
    let src =
        read(&root, "src/binary.rs") + "\n/// Gamma.\npub fn gamma(x: f64) -> f64 {\n    x\n}\n";
    write(&root, "src/binary.rs", &src);
    fails_with(&root, "gamma: no entry");
}

#[test]
fn incomplete_function_must_be_in_the_gap_list() {
    let root = sample("notgap");
    write(&root, "docs/missing-citations.txt", "");
    fails_with(&root, "beta: not complete");
}

#[test]
fn gap_name_not_in_first_gaps_fails() {
    let root = sample("notfirst");
    write(&root, "docs/bibliography/first-gaps.txt", "");
    fails_with(
        &root,
        "beta: in docs/missing-citations.txt but not in first-gaps.txt",
    );
}

#[test]
fn complete_function_in_gap_list_fails() {
    let root = sample("completegap");
    let gaps = "beta\tx\nalpha\tx\n";
    write(&root, "docs/missing-citations.txt", gaps);
    write(&root, "docs/bibliography/first-gaps.txt", gaps);
    fails_with(&root, "alpha: complete, so remove it");
}

#[test]
fn name_that_does_not_exist_fails() {
    let root = sample("noname");
    let gaps = "beta\tx\nghost\tx\n";
    write(&root, "docs/missing-citations.txt", gaps);
    write(&root, "docs/bibliography/first-gaps.txt", gaps);
    fails_with(
        &root,
        "ghost: in docs/missing-citations.txt but no such public function",
    );
}

#[test]
fn ref_to_unknown_work_fails() {
    let root = sample("nowork");
    let funcs = read(&root, "docs/bibliography/functions.toml").replace("w1999", "w2000");
    write(&root, "docs/bibliography/functions.toml", &funcs);
    fails_with(&root, "not in works.toml");
}

#[test]
fn via_and_heading_and_locator_are_required() {
    let direct = "read = \"direct\", role = \"formula\"";
    let funcs = read(&sample("lochelper"), "docs/bibliography/functions.toml")
        .replace("read = \"none\", role = \"formula\"", direct);
    let root = sample("locator");
    write(&root, "docs/bibliography/functions.toml", &funcs);
    fails_with(&root, "needs a locator");

    let root = sample("via");
    let funcs = funcs
        .replace("locator = \"missing\"", "locator = \"p. 1\"")
        .replace("direct", "via");
    write(&root, "docs/bibliography/functions.toml", &funcs);
    fails_with(&root, "needs via = the key");

    let root = sample("heading");
    write(&root, "docs/methods/binary.md", "# Methods\n\n## alpha\n");
    fails_with(&root, "beta: method heading is missing");
}

#[test]
fn check_writes_the_files_that_are_not_in_git() {
    let root = sample("made");
    write(&root, "docs/bibliography/works.bib", "% edited by hand\n");
    let (ok, text) = tool(&root, "--check");
    assert!(ok, "{text}");
    assert!(!read(&root, "docs/bibliography/works.bib").contains("edited by hand"));
    assert!(read(&root, "docs/pages/bibliography.md").contains("# Sources"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn rustdoc_that_differs_fails() {
    let root = sample("rustdoc");
    let src = read(&root, "src/binary.rs").replace("# References", "# Reference");
    write(&root, "src/binary.rs", &src);
    fails_with(&root, "src/binary.rs: differs from what --write gives");
}

#[test]
fn spec_cannot_say_more_than_the_register() {
    let root = sample("spec");
    write(
        &root,
        "spec/binary.yaml",
        &SPEC.replace("read: none", "read: direct"),
    );
    fails_with(&root, "says read direct, the register says none");
}
