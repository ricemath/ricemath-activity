//! Checks that docs/uncertainty-scope.md lists each public function of src/.
use std::collections::BTreeSet;

const DOC: &str = include_str!("../docs/uncertainty-scope.md");

fn public_names() -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for entry in std::fs::read_dir("src").unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|x| x != "rs") {
            continue;
        }
        // The uncertain modules hold the `_u` and `_propagate` forms; the table lists the
        // plain functions that they extend.
        if path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with("uncertain"))
        {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        for line in text.lines().map(str::trim) {
            let rest = line
                .strip_prefix("pub const fn ")
                .or_else(|| line.strip_prefix("pub fn "));
            if let Some(rest) = rest {
                let name = rest.split(['<', '(']).next().unwrap();
                if !name.starts_with('$') {
                    names.insert(name.to_string());
                }
            }
        }
    }
    names
}

/// Rows of the table: (name, scope, reason).
fn rows() -> Vec<(String, String, String)> {
    DOC.lines()
        .filter(|l| l.starts_with("| `"))
        .map(|l| {
            let c: Vec<&str> = l.trim_matches('|').split('|').map(str::trim).collect();
            (
                c[0].trim_matches('`').to_string(),
                c[1].to_string(),
                c[2].to_string(),
            )
        })
        .collect()
}

// Given the public functions of src/, when the table is read, then each one is a row with
// "in scope" or "not in scope" and a reason.
#[test]
fn each_public_function_is_in_the_table() {
    let rows = rows();
    for name in public_names() {
        let row = rows.iter().find(|r| r.0 == name);
        let row = row.unwrap_or_else(|| panic!("{name} is not in docs/uncertainty-scope.md"));
        assert!(
            row.1 == "in scope" || row.1 == "not in scope",
            "{name}: {}",
            row.1
        );
        assert!(!row.2.is_empty(), "{name}: no reason");
    }
}

// Given the table, then it has no row for a function that does not exist, and no repeated row.
#[test]
fn table_has_no_unknown_or_repeated_row() {
    let names = public_names();
    let rows = rows();
    let mut seen = BTreeSet::new();
    for r in &rows {
        assert!(names.contains(&r.0), "{} is not a public function", r.0);
        assert!(seen.insert(r.0.clone()), "{} is repeated", r.0);
    }
}

// Given a function in scope, then the page says where its seams are.
#[test]
fn page_has_seam_sections() {
    assert!(DOC.contains("### van Laar functions at `a12 = a21 = 0`"));
    assert!(DOC.contains("### Zero ionic strength or molality"));
    assert!(DOC.contains("scope_seams.py"));
}
