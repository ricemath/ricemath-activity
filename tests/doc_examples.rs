//! README examples and documentation acceptance checks through the public API.

// Given the README quick start, when it runs, then Wilson returns finite activity logarithms.
#[test]
fn readme_block_1() -> Result<(), ricemath_activity::Error> {
    use ricemath_activity::{Interaction, WILSON_WORK, wilson_ln_gamma};
    // Example parameters; replace them with parameters fitted for your mixture.
    let a = [0.0_f64, -0.3, 0.2, 0.0];
    let lambda = Interaction::new(2, &a, &[], &[], &[])?;
    let x = [0.4, 0.6];
    let mut work = [0.0; WILSON_WORK * 2];
    let mut ln_gamma = [0.0; 2];
    wilson_ln_gamma(&lambda, 350.0, &x, &mut work, &mut ln_gamma)?;
    assert!(ln_gamma.iter().all(|value| value.is_finite()));
    Ok::<(), ricemath_activity::Error>(())
}

// Given root re-exports, when reading the index, then every function has an output and inputs.
#[test]
fn readme_indexes_every_root_function() {
    let readme = include_str!("../README.md");
    let root = include_str!("../src/lib.rs");
    for export in root.split("pub use ").skip(1) {
        let Some((declaration, _)) = export.split_once(';') else {
            continue;
        };
        let Some((_, names)) = declaration.split_once("::{") else {
            continue;
        };
        for name in names.split([',', '}']).map(str::trim) {
            if !name.is_empty() && name.chars().all(|c| c.is_ascii_lowercase() || c == '_') {
                let prefix = format!("| `{name}` |");
                let row = readme.lines().find(|line| line.starts_with(&prefix));
                assert!(row.is_some(), "missing function: {name}");
                if let Some(row) = row {
                    assert_eq!(row.split('|').count(), 6, "index columns: {name}");
                    assert!(
                        row.split('|')
                            .skip(1)
                            .take(4)
                            .all(|cell| !cell.trim().is_empty())
                    );
                }
            }
        }
    }
}

// Given a README landing page, when read in order, then its sections and tested example exist.
#[test]
fn readme_sections_and_example_match() {
    let readme = include_str!("../README.md");
    let mut remainder = readme;
    for heading in [
        "# ricemath-activity",
        "## What you can compute",
        "## Install and compute Wilson activity coefficients",
        "## Function index",
        "## Handle errors and supply valid inputs",
        "## Accuracy and validation",
        "## Citations and licence",
    ] {
        let found = remainder.split_once(heading);
        assert!(
            found.is_some(),
            "missing or out-of-order heading: {heading}"
        );
        if let Some((_, rest)) = found {
            remainder = rest;
        }
    }
    let source = include_str!("doc_examples.rs");
    let body = source
        .split_once("fn readme_block_1() -> Result<(), ricemath_activity::Error> {\n")
        .and_then(|(_, rest)| rest.split_once("\n}"));
    assert!(body.is_some());
    if let Some((body, _)) = body {
        let example = body
            .lines()
            .map(|line| line.strip_prefix("    ").unwrap_or(line))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(readme.contains(&format!("```rust\n{example}\n```")));
    }
    assert_eq!(readme.matches("```rust\n").count(), 1);
}

fn quoted_values(line: &str) -> Vec<&str> {
    line.split('"').skip(1).step_by(2).collect()
}

// Given package and repository metadata, when checked, then discovery fields meet the limits.
#[test]
fn metadata_meets_discovery_limits() {
    let cargo = include_str!("../Cargo.toml");
    let metadata = include_str!("../docs/metadata.toml");
    for (document, maximum) in [(cargo, 200), (metadata, 350)] {
        let description = document
            .lines()
            .find(|line| line.starts_with("description = "));
        assert!(description.is_some());
        if let Some(line) = description {
            assert!(
                quoted_values(line)
                    .iter()
                    .all(|value| !value.is_empty() && value.len() <= maximum)
            );
        }
    }
    for (document, key, minimum, maximum) in [
        (cargo, "keywords", 1, 5),
        (metadata, "topics", 1, 20),
        (metadata, "search_phrases", 10, 20),
    ] {
        let entry = document
            .lines()
            .find(|line| line.starts_with(&format!("{key} = ")));
        assert!(entry.is_some(), "missing {key}");
        if let Some(line) = entry {
            let values = quoted_values(line);
            assert!((minimum..=maximum).contains(&values.len()), "{key} count");
            if key != "search_phrases" {
                assert!(values.iter().all(|value| !value.is_empty()
                    && value.chars().all(|c| c.is_ascii_lowercase() || c == '-')));
            }
        }
    }
    assert!(cargo.contains("categories = [\"science\", \"no-std\"]"));
}

// Given the first four README tasks, when opened, then guides and tested examples match.
#[test]
fn guides_have_sections_and_matching_examples() {
    let pages = [
        ("activity-coefficients-wilson-nrtl-uniquac", include_str!("../docs/guide/activity-coefficients-wilson-nrtl-uniquac.md")),
        ("activity-coefficients-unifac-dortmund", include_str!("../docs/guide/activity-coefficients-unifac-dortmund.md")),
        ("activity-coefficients-regular-solution-flory-huggins", include_str!("../docs/guide/activity-coefficients-regular-solution-flory-huggins.md")),
        ("activity-coefficients-margules-van-laar", include_str!("../docs/guide/activity-coefficients-margules-van-laar.md")),
    ];
    let tests = include_str!("doc_examples.rs");
    let report = include_str!("../docs/validation-report.json");
    for (name, page) in pages {
        assert!(include_str!("../README.md").contains(&format!("docs/guide/{name}.md")));
        assert!(page.lines().count() <= 70, "page too long: {name}");
        for heading in ["## Compute", "## Supply inputs", "## Handle errors", "## Accuracy", "## Avoid pitfalls", "## Related"] {
            assert!(page.contains(heading), "missing {heading}: {name}");
        }
        assert_eq!(page.matches("```rust\n").count(), 1);
        let example = page.split_once("```rust\n").unwrap().1.split_once("\n```").unwrap().0;
        let signature = format!("fn {}_block_1() -> Result<(), ricemath_activity::Error> {{\n", name.replace('-', "_"));
        let body = tests.split_once(&signature).unwrap().1.split_once("\n}").unwrap().0;
        let body = body.lines().map(|line| line.strip_prefix("    ").unwrap_or(line)).collect::<Vec<_>>().join("\n");
        assert_eq!(body, example, "example drift: {name}");
        // Given report errors, when documented, then both float columns retain exact values.
        for row in page.lines().filter(|line| line.starts_with("| `") && line.contains("_gamma` |") || line.starts_with("| `") && line.contains("_excess` |")) {
            let cells = row.split('|').map(str::trim).collect::<Vec<_>>();
            let key = cells[1].trim_matches('`');
            for (kind, documented) in [("f64", cells[2]), ("f32", cells[3])] {
                let prefix = format!("{{\"key\":\"{key}\",\"type\":\"{kind}\"");
                let entry = report.lines().find(|line| line.starts_with(&prefix)).unwrap();
                let worst = entry.split_once("\"worst\":").unwrap().1.trim_end_matches([',', '}']);
                assert_eq!(documented, worst, "accuracy drift: {key} {kind}");
            }
        }
    }
}
