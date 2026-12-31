//! The indexed C forms must be generated, available, and documented.
use std::process::Command;

#[test]
fn given_index_when_generated_then_all_forms_or_named_reasons_are_current() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let output = Command::new("python3")
        .args(["-I", "tools/gen_capi_number_forms.py", "--check"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let header = std::fs::read_to_string(root.join("capi/include/ricemath_activity.h")).unwrap();
    let omissions = std::fs::read_to_string(root.join("docs/c-number-form-omissions.md")).unwrap();
    let index = std::fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    for row in index.lines().skip(1) {
        let cells: Vec<_> = row.split('\t').collect();
        if cells[2] == "-" {
            continue;
        }
        let name = cells[1];
        let omitted = omissions.contains(&format!("| `{name}` |"));
        for (column, suffix) in [(3, "_f32"), (5, "_ratio"), (6, "_i64")] {
            if cells[column] != "-" {
                assert!(
                    header.contains(&format!("rm_activity_{name}{suffix}(")) || omitted,
                    "{name}{suffix}: no C form or named reason"
                );
            }
        }
    }
}
