//! Generated number forms stay synchronized with the shared register.

#[test]
fn given_index_when_generated_then_javascript_forms_and_omissions_are_current() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let result = std::process::Command::new("python3")
        .args(["-I", "tools/gen_wasm_number_forms.py", "--check"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}
