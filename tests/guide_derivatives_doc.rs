//! Checks the guide page `docs/guide/temperature-derivatives-and-excess-enthalpy.md`: the Rust
//! example block is the tested source below, its printed output equals the output block of the
//! page, and the derivatives agree with a central difference of the plain functions.

use ricemath_activity::derivatives_t::{
    nrtl_excess_enthalpy, nrtl_ln_gamma_dt, uniquac_excess_enthalpy, wilson_excess_enthalpy,
    wilson_ln_gamma_dt,
};
use ricemath_activity::{
    Error, GAS_CONSTANT, Interaction, NRTL_WORK, nrtl_ln_gamma, uniquac_ln_gamma, wilson_ln_gamma,
};

const PAGE: &str = include_str!("../docs/guide/temperature-derivatives-and-excess-enthalpy.md");
const SELF_SRC: &str = include_str!("guide_derivatives_doc.rs");

fn example_text() -> Result<String, Error> {
    // PAGE START example
    let a = [0.0_f64, -0.3, 0.2, 0.0]; // dimensionless
    let b = [0.0, 150.0, -200.0, 0.0]; // K
    let interaction = Interaction::new(2, &a, &b, &[], &[])?;
    let (t, x) = (350.0, [0.4, 0.6]); // K, mole amounts
    let (mut work, mut d_ln_gamma) = ([0.0; 4 * 2], [0.0; 2]);
    wilson_ln_gamma_dt(&interaction, t, &x, &mut work, &mut d_ln_gamma)?;
    let h_wilson = wilson_excess_enthalpy(&interaction, t, &x, &mut work)?;
    let (alpha, alpha_dt) = ([0.0, 0.3, 0.3, 0.0], [0.0; 4]); // dimensionless, 1/K
    let h_nrtl = nrtl_excess_enthalpy(&interaction, &alpha, &alpha_dt, t, &x, &mut work)?;
    let (r, q) = ([2.1, 0.92], [1.97, 1.4]); // dimensionless
    let h_uniquac = uniquac_excess_enthalpy(&r, &q, &interaction, t, &x, &mut work)?;
    let text = format!(
        "Wilson d ln gamma/dT = [{:.3e}, {:.3e}] 1/K\n\
         hE Wilson = {h_wilson:.2} J/mol\n\
         hE NRTL = {h_nrtl:.2} J/mol\n\
         hE UNIQUAC = {h_uniquac:.2} J/mol",
        d_ln_gamma[0], d_ln_gamma[1]
    );
    // PAGE END
    Ok(text)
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

// Given the Rust example of the page, when the code is compared, then it is the tested source.
#[test]
fn page_code_is_the_tested_source() {
    let tested = source_of("example");
    assert_ne!(tested, "");
    let shown = block_after("example", "rust");
    assert!(
        shown.contains(&tested),
        "page code differs from the tested source"
    );
}

// Given the example, when it runs, then its output equals the output block of the page.
#[test]
fn page_output_is_the_run_output() {
    assert_eq!(block_after("example", "text"), example_text().unwrap());
}

const T: f64 = 350.0;
const X: [f64; 2] = [0.4, 0.6];
const A: [f64; 4] = [0.0, -0.3, 0.2, 0.0];
const B: [f64; 4] = [0.0, 150.0, -200.0, 0.0];

// Given the Wilson model, when the analytic derivative is compared with a central difference of
// `wilson_ln_gamma`, then they agree, and the enthalpy is -R T^2 sum x_i d ln gamma_i / dT.
#[test]
fn wilson_derivative_matches_central_difference_and_enthalpy_identity() {
    let p = Interaction::new(2, &A, &B, &[], &[]).unwrap();
    let mut work = [0.0; 8];
    let mut d = [0.0; 2];
    wilson_ln_gamma_dt(&p, T, &X, &mut work, &mut d).unwrap();
    let h = 1e-3;
    let (mut up, mut down) = ([0.0; 2], [0.0; 2]);
    wilson_ln_gamma(&p, T + h, &X, &mut work, &mut up).unwrap();
    wilson_ln_gamma(&p, T - h, &X, &mut work, &mut down).unwrap();
    for i in 0..2 {
        let fd = (up[i] - down[i]) / (2.0 * h);
        assert!((d[i] - fd).abs() <= 1e-8 * fd.abs().max(1e-6), "i = {i}");
    }
    let he = wilson_excess_enthalpy(&p, T, &X, &mut work).unwrap();
    let expected = -GAS_CONSTANT * T * T * (X[0] * d[0] + X[1] * d[1]);
    assert!((he - expected).abs() <= 1e-12 * expected.abs());
}

// Given the NRTL model with a constant alpha, when the derivative is compared with a central
// difference, then they agree; the UNIQUAC enthalpy has the sign of its central difference.
#[test]
fn nrtl_derivative_matches_central_difference() {
    let p = Interaction::new(2, &A, &B, &[], &[]).unwrap();
    let alpha = [0.0, 0.3, 0.3, 0.0];
    let mut work = [0.0; 4 * 2];
    let mut d = [0.0; 2];
    nrtl_ln_gamma_dt(&p, &alpha, &[0.0; 4], T, &X, &mut work, &mut d).unwrap();
    let h = 1e-3;
    let (mut up, mut down) = ([0.0; 2], [0.0; 2]);
    let mut big = [0.0; NRTL_WORK * 2];
    nrtl_ln_gamma(&p, &alpha, T + h, &X, &mut big, &mut up).unwrap();
    nrtl_ln_gamma(&p, &alpha, T - h, &X, &mut big, &mut down).unwrap();
    for i in 0..2 {
        let fd = (up[i] - down[i]) / (2.0 * h);
        assert!((d[i] - fd).abs() <= 1e-8 * fd.abs().max(1e-6), "i = {i}");
    }
    let (r, q) = ([2.1, 0.92], [1.97, 1.4]);
    let he = uniquac_excess_enthalpy(&r, &q, &p, T, &X, &mut work).unwrap();
    let (mut lo, mut hi) = ([0.0; 2], [0.0; 2]);
    uniquac_ln_gamma(&r, &q, &p, T + h, &X, &mut big, &mut hi).unwrap();
    uniquac_ln_gamma(&r, &q, &p, T - h, &X, &mut big, &mut lo).unwrap();
    let fd = -GAS_CONSTANT * T * T * (X[0] * (hi[0] - lo[0]) + X[1] * (hi[1] - lo[1])) / (2.0 * h);
    assert!((he - fd).abs() <= 1e-6 * fd.abs());
}

// Given the page, when read, then it has the sections of the other guides.
#[test]
fn page_has_the_standard_sections() {
    for heading in [
        "## Supply inputs",
        "## Handle errors",
        "## Avoid pitfalls",
        "## Related",
    ] {
        assert!(PAGE.contains(heading), "{heading}");
    }
}
