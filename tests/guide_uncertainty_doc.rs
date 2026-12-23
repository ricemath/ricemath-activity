//! Checks the guide page `docs/guide/numbers-with-an-uncertainty.md`: each Rust example block
//! is the tested source below, and the printed output equals the output block of the page.

use ricemath_activity::Error;
use ricemath_activity::binary::{margules_gibbs_excess, van_laar_gibbs_excess};
use ricemath_activity::uncertain::Measured;
use ricemath_activity::uncertain_binary::{margules_gibbs_excess_u, van_laar_gibbs_excess_u};

const PAGE: &str = include_str!("../docs/guide/numbers-with-an-uncertainty.md");
const SELF_SRC: &str = include_str!("guide_uncertainty_doc.rs");

fn plain_text() -> Result<String, Error> {
    // PAGE START plain
    let g = margules_gibbs_excess(1.3_f64, 0.7, 0.35)?;
    let line = format!("gE/(R T) = {g:.6}");
    // PAGE END
    Ok(line)
}

fn uncertain_text() -> String {
    // PAGE START uncertain
    let a12 = Measured::new(1.3_f64, 0.01).unwrap();
    let a21 = Measured::new(0.7, 0.01).unwrap();
    let x1 = Measured::new(0.35, 0.005).unwrap();
    let r = margules_gibbs_excess_u(a12, a21, x1).unwrap();
    let line = format!("gE/(R T) = {:.6} +/- {:.6}", r.value, r.std_dev);
    // PAGE END
    line
}

fn warning_text() -> String {
    // PAGE START warning
    let a12 = Measured::new(1.3_f64, 0.01).unwrap();
    let a21 = Measured::new(0.7, 0.01).unwrap();
    let x1 = Measured::new(0.99, 0.01).unwrap();
    let r = margules_gibbs_excess_u(a12, a21, x1).unwrap();
    let w = r.warning.unwrap();
    let line = format!("{:.6} +/- {:.6}, warning: {w}", r.value, r.std_dev);
    // PAGE END
    line
}

fn unavailable_text() -> String {
    // PAGE START unavailable
    let a = Measured::new(0.0_f64, 0.1).unwrap();
    let x1 = Measured::new(0.5, 0.01).unwrap();
    let error = van_laar_gibbs_excess_u(a, a, x1).unwrap_err();
    let line = format!("error: {error}");
    // PAGE END
    line
}

/// The text of the code block that follows the marker `<!-- example: id -->`.
fn block_after(id: &str, fence: &str) -> String {
    let marker = format!("<!-- example: {id} -->");
    let rest = PAGE.split_once(marker.as_str()).map_or("", |(_, r)| r);
    let open = format!("```{fence}\n");
    let body = rest.split_once(open.as_str()).map_or("", |(_, r)| r);
    body.split_once("\n```").map_or("", |(b, _)| b).to_string()
}

fn source_of(id: &str) -> String {
    let start = format!("// PAGE START {id}\n");
    let body = SELF_SRC.split_once(start.as_str()).map_or("", |(_, r)| r);
    let body = body.split_once("// PAGE END").map_or("", |(b, _)| b);
    body.lines()
        .map(|l| l.strip_prefix("    ").unwrap_or(l))
        .collect::<Vec<_>>()
        .join("\n")
        .trim_end()
        .to_string()
}

// Given each Rust example of the page, when the code is compared, then it is the tested source.
#[test]
fn page_code_is_the_tested_source() {
    for id in ["plain", "uncertain", "warning", "unavailable"] {
        let shown = block_after(id, "rust");
        let tested = source_of(id);
        assert!(!tested.is_empty(), "no source for {id}");
        assert_eq!(shown.trim_end(), tested, "example {id}");
    }
}

// Given each Rust example of the page, when it runs, then its output equals the page output.
#[test]
fn page_output_is_the_run_output() {
    assert_eq!(block_after("plain", "text"), plain_text().unwrap());
    assert_eq!(block_after("uncertain", "text"), uncertain_text());
    assert_eq!(block_after("warning", "text"), warning_text());
    assert_eq!(block_after("unavailable", "text"), unavailable_text());
}

// Given the uncertain call with all inputs exact, when it runs, then the result is the plain
// value and the std_dev is 0.
#[test]
fn exact_inputs_give_the_plain_value() {
    let e = Measured::exact;
    let r = van_laar_gibbs_excess_u(e(1.3_f64), e(0.7), e(0.35)).unwrap();
    let p = van_laar_gibbs_excess(1.3_f64, 0.7, 0.35).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

// Given the page, when read, then the first section is the use, and the second says that
// nothing changes without uncertainty; the worked example comes after it.
#[test]
fn page_order() {
    let second = PAGE.match_indices("\n## ").nth(1).map(|(i, _)| i).unwrap();
    assert!(PAGE[second..].starts_with("\n## Without uncertainty nothing changes"));
    let example = PAGE.find("\n## One worked example").unwrap();
    assert!(second < example);
}
