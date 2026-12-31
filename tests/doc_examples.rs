//! README examples and documentation acceptance checks through the public API.

use core::cell::RefCell;
use core::fmt::Write as _;

thread_local! {
    static PRINTED: RefCell<String> = const { RefCell::new(String::new()) };
}

/// The README examples call `println!`. In this file the macro keeps the text, so a test can compare it.
macro_rules! println {
    ($($arg:tt)*) => {{
        use core::fmt::Write as _;
        $crate::PRINTED.with(|printed| {
            let mut printed = printed.borrow_mut();
            let _ = writeln!(printed, $($arg)*);
        });
    }};
}

/// Runs one example and returns the text that it printed.
fn printed_by(run: fn() -> Result<(), ricemath_activity::Error>) -> String {
    PRINTED.with(|printed| printed.borrow_mut().clear());
    assert!(run().is_ok());
    PRINTED.with(|printed| printed.borrow().clone())
}

/// The tested source of one README example: the lines between the README markers of its module.
fn tested_source(id: &str) -> String {
    let source = include_str!("doc_examples.rs");
    let start = format!("mod ex_{id} {{\n");
    let module = source
        .split_once(start.as_str())
        .and_then(|(_, rest)| rest.split_once("\n}\n"))
        .map_or("", |(module, _)| module);
    let lines: Vec<&str> = module.lines().collect();
    let begin = lines
        .iter()
        .position(|line| line.trim() == "// README START");
    let end = lines.iter().position(|line| line.trim() == "// README END");
    let (Some(begin), Some(end)) = (begin, end) else {
        return String::new();
    };
    let body = &lines[begin + 1..end];
    let indent = body
        .iter()
        .filter(|line| !line.is_empty())
        .map(|line| line.len() - line.trim_start().len())
        .min()
        .unwrap_or(0);
    let text = body
        .iter()
        .map(|line| line.get(indent..).unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n");
    let first = lines[..begin]
        .iter()
        .rposition(|line| line.trim().starts_with("use ricemath_activity::"));
    match first {
        Some(first) => {
            let use_lines = lines[first..begin]
                .iter()
                .map(|line| line.get(indent..).unwrap_or(""))
                .collect::<Vec<_>>()
                .join("\n");
            format!("{use_lines}\n\n{text}")
        }
        None => text,
    }
}

/// The `rust` code blocks of the README, each with the text block that follows it.
fn readme_examples() -> Vec<(String, String)> {
    let readme = include_str!("../README.md");
    let mut pairs = Vec::new();
    let mut rest = readme;
    while let Some((_, after)) = rest.split_once("\n```rust\n") {
        let Some((code, after)) = after.split_once("\n```\n") else {
            break;
        };
        let printed = after
            .strip_prefix("\nIt prints:\n\n```text\n")
            .and_then(|text| text.split_once("\n```\n"))
            .map_or("", |(text, _)| text);
        pairs.push((code.to_string(), format!("{printed}\n")));
        rest = after;
    }
    pairs
}

/// The code of an example without its layout: line breaks, spaces and trailing commas are
/// ignored, so a README block wrapped at 72 characters equals the formatted source.
fn layout_free(text: &str) -> String {
    let mut joined = String::new();
    let mut after_comment = false;
    for line in text.lines() {
        let trimmed = line.trim();
        match trimmed.strip_prefix("//") {
            Some(rest) if after_comment => joined.push_str(rest),
            _ => joined.push_str(trimmed),
        }
        after_comment = trimmed.starts_with("//") || trimmed.contains(" //");
        joined.push(' ');
    }
    let squeezed: String = joined.chars().filter(|c| !c.is_whitespace()).collect();
    squeezed
        .replace(",)", ")")
        .replace(",}", "}")
        .replace(",]", "]")
        .replace("|{wilson_ln_gamma(", "|wilson_ln_gamma(")
        .replace("out)};", "out);")
}

type Run = fn() -> Result<(), ricemath_activity::Error>;

fn entry(id: &'static str, run: Run) -> (&'static str, Run) {
    (id, run)
}

// Given the README examples, when the tests run, then each example block is the tested source,
// and its printed result is the text block after it.
#[test]
fn readme_examples_run_and_print_the_text_after_them() {
    let runs = [
        entry("quick_start", ex_quick_start::run),
        entry("quick_start_error", ex_quick_start_error::run),
        entry("wilson_ln_gamma", ex_wilson_ln_gamma::run),
        entry("wilson_gibbs_excess", ex_wilson_gibbs_excess::run),
        entry("nrtl_ln_gamma", ex_nrtl_ln_gamma::run),
        entry("nrtl_gibbs_excess", ex_nrtl_gibbs_excess::run),
        entry("uniquac_ln_gamma", ex_uniquac_ln_gamma::run),
        entry("uniquac_gibbs_excess", ex_uniquac_gibbs_excess::run),
        entry("unifac_work_len", || {
            ex_unifac_work_len::run();
            Ok(())
        }),
        entry("unifac_ln_gamma", ex_unifac_ln_gamma::run),
        entry("unifac_gibbs_excess", ex_unifac_gibbs_excess::run),
        entry("unifac_dortmund_ln_gamma", ex_unifac_dortmund_ln_gamma::run),
        entry(
            "unifac_dortmund_gibbs_excess",
            ex_unifac_dortmund_gibbs_excess::run,
        ),
        entry("regular_ln_gamma", ex_regular_ln_gamma::run),
        entry("regular_gibbs_excess", ex_regular_gibbs_excess::run),
        entry(
            "regular_flory_huggins_ln_gamma",
            ex_regular_flory_huggins_ln_gamma::run,
        ),
        entry(
            "regular_flory_huggins_gibbs_excess",
            ex_regular_flory_huggins_gibbs_excess::run,
        ),
        entry("margules_ln_gamma", ex_margules_ln_gamma::run),
        entry("margules_gibbs_excess", ex_margules_gibbs_excess::run),
        entry("van_laar_ln_gamma", ex_van_laar_ln_gamma::run),
        entry("van_laar_gibbs_excess", ex_van_laar_gibbs_excess::run),
        entry("bubble_pressure", ex_bubble_pressure::run),
        entry("dew_pressure", ex_dew_pressure::run),
    ];
    let pairs = readme_examples();
    assert_eq!(pairs.len(), runs.len(), "README example count");
    let mut actual_text = String::new();
    let mut faults = Vec::new();
    for ((id, run), (code, printed)) in runs.iter().zip(&pairs) {
        let tested = tested_source(id);
        if tested.is_empty() || layout_free(&tested) != layout_free(code) {
            faults.push(format!("{id}: the README block is not the tested source"));
        }
        let actual = printed_by(*run);
        let _ = writeln!(actual_text, "ACTUAL {id} {actual:?}");
        if &actual != printed {
            faults.push(format!("{id}: the printed text differs"));
        }
    }
    assert!(faults.is_empty(), "{faults:#?}\n{actual_text}");
}

// Given root re-exports, when reading the README, then every function has its own section.
#[test]
fn readme_has_a_section_for_every_root_function() {
    let readme = include_str!("../README.md");
    let root = include_str!("../src/lib.rs");
    for export in root.split("pub use ").skip(1) {
        let Some((declaration, _)) = export.split_once(';') else {
            continue;
        };
        let Some((module, names)) = declaration.split_once("::{") else {
            continue;
        };
        let generated = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("src/generated/{module}.rs")),
        )
        .unwrap_or_default();
        for name in names.split([',', '}']).map(str::trim) {
            // Generated wrappers inherit the documentation of their plain function.
            if (name.ends_with("_f32") || name.ends_with("_ratio"))
                && generated.contains(&format!("pub fn {name}("))
            {
                continue;
            }
            if !name.is_empty() && name.chars().all(|c| c.is_ascii_lowercase() || c == '_') {
                let heading = format!("\n### `{name}`\n");
                let (_, section) = readme
                    .split_once(heading.as_str())
                    .unwrap_or_else(|| panic!("missing section: {name}"));
                let section = section.split("\n### ").next().unwrap_or("");
                let section = section.split("\n## ").next().unwrap_or("");
                for part in [
                    "- **In plain words:** ",
                    "- **Call:**",
                    "- **Inputs:**",
                    "; unit ",
                    "- **Result:** ",
                    "- **Errors:**",
                    "- **Example:**",
                    "It prints:",
                    "- **Method:** ",
                ] {
                    assert!(section.contains(part), "{name}: missing {part}");
                }
                assert!(
                    readme.contains(&format!("](#{name})")),
                    "no index link: {name}"
                );
            }
        }
    }
}

// Given a README landing page, when read in order, then its sections come in the planned order.
#[test]
fn readme_sections_are_in_order() {
    let readme = format!("\n{}", include_str!("../README.md"));
    let mut remainder = readme.as_str();
    for heading in [
        "\n# ricemath-activity\n",
        "\n**Languages:** ",
        "\n## Install\n",
        "\n## Quick start\n",
        "\n## Functions\n",
        "\n## Errors\n",
        "\n## Number types\n",
        "\n## Accuracy\n",
        "\n## Sources\n",
        "\n## Release notes\n",
        "\n## Help\n",
        "\n<!-- user-page -->",
    ] {
        let found = remainder.split_once(heading);
        assert!(
            found.is_some(),
            "missing or out-of-order heading: {heading:?}"
        );
        if let Some((_, rest)) = found {
            remainder = rest;
        }
    }
    assert!(!readme.contains("\n## Other languages"));
}

mod ex_quick_start {
    // README START
    use ricemath_activity::{Error, Interaction, WILSON_WORK, wilson_ln_gamma};

    fn main() -> Result<(), Error> {
        // Example parameters; replace them with parameters fitted for your mixture.
        let a = [0.0_f64, -0.3, 0.2, 0.0];
        let lambda = Interaction::new(2, &a, &[], &[], &[])?;
        let x = [0.4, 0.6]; // mole amounts
        let mut work = [0.0; WILSON_WORK * 2];
        let mut ln_gamma = [0.0; 2];
        wilson_ln_gamma(&lambda, 350.0, &x, &mut work, &mut ln_gamma)?; // 350 K
        println!("ln gamma = {ln_gamma:?}");
        Ok(())
    }
    // README END
    pub(super) fn run() -> Result<(), Error> {
        main()
    }
}

mod ex_quick_start_error {
    // README START
    use ricemath_activity::{Error, Interaction, WILSON_WORK, wilson_ln_gamma};

    fn main() -> Result<(), Error> {
        let lambda = Interaction::new(2, &[], &[], &[], &[])?;
        let mut work = [0.0; WILSON_WORK * 2];
        let mut ln_gamma = [0.0; 2];
        // The temperature must be more than 0 K, so this call gives an error.
        let result = wilson_ln_gamma(&lambda, 0.0, &[0.4, 0.6], &mut work, &mut ln_gamma);
        match result {
            Ok(()) => println!("ln gamma = {ln_gamma:?}"),
            Err(error) => println!("error: {error}"),
        }
        Ok(())
    }
    // README END
    pub(super) fn run() -> Result<(), Error> {
        main()
    }
}

mod ex_wilson_ln_gamma {
    pub(super) fn run() -> Result<(), ricemath_activity::Error> {
        use ricemath_activity::{Interaction, WILSON_WORK, wilson_ln_gamma};
        // README START
        let a = [0.0_f64, -0.3, 0.2, 0.0]; // dimensionless
        let lambda = Interaction::new(2, &a, &[], &[], &[])?;
        let (t, x) = (350.0, [0.4, 0.6]); // K, mole amounts
        let mut work = [0.0; WILSON_WORK * 2];
        let mut out = [0.0; 2];
        wilson_ln_gamma(&lambda, t, &x, &mut work, &mut out)?;
        println!("ln gamma = {out:?}");
        // README END
        Ok(())
    }
}

mod ex_wilson_gibbs_excess {
    pub(super) fn run() -> Result<(), ricemath_activity::Error> {
        use ricemath_activity::{Interaction, wilson_gibbs_excess};
        // README START
        let a = [0.0_f64, -0.3, 0.2, 0.0]; // dimensionless
        let lambda = Interaction::new(2, &a, &[], &[], &[])?;
        let (t, x) = (350.0, [0.4, 0.6]); // K, mole amounts
        let g = wilson_gibbs_excess(&lambda, t, &x)?;
        println!("gE/(R T) = {g}");
        // README END
        Ok(())
    }
}

mod ex_nrtl_ln_gamma {
    pub(super) fn run() -> Result<(), ricemath_activity::Error> {
        use ricemath_activity::{Interaction, NRTL_WORK, nrtl_ln_gamma};
        // README START
        let a = [0.0_f64, -0.3, 0.2, 0.0]; // dimensionless
        let tau = Interaction::new(2, &a, &[], &[], &[])?;
        let (t, x) = (350.0, [0.4, 0.6]); // K, mole amounts
        let alpha = [0.0, 0.3, 0.3, 0.0]; // dimensionless, row by row
        let mut work = [0.0; NRTL_WORK * 2];
        let mut out = [0.0; 2];
        nrtl_ln_gamma(&tau, &alpha, t, &x, &mut work, &mut out)?;
        println!("ln gamma = {out:?}");
        // README END
        Ok(())
    }
}

mod ex_nrtl_gibbs_excess {
    pub(super) fn run() -> Result<(), ricemath_activity::Error> {
        use ricemath_activity::{Interaction, nrtl_gibbs_excess};
        // README START
        let a = [0.0_f64, -0.3, 0.2, 0.0]; // dimensionless
        let tau = Interaction::new(2, &a, &[], &[], &[])?;
        let (t, x) = (350.0, [0.4, 0.6]); // K, mole amounts
        let alpha = [0.0, 0.3, 0.3, 0.0]; // dimensionless, row by row
        let g = nrtl_gibbs_excess(&tau, &alpha, t, &x)?;
        println!("gE/(R T) = {g}");
        // README END
        Ok(())
    }
}

mod ex_uniquac_ln_gamma {
    pub(super) fn run() -> Result<(), ricemath_activity::Error> {
        use ricemath_activity::{Interaction, UNIQUAC_WORK, uniquac_ln_gamma};
        // README START
        let a = [0.0_f64, -0.3, 0.2, 0.0]; // dimensionless
        let tau = Interaction::new(2, &a, &[], &[], &[])?;
        let (t, x) = (350.0, [0.4, 0.6]); // K, mole amounts
        let (r, q) = ([2.1, 0.92], [1.97, 1.4]); // dimensionless
        let mut work = [0.0; UNIQUAC_WORK * 2];
        let mut out = [0.0; 2];
        uniquac_ln_gamma(&r, &q, &tau, t, &x, &mut work, &mut out)?;
        println!("ln gamma = {out:?}");
        // README END
        Ok(())
    }
}

mod ex_uniquac_gibbs_excess {
    pub(super) fn run() -> Result<(), ricemath_activity::Error> {
        use ricemath_activity::{Interaction, uniquac_gibbs_excess};
        // README START
        let a = [0.0_f64, -0.3, 0.2, 0.0]; // dimensionless
        let tau = Interaction::new(2, &a, &[], &[], &[])?;
        let (t, x) = (350.0, [0.4, 0.6]); // K, mole amounts
        let (r, q) = ([2.1, 0.92], [1.97, 1.4]); // dimensionless
        let g = uniquac_gibbs_excess(&r, &q, &tau, t, &x)?;
        println!("gE/(R T) = {g}");
        // README END
        Ok(())
    }
}

mod ex_unifac_work_len {
    pub(super) fn run() {
        use ricemath_activity::unifac_work_len;
        // README START
        let len = unifac_work_len(2, 3); // 2 components, 3 subgroups
        println!("scratch entries = {len}");
        // README END
    }
}

mod ex_unifac_ln_gamma {
    pub(super) fn run() -> Result<(), ricemath_activity::Error> {
        use ricemath_activity::{Groups, Interaction, unifac_ln_gamma, unifac_work_len};
        // README START
        let r = [0.9_f64, 0.67, 1.0]; // dimensionless subgroup volumes
        let q = [0.85, 0.54, 1.2]; // dimensionless subgroup areas
        let nu = [2.0, 4.0, 0.0, 1.0, 1.0, 1.0]; // component-major counts
        let groups = Groups::new(2, 2, &r, &q, &[0, 0, 1], &nu)?;
        let psi = Interaction::new(2, &[], &[], &[], &[])?; // ln psi = 0
        let (t, x) = (300.0, [0.4, 0.6]); // K, mole amounts
        let mut work = [0.0; unifac_work_len(2, 3)];
        let mut out = [0.0; 2];
        unifac_ln_gamma(&groups, &psi, t, &x, &mut work, &mut out)?;
        println!("ln gamma = {out:?}");
        // README END
        Ok(())
    }
}

mod ex_unifac_gibbs_excess {
    pub(super) fn run() -> Result<(), ricemath_activity::Error> {
        use ricemath_activity::{Groups, Interaction, unifac_gibbs_excess, unifac_work_len};
        // README START
        let r = [0.9_f64, 0.67, 1.0]; // dimensionless subgroup volumes
        let q = [0.85, 0.54, 1.2]; // dimensionless subgroup areas
        let nu = [2.0, 4.0, 0.0, 1.0, 1.0, 1.0]; // component-major counts
        let groups = Groups::new(2, 2, &r, &q, &[0, 0, 1], &nu)?;
        let psi = Interaction::new(2, &[], &[], &[], &[])?; // ln psi = 0
        let (t, x) = (300.0, [0.4, 0.6]); // K, mole amounts
        let mut work = [0.0; unifac_work_len(2, 3)];
        let g = unifac_gibbs_excess(&groups, &psi, t, &x, &mut work)?;
        println!("gE/(R T) = {g}");
        // README END
        Ok(())
    }
}

mod ex_unifac_dortmund_ln_gamma {
    pub(super) fn run() -> Result<(), ricemath_activity::Error> {
        use ricemath_activity::{Groups, Interaction, unifac_dortmund_ln_gamma, unifac_work_len};
        // README START
        let r = [0.9_f64, 0.67, 1.0]; // dimensionless subgroup volumes
        let q = [0.85, 0.54, 1.2]; // dimensionless subgroup areas
        let nu = [2.0, 4.0, 0.0, 1.0, 1.0, 1.0]; // component-major counts
        let groups = Groups::new(2, 2, &r, &q, &[0, 0, 1], &nu)?;
        let psi = Interaction::new(2, &[], &[], &[], &[])?; // ln psi = 0
        let (t, x) = (300.0, [0.4, 0.6]); // K, mole amounts
        let mut work = [0.0; unifac_work_len(2, 3)];
        let mut out = [0.0; 2];
        unifac_dortmund_ln_gamma(&groups, &psi, t, &x, &mut work, &mut out)?;
        println!("ln gamma = {out:?}");
        // README END
        Ok(())
    }
}

mod ex_unifac_dortmund_gibbs_excess {
    pub(super) fn run() -> Result<(), ricemath_activity::Error> {
        use ricemath_activity::{
            Groups, Interaction, unifac_dortmund_gibbs_excess, unifac_work_len,
        };
        // README START
        let r = [0.9_f64, 0.67, 1.0]; // dimensionless subgroup volumes
        let q = [0.85, 0.54, 1.2]; // dimensionless subgroup areas
        let nu = [2.0, 4.0, 0.0, 1.0, 1.0, 1.0]; // component-major counts
        let groups = Groups::new(2, 2, &r, &q, &[0, 0, 1], &nu)?;
        let psi = Interaction::new(2, &[], &[], &[], &[])?; // ln psi = 0
        let (t, x) = (300.0, [0.4, 0.6]); // K, mole amounts
        let mut work = [0.0; unifac_work_len(2, 3)];
        let g = unifac_dortmund_gibbs_excess(&groups, &psi, t, &x, &mut work)?;
        println!("gE/(R T) = {g}");
        // README END
        Ok(())
    }
}

mod ex_regular_ln_gamma {
    pub(super) fn run() -> Result<(), ricemath_activity::Error> {
        use ricemath_activity::regular_ln_gamma;
        // README START
        let v = [1.0e-4_f64, 2.0e-4]; // m^3/mol
        let delta = [20_000.0, 15_000.0]; // Pa^(1/2)
        let (t, x) = (300.0, [0.4, 0.6]); // K, mole amounts
        let mut out = [0.0; 2];
        regular_ln_gamma(&v, &delta, t, &x, &mut out)?;
        println!("ln gamma = {out:?}");
        // README END
        Ok(())
    }
}

mod ex_regular_gibbs_excess {
    pub(super) fn run() -> Result<(), ricemath_activity::Error> {
        use ricemath_activity::regular_gibbs_excess;
        // README START
        let v = [1.0e-4_f64, 2.0e-4]; // m^3/mol
        let delta = [20_000.0, 15_000.0]; // Pa^(1/2)
        let (t, x) = (300.0, [0.4, 0.6]); // K, mole amounts
        let g = regular_gibbs_excess(&v, &delta, t, &x)?;
        println!("gE/(R T) = {g}");
        // README END
        Ok(())
    }
}

mod ex_regular_flory_huggins_ln_gamma {
    pub(super) fn run() -> Result<(), ricemath_activity::Error> {
        use ricemath_activity::regular_flory_huggins_ln_gamma;
        // README START
        let v = [1.0e-4_f64, 2.0e-4]; // m^3/mol
        let delta = [20_000.0, 15_000.0]; // Pa^(1/2)
        let (t, x) = (300.0, [0.4, 0.6]); // K, mole amounts
        let mut out = [0.0; 2];
        regular_flory_huggins_ln_gamma(&v, &delta, t, &x, &mut out)?;
        println!("ln gamma = {out:?}");
        // README END
        Ok(())
    }
}

mod ex_regular_flory_huggins_gibbs_excess {
    pub(super) fn run() -> Result<(), ricemath_activity::Error> {
        use ricemath_activity::regular_flory_huggins_gibbs_excess;
        // README START
        let v = [1.0e-4_f64, 2.0e-4]; // m^3/mol
        let delta = [20_000.0, 15_000.0]; // Pa^(1/2)
        let (t, x) = (300.0, [0.4, 0.6]); // K, mole amounts
        let g = regular_flory_huggins_gibbs_excess(&v, &delta, t, &x)?;
        println!("gE/(R T) = {g}");
        // README END
        Ok(())
    }
}

mod ex_margules_ln_gamma {
    pub(super) fn run() -> Result<(), ricemath_activity::Error> {
        use ricemath_activity::margules_ln_gamma;
        // README START
        let (a12, a21, x1) = (0.5_f64, 0.8, 0.4); // dimensionless
        let out = margules_ln_gamma(a12, a21, x1)?;
        println!("ln gamma = {out:?}");
        // README END
        Ok(())
    }
}

mod ex_margules_gibbs_excess {
    pub(super) fn run() -> Result<(), ricemath_activity::Error> {
        use ricemath_activity::margules_gibbs_excess;
        // README START
        let (a12, a21, x1) = (0.5_f64, 0.8, 0.4); // dimensionless
        let g = margules_gibbs_excess(a12, a21, x1)?;
        println!("gE/(R T) = {g}");
        // README END
        Ok(())
    }
}

mod ex_van_laar_ln_gamma {
    pub(super) fn run() -> Result<(), ricemath_activity::Error> {
        use ricemath_activity::van_laar_ln_gamma;
        // README START
        let (a12, a21, x1) = (0.5_f64, 0.8, 0.4); // dimensionless
        let out = van_laar_ln_gamma(a12, a21, x1)?;
        println!("ln gamma = {out:?}");
        // README END
        Ok(())
    }
}

mod ex_van_laar_gibbs_excess {
    pub(super) fn run() -> Result<(), ricemath_activity::Error> {
        use ricemath_activity::van_laar_gibbs_excess;
        // README START
        let (a12, a21, x1) = (0.5_f64, 0.8, 0.4); // dimensionless
        let g = van_laar_gibbs_excess(a12, a21, x1)?;
        println!("gE/(R T) = {g}");
        // README END
        Ok(())
    }
}

mod ex_bubble_pressure {
    pub(super) fn run() -> Result<(), ricemath_activity::Error> {
        use ricemath_activity::{Interaction, WILSON_WORK, bubble_pressure, wilson_ln_gamma};
        // README START
        let a = [0.0_f64, -0.3, 0.2, 0.0]; // dimensionless
        let lambda = Interaction::new(2, &a, &[], &[], &[])?;
        let t = 350.0; // K
        let psat = [20.0, 80.0]; // one common pressure unit
        let mut model_work = [0.0; WILSON_WORK * 2];
        let activity =
            |x: &[f64], out: &mut [f64]| wilson_ln_gamma(&lambda, t, x, &mut model_work, out);
        let liquid = [0.25, 0.75]; // mole amounts
        let mut vapor = [0.0; 2];
        let p = bubble_pressure(&psat, &liquid, activity, &mut vapor)?;
        println!("bubble pressure = {p}; vapor fractions = {vapor:?}");
        // README END
        Ok(())
    }
}

mod ex_dew_pressure {
    pub(super) fn run() -> Result<(), ricemath_activity::Error> {
        use ricemath_activity::{Interaction, WILSON_WORK, dew_pressure, wilson_ln_gamma};
        // README START
        let a = [0.0_f64, -0.3, 0.2, 0.0]; // dimensionless
        let lambda = Interaction::new(2, &a, &[], &[], &[])?;
        let t = 350.0; // K
        let psat = [20.0, 80.0]; // one common pressure unit
        let mut model_work = [0.0; WILSON_WORK * 2];
        let activity =
            |x: &[f64], out: &mut [f64]| wilson_ln_gamma(&lambda, t, x, &mut model_work, out);
        let vapor = [0.5, 0.5]; // mole amounts
        let (mut work, mut liquid) = ([0.0; 2], [0.0; 2]);
        let p = dew_pressure(&psat, &vapor, activity, &mut work, &mut liquid)?;
        println!("dew pressure = {p}; liquid fractions = {liquid:?}");
        // README END
        Ok(())
    }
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
    let base = "https://github.com/ricemath/ricemath-activity/blob/main/";
    for target in markdown_links(readme)
        .filter_map(|target| target.strip_prefix(base))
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
            let base = "https://github.com/ricemath/ricemath-activity/blob/main/";
            let user_page = page.ends_with("README.md") || document.contains("<!-- user-page -->");
            let stripped = link.strip_prefix(base);
            let link = if user_page {
                stripped.unwrap_or(link)
            } else {
                link
            };
            if user_page && link.contains("://") {
                assert!(
                    [
                        "https://docs.rs/",
                        "https://justanyone.com",
                        "https://github.com/ricemath/ricemath-activity/issues"
                    ]
                    .iter()
                    .any(|allowed| link.starts_with(allowed)),
                    "external link: {link}"
                );
                continue;
            }
            assert!(!link.contains("://"), "external link: {link}");
            let (target, _) = link.split_once('#').unwrap_or((link, ""));
            let target = if target.is_empty() {
                page.clone()
            } else if user_page && stripped.is_some() {
                root.join(target)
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

// Given the worked examples page, when its displayed values are checked, then each matches a run.
#[test]
fn worked_examples_results_match_rust_runs() {
    let page = include_str!("../docs/pages/examples.md");
    let examples: [(&str, &str, Run); 3] = [
        (
            "Estimate component activity",
            "wilson_ln_gamma",
            ex_wilson_ln_gamma::run,
        ),
        (
            "Compare mixing energy with an ideal liquid",
            "regular_gibbs_excess",
            ex_regular_gibbs_excess::run,
        ),
        (
            "Find the pressure where liquid starts to boil",
            "bubble_pressure",
            ex_bubble_pressure::run,
        ),
    ];
    assert_eq!(page.matches("```rust\n").count(), 3);
    assert_eq!(page.matches("```python\n").count(), 3);
    for (heading, id, run) in examples {
        let section = page
            .split_once(&format!("## {heading}\n"))
            .unwrap_or_else(|| panic!("missing worked example: {heading}"))
            .1
            .split("\n## ")
            .next()
            .unwrap_or("");
        let rust_block = section
            .split_once("```rust\n")
            .and_then(|(_, rest)| rest.split_once("\n```").map(|(code, _)| code))
            .unwrap_or("");
        assert_eq!(
            layout_free(rust_block),
            layout_free(&tested_source(id)),
            "{heading}: Rust block is not the tested source"
        );
        let expected = printed_by(run);
        assert!(
            section.contains(&format!("```text\n{expected}```")),
            "{heading}: displayed result differs from the Rust run; expected {expected:?}"
        );
        assert!(
            section.contains("```rust\n") && section.contains("```python\n"),
            "{heading}: missing language example"
        );
    }
}
