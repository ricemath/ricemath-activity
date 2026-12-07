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

// Given README task guides, when opened, then sections, examples and report values match.
#[test]
fn guides_have_sections_and_matching_examples() {
    let pages = [
        (
            "activity-coefficients-wilson-nrtl-uniquac",
            include_str!("../docs/guide/activity-coefficients-wilson-nrtl-uniquac.md"),
        ),
        (
            "activity-coefficients-unifac-dortmund",
            include_str!("../docs/guide/activity-coefficients-unifac-dortmund.md"),
        ),
        (
            "activity-coefficients-regular-solution-flory-huggins",
            include_str!("../docs/guide/activity-coefficients-regular-solution-flory-huggins.md"),
        ),
        (
            "activity-coefficients-margules-van-laar",
            include_str!("../docs/guide/activity-coefficients-margules-van-laar.md"),
        ),
        (
            "bubble-dew-pressure-modified-raoult",
            include_str!("../docs/guide/bubble-dew-pressure-modified-raoult.md"),
        ),
    ];
    let tests = include_str!("doc_examples.rs");
    let report = include_str!("../docs/validation-report.json");
    for (name, page) in pages {
        assert!(include_str!("../README.md").contains(&format!("docs/guide/{name}.md")));
        assert!(page.lines().count() <= 70, "page too long: {name}");
        for heading in
            "Compute|Supply inputs|Handle errors|Accuracy|Avoid pitfalls|Related".split('|')
        {
            assert!(
                page.contains(&format!("## {heading}")),
                "missing {heading}: {name}"
            );
        }
        assert_eq!(page.matches("```rust\n").count(), 1);
        let example = page
            .split("```rust\n")
            .nth(1)
            .unwrap()
            .split("\n```")
            .next()
            .unwrap();
        let signature = format!("fn {}_block_1(", name.replace('-', "_"));
        let function = tests.split_once(&signature).unwrap().1;
        let body = function.split_once("{\n").unwrap().1;
        let indented = format!("    {}", example.replace('\n', "\n    "));
        assert!(
            body.starts_with(&format!("{indented}\n}}")),
            "example drift: {name}"
        );
        // Given report errors, when documented, then both float columns retain exact values.
        let accuracy = page.split_once("## Accuracy").unwrap().1;
        for row in accuracy.lines().filter(|line| {
            line.starts_with("| `")
                && (line.contains("_gamma` |")
                    || line.contains("_excess` |")
                    || line.contains("_pressure` |"))
        }) {
            let cells = row.split('|').map(str::trim).collect::<Vec<_>>();
            let key = cells[1].trim_matches('`');
            for (kind, documented) in [("f64", cells[2]), ("f32", cells[3])] {
                let prefix = format!("{{\"key\":\"{key}\",\"type\":\"{kind}\"");
                let ending = format!("\"worst\":{documented}}}");
                assert!(
                    report.lines().any(|line| line.starts_with(&prefix)
                        && line.trim_end_matches(',').ends_with(&ending)),
                    "accuracy drift: {key} {kind}"
                );
            }
        }
    }
}

#[test]
fn activity_coefficients_margules_van_laar_block_1() -> Result<(), ricemath_activity::Error> {
    use ricemath_activity::{
        margules_gibbs_excess, margules_ln_gamma, van_laar_gibbs_excess, van_laar_ln_gamma,
    };
    let (a12, a21, x1) = (0.0_f64, 0.0, 0.4); // dimensionless
    let margules = margules_ln_gamma(a12, a21, x1)?;
    let van_laar = van_laar_ln_gamma(a12, a21, x1)?;
    let gm = margules_gibbs_excess(a12, a21, x1)?;
    let gv = van_laar_gibbs_excess(a12, a21, x1)?;
    println!("Margules ln gamma = {margules:?}; gE/(R T) = {gm}");
    println!("van Laar ln gamma = {van_laar:?}; gE/(R T) = {gv}");
    let ideal = margules.iter().chain(&van_laar);
    assert!(ideal.into_iter().all(|value| value.abs() <= f64::EPSILON));
    Ok::<(), ricemath_activity::Error>(())
}

#[test]
fn activity_coefficients_regular_solution_flory_huggins_block_1()
-> Result<(), ricemath_activity::Error> {
    use ricemath_activity::{
        GAS_CONSTANT, regular_flory_huggins_gibbs_excess, regular_flory_huggins_ln_gamma,
        regular_gibbs_excess, regular_ln_gamma,
    };
    let v = [1.0e-4_f64, 2.0e-4]; // m^3/mol
    let delta = [20_000.0, 15_000.0]; // Pa^(1/2)
    let (t, x) = (300.0, [0.4, 0.6]); // K, mole amounts
    let mut out = [0.0; 2]; // no scratch needed
    regular_ln_gamma(&v, &delta, t, &x, &mut out)?;
    let g = regular_gibbs_excess(&v, &delta, t, &x)?;
    println!("Regular ln gamma = {out:?}; gE/(R T) = {g}");
    regular_flory_huggins_ln_gamma(&v, &delta, t, &x, &mut out)?;
    let g = regular_flory_huggins_gibbs_excess(&v, &delta, t, &x)?;
    let joules_per_mol = g * GAS_CONSTANT * t;
    println!("With Flory-Huggins ln gamma = {out:?}; gE = {joules_per_mol} J/mol");
    Ok::<(), ricemath_activity::Error>(())
}

#[test]
fn activity_coefficients_unifac_dortmund_block_1() -> Result<(), ricemath_activity::Error> {
    use ricemath_activity::{
        Groups, Interaction, unifac_dortmund_ln_gamma, unifac_ln_gamma, unifac_work_len,
    };
    let r = [0.9_f64, 0.67, 1.0]; // dimensionless subgroup volumes
    let q = [0.85, 0.54, 1.2]; // dimensionless subgroup areas
    let nu = [2.0, 4.0, 0.0, 1.0, 1.0, 1.0]; // component-major counts
    let groups = Groups::new(2, 2, &r, &q, &[0, 0, 1], &nu)?;
    let psi = Interaction::new(2, &[], &[], &[], &[])?; // ln psi = 0
    let (t, x) = (300.0, [0.4, 0.6]); // K, mole amounts
    let mut work = [0.0; unifac_work_len(2, 3)]; // f64 scratch
    let mut out = [0.0; 2];
    unifac_ln_gamma(&groups, &psi, t, &x, &mut work, &mut out)?;
    println!("Original UNIFAC ln gamma = {out:?}");
    unifac_dortmund_ln_gamma(&groups, &psi, t, &x, &mut work, &mut out)?;
    println!("Dortmund UNIFAC ln gamma = {out:?}");
    Ok::<(), ricemath_activity::Error>(())
}

#[test]
fn activity_coefficients_wilson_nrtl_uniquac_block_1() -> Result<(), ricemath_activity::Error> {
    use ricemath_activity::{
        Interaction, NRTL_WORK, nrtl_ln_gamma, uniquac_ln_gamma, wilson_ln_gamma,
    };
    let a = [0.0_f64, -0.3, 0.2, 0.0]; // dimensionless
    let interaction = Interaction::new(2, &a, &[], &[], &[])?;
    let (t, x) = (350.0, [0.4, 0.6]); // K, mole amounts
    let (mut work, mut out) = ([0.0; NRTL_WORK * 2], [0.0; 2]);
    wilson_ln_gamma(&interaction, t, &x, &mut work, &mut out)?;
    println!("Wilson ln gamma = {out:?}");
    let alpha = [0.0, 0.3, 0.3, 0.0]; // dimensionless, row-major
    nrtl_ln_gamma(&interaction, &alpha, t, &x, &mut work, &mut out)?;
    println!("NRTL ln gamma = {out:?}");
    let (r, q) = ([2.1, 0.92], [1.97, 1.4]); // dimensionless
    uniquac_ln_gamma(&r, &q, &interaction, t, &x, &mut work, &mut out)?;
    println!("UNIQUAC ln gamma = {out:?}");
    Ok::<(), ricemath_activity::Error>(())
}

// Given README task links, when checked, then each has a guide or an explicit backlog entry.
#[test]
fn guide_index_covers_readme_tasks() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md")).unwrap();
    assert!(index.contains("## Which function do I need?"));
    let readme = include_str!("../README.md");
    for target in markdown_links(readme)
        .filter(|target| target.starts_with("docs/guide/") && *target != "docs/guide/index.md")
    {
        let filename = target.strip_prefix("docs/guide/").unwrap();
        assert!(index.contains(filename), "unindexed task: {target}");
        assert!(root.join(target).is_file() || index.contains("## Pages still to write"));
    }
    for question in [
        "activity coefficient",
        "excess Gibbs",
        "group contribution",
        "bubble",
        "dew",
    ] {
        assert!(
            index.contains(question),
            "missing question or synonym: {question}"
        );
    }
}

fn markdown_links(document: &str) -> impl Iterator<Item = &str> {
    document
        .split("](")
        .skip(1)
        .map(|rest| rest.split_once(')').unwrap().0)
}

// Given README and every guide, when following links, then every target exists in the checkout.
#[test]
fn readme_and_guide_links_resolve() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|extension| extension == "md") {
            pages.push(path);
        }
    }
    for page in pages {
        let document = std::fs::read_to_string(&page).unwrap();
        for link in markdown_links(&document) {
            assert!(!link.contains("://"), "external link: {link}");
            let (target, _) = link.split_once('#').unwrap_or((link, ""));
            let target = if target.is_empty() {
                page.clone()
            } else {
                page.parent().unwrap().join(target)
            };
            assert!(target.exists(), "broken link in {}: {link}", page.display());
            assert!(target.canonicalize().unwrap().starts_with(root));
        }
    }
}

// Given the VLE guide, when run, then bubble and dew recover the example liquid.
#[test]
fn bubble_dew_pressure_modified_raoult_block_1() -> Result<(), ricemath_activity::Error> {
    use ricemath_activity::{
        Interaction, WILSON_WORK, bubble_pressure, dew_pressure, wilson_ln_gamma,
    };
    let a = [0.0_f64, -0.3, 0.2, 0.0]; // dimensionless, illustrative
    let lambda = Interaction::new(2, &a, &[], &[], &[])?;
    let t = 350.0; // K
    let psat = [20.0, 80.0]; // one common pressure unit
    let liquid = [0.25, 0.75]; // mole amounts
    let mut model_work = [0.0; WILSON_WORK * 2];
    let mut activity =
        |x: &[f64], out: &mut [f64]| wilson_ln_gamma(&lambda, t, x, &mut model_work, out);
    let mut vapor = [0.0; 2];
    let bubble = bubble_pressure(&psat, &liquid, &mut activity, &mut vapor)?;
    let (mut dew_work, mut recovered) = ([0.0; 2], [0.0; 2]);
    let dew = dew_pressure(&psat, &vapor, &mut activity, &mut dew_work, &mut recovered)?;
    println!("Bubble pressure = {bubble}; vapor fractions = {vapor:?}");
    println!("Dew pressure = {dew}; liquid fractions = {recovered:?}");
    assert!((dew - bubble).abs() <= 1024.0 * f64::EPSILON * bubble);
    for (actual, expected) in recovered.iter().zip(liquid) {
        assert!((actual - expected).abs() <= 1024.0 * f64::EPSILON);
    }
    Ok::<(), ricemath_activity::Error>(())
}

// Given the VLE public docs, when read, then accepted and rejected infinity callback outcomes are stated.
#[test]
fn vle_docs_state_callback_infinity_limits() {
    let vle = include_str!("../src/vle.rs");
    assert!(vle.contains("`ln_gamma` of negative infinity is accepted"));
    assert!(vle.contains("`ln_gamma` of positive infinity is accepted"));
}

// Given shared items and release summaries, when read, then metadata and scope statements are honest.
#[test]
fn shared_items_and_release_scope_are_documented() {
    let lib = include_str!("../src/lib.rs");
    assert!(lib.contains("`read: none`") && lib.contains("`locator: missing`"));
    assert!(lib.contains("Not included: parameter tables"));
    let float = include_str!("../src/float.rs");
    let error = include_str!("../src/error.rs");
    for file in [float, error] {
        assert!(file.contains("Precision: not applicable") && file.contains("# Examples"));
    }
    let readme = include_str!("../README.md");
    assert!(readme.contains("module-qualified derivative functions"));
}
