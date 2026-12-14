//! scratch
use ricemath_activity as r;
use r::{Groups, Interaction};
fn p(name: &str, v: &[f64]) {
    println!("OUT|{}|{:?}", name, v);
}
fn zero(_x: &[f64], o: &mut [f64]) -> Result<(), r::Error> {
    o.fill(0.0);
    Ok(())
}
#[test]
fn scratch() {
    let a = [0.0, -0.3, 0.2, 0.0];
    let i = Interaction::new(2, &a, &[], &[], &[]).unwrap();
    let al = [0.0, 0.3, 0.3, 0.0];
    let x = [0.4, 0.6];
    let mut w = [0.0f64; 64];
    let mut o = [0.0f64; 4];
    r::wilson_ln_gamma(&i, 350.0, &x, &mut w, &mut o[..2]).unwrap();
    p("wilson_ln_gamma", &o[..2]);
    p("wilson_gibbs_excess", &[r::wilson_gibbs_excess(&i, 350.0, &x).unwrap()]);
    r::nrtl_ln_gamma(&i, &al, 350.0, &x, &mut w, &mut o[..2]).unwrap();
    p("nrtl_ln_gamma", &o[..2]);
    p("nrtl_gibbs_excess", &[r::nrtl_gibbs_excess(&i, &al, 350.0, &x).unwrap()]);
    r::nrtl::nrtl_ln_gamma_dn(&i, &al, 350.0, &x, &mut w, &mut o).unwrap();
    p("nrtl_ln_gamma_dn", &o);
    let rr = [1.0, 2.0];
    let q = [1.0, 1.5];
    r::uniquac_ln_gamma(&rr, &q, &i, 350.0, &x, &mut w, &mut o[..2]).unwrap();
    p("uniquac_ln_gamma", &o[..2]);
    p("uniquac_gibbs_excess", &[r::uniquac_gibbs_excess(&rr, &q, &i, 350.0, &x).unwrap()]);
    r::uniquac::uniquac_ln_gamma_dn(&rr, &q, &i, 350.0, &x, &mut w, &mut o).unwrap();
    p("uniquac_ln_gamma_dn", &o);
    let gr = [0.9, 1.1];
    let gq = [0.8, 1.0];
    let gm = [0usize, 1];
    let nu = [1.0, 0.0, 0.0, 1.0];
    let g = Groups::new(2, 2, &gr, &gq, &gm, &nu).unwrap();
    let pa = [0.0, 0.2, -0.1, 0.0];
    let psi = Interaction::new(2, &pa, &[], &[], &[]).unwrap();
    p("unifac_work_len", &[r::unifac_work_len(2, 2) as f64]);
    let mut w2 = [0.0f64; 256];
    r::unifac_ln_gamma(&g, &psi, 350.0, &x, &mut w2, &mut o[..2]).unwrap();
    p("unifac_ln_gamma", &o[..2]);
    p("unifac_gibbs_excess", &[r::unifac_gibbs_excess(&g, &psi, 350.0, &x, &mut w2).unwrap()]);
    r::unifac_dortmund_ln_gamma(&g, &psi, 350.0, &x, &mut w2, &mut o[..2]).unwrap();
    p("unifac_dortmund_ln_gamma", &o[..2]);
    p("unifac_dortmund_gibbs_excess", &[r::unifac_dortmund_gibbs_excess(&g, &psi, 350.0, &x, &mut w2).unwrap()]);
    let v = [8e-5, 1.2e-4];
    let d = [15000.0, 18000.0];
    r::regular_ln_gamma(&v, &d, 350.0, &x, &mut o[..2]).unwrap();
    p("regular_ln_gamma", &o[..2]);
    p("regular_gibbs_excess", &[r::regular_gibbs_excess(&v, &d, 350.0, &x).unwrap()]);
    r::regular::regular_ln_gamma_dn(&v, &d, 350.0, &x, &mut o).unwrap();
    p("regular_ln_gamma_dn", &o);
    r::regular_flory_huggins_ln_gamma(&v, &d, 350.0, &x, &mut o[..2]).unwrap();
    p("regular_flory_huggins_ln_gamma", &o[..2]);
    p("regular_flory_huggins_gibbs_excess", &[r::regular_flory_huggins_gibbs_excess(&v, &d, 350.0, &x).unwrap()]);
    r::regular::regular_flory_huggins_ln_gamma_dn(&v, &d, 350.0, &x, &mut o).unwrap();
    p("regular_flory_huggins_ln_gamma_dn", &o);
    p("margules_ln_gamma", &r::margules_ln_gamma(1.2, 0.8, 0.4).unwrap());
    p("margules_gibbs_excess", &[r::margules_gibbs_excess(1.2, 0.8, 0.4).unwrap()]);
    p("margules_ln_gamma_dx", &r::binary::margules_ln_gamma_dx(1.2, 0.8, 0.4).unwrap());
    p("margules_stability", &[r::binary::margules_stability(1.2, 0.8, 0.4).unwrap()]);
    p("van_laar_ln_gamma", &r::van_laar_ln_gamma(1.2, 0.8, 0.4).unwrap());
    p("van_laar_gibbs_excess", &[r::van_laar_gibbs_excess(1.2, 0.8, 0.4).unwrap()]);
    p("van_laar_ln_gamma_dx", &r::binary::van_laar_ln_gamma_dx(1.2, 0.8, 0.4).unwrap());
    p("van_laar_stability", &[r::binary::van_laar_stability(1.2, 0.8, 0.4).unwrap()]);
    let ps = [2.0, 3.0];
    let mut y = [0.0f64; 2];
    let pb = r::bubble_pressure(&ps, &x, zero, &mut y).unwrap();
    p("bubble_pressure", &[pb, y[0], y[1]]);
    let mut xx = [0.0f64; 2];
    let mut wk = [0.0f64; 2];
    let pd = r::dew_pressure(&ps, &x, zero, &mut wk, &mut xx).unwrap();
    p("dew_pressure", &[pd, xx[0], xx[1]]);
}
