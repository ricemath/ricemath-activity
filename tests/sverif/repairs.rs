//! Regressions for the independent verification repairs.

use super::common::{self, Case, conv};
use ricemath_activity::binary::{margules_ln_gamma_dx, margules_stability, van_laar_ln_gamma_dx, van_laar_stability};
use ricemath_activity::derivatives_n::wilson_ln_gamma_dn;
use ricemath_activity::derivatives_t::{nrtl_excess_enthalpy, nrtl_ln_gamma_dt, uniquac_excess_enthalpy, uniquac_ln_gamma_dt, wilson_excess_enthalpy, wilson_ln_gamma_dt};
use ricemath_activity::unifac_derivatives::{unifac_dortmund_excess_enthalpy, unifac_dortmund_ln_gamma_dn, unifac_dortmund_ln_gamma_dt, unifac_excess_enthalpy, unifac_ln_gamma_dn, unifac_ln_gamma_dt};
use ricemath_activity::{Error, Float, Groups, Interaction};

#[test]
// Given the old open findings, when the repair ledger is read, then every unresolved statement has an explicit disposition.
fn every_open_statement_has_a_repair_or_repository_limit() {
    let report = include_str!("../../docs/sverif/report.md");
    let ledger = include_str!("../../docs/sverif/followups.md");
    assert!(ledger.contains("## Repair evidence"));
    for line in report.lines().filter(|line| line.starts_with("| D")) {
        let cells: Vec<_> = line.split('|').map(str::trim).collect();
        if ["SKIPPED", "partial", "no"].contains(&cells[2]) {
            let disposition = ledger.lines().find(|row| row.starts_with(&format!("| {} |", cells[1])))
                .unwrap_or_else(|| panic!("missing disposition for {}", cells[1]));
            assert!(disposition.contains("repaired") || disposition.contains("cannot close"), "{disposition}");
        }
    }
    for finding in ["F1", "F2", "F3", "F4"] {
        assert!(ledger.contains(&format!("| {finding} |")));
    }
}

fn binary<T: Float>(key: &str, c: &Case, x: T) -> Vec<T> {
    let a = T::from_f64(c.get::<f64>("a12")[0]);
    let b = T::from_f64(c.get::<f64>("a21")[0]);
    match key {
        "margules_ln_gamma_dx" => margules_ln_gamma_dx(a,b,x).unwrap().to_vec(),
        "van_laar_ln_gamma_dx" => van_laar_ln_gamma_dx(a,b,x).unwrap().to_vec(),
        "margules_stability" => vec![margules_stability(a,b,x).unwrap()],
        "van_laar_stability" => vec![van_laar_stability(a,b,x).unwrap()],
        _ => panic!("unknown key {key}"),
    }
}

fn group<T: Float>(key: &str, c: &Case, t: T, x: &[T]) -> Vec<T> {
    let [a,b,e,f] = ["a","b","e","f"].map(|k| conv::<T>(&c.get(k)));
    let [r,q,nu] = ["R","Q","nu"].map(|k| conv::<T>(&c.get(k)));
    let main = c.get::<usize>("main");
    let m = c.get::<usize>("m")[0];
    let g = Groups::new(x.len(),m,&r,&q,&main,&nu).unwrap();
    let p = Interaction::new(m,&a,&b,&e,&f).unwrap();
    let mut work = vec![0.0;7*r.len()];
    let mut out = vec![T::from_f64(0.0);if key.ends_with("_dn") {x.len()*x.len()} else {x.len()}];
    match key {
        "unifac_ln_gamma_dt" => unifac_ln_gamma_dt(&g,&p,t,x,&mut work,&mut out).unwrap(),
        "unifac_dortmund_ln_gamma_dt" => unifac_dortmund_ln_gamma_dt(&g,&p,t,x,&mut work,&mut out).unwrap(),
        "unifac_ln_gamma_dn" => unifac_ln_gamma_dn(&g,&p,t,x,&mut work,&mut out).unwrap(),
        "unifac_dortmund_ln_gamma_dn" => unifac_dortmund_ln_gamma_dn(&g,&p,t,x,&mut work,&mut out).unwrap(),
        "unifac_excess_enthalpy" => return vec![unifac_excess_enthalpy(&g,&p,t,x,&mut work).unwrap()],
        "unifac_dortmund_excess_enthalpy" => return vec![unifac_dortmund_excess_enthalpy(&g,&p,t,x,&mut work).unwrap()],
        _ => panic!("unknown key {key}"),
    }
    out
}

fn evaluate<T: Float>(key: &str, c: &Case, t: T, x: &[T]) -> Vec<T> {
    if key.starts_with("margules") || key.starts_with("van_laar") { return binary(key,c,x[0]); }
    if key.starts_with("unifac") { return group(key,c,t,x); }
    let n = x.len();
    let [a,b,e,f] = ["a","b","e","f"].map(|k| conv::<T>(&c.get(k)));
    let p = Interaction::new(n,&a,&b,&e,&f).unwrap();
    let mut w = vec![0.0;4*n];
    let mut out = vec![T::from_f64(0.0);if key.ends_with("_dn") {n*n} else {n}];
    let alpha = conv::<T>(&c.get("alpha"));
    let alpha_dt = vec![T::from_f64(0.0);alpha.len()];
    let [r,q] = ["r","q"].map(|k| conv::<T>(&c.get(k)));
    let [v,d] = ["v","delta"].map(|k| conv::<T>(&c.get(k)));
    match key {
        "wilson_ln_gamma_dt" => wilson_ln_gamma_dt(&p,t,x,&mut w,&mut out).unwrap(),
        "wilson_ln_gamma_dn" => wilson_ln_gamma_dn(&p,t,x,&mut w,&mut out).unwrap(),
        "wilson_excess_enthalpy" => return vec![wilson_excess_enthalpy(&p,t,x,&mut w).unwrap()],
        "nrtl_ln_gamma_dt" => nrtl_ln_gamma_dt(&p,&alpha,&alpha_dt,t,x,&mut w,&mut out).unwrap(),
        "nrtl_excess_enthalpy" => return vec![nrtl_excess_enthalpy(&p,&alpha,&alpha_dt,t,x,&mut w).unwrap()],
        "nrtl_ln_gamma_dn" => ricemath_activity::nrtl::nrtl_ln_gamma_dn(&p,&alpha,t,x,&mut w,&mut out).unwrap(),
        "uniquac_ln_gamma_dt" => uniquac_ln_gamma_dt(&r,&q,&p,t,x,&mut w,&mut out).unwrap(),
        "uniquac_excess_enthalpy" => return vec![uniquac_excess_enthalpy(&r,&q,&p,t,x,&mut w).unwrap()],
        "uniquac_ln_gamma_dn" => ricemath_activity::uniquac::uniquac_ln_gamma_dn(&r,&q,&p,t,x,&mut w,&mut out).unwrap(),
        "regular_ln_gamma_dn" => ricemath_activity::regular::regular_ln_gamma_dn(&v,&d,t,x,&mut out).unwrap(),
        "regular_flory_huggins_ln_gamma_dn" => ricemath_activity::regular::regular_flory_huggins_ln_gamma_dn(&v,&d,t,x,&mut out).unwrap(),
        _ => panic!("unknown key {key}"),
    }
    out
}

fn replay<T: Float>() {
    let cases = common::cases();
    let text = include_str!("generated/repairs.tsv");
    let mut coverage = std::collections::BTreeSet::new();
    for line in text.lines().filter(|line| !line.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let key = f[0];
        let cid = f[1].parse::<usize>().unwrap();
        let t = T::from_f64(f[2].parse().unwrap());
        let x: Vec<T> = f[3].split(',').map(|s| T::from_f64(s.parse().unwrap())).collect();
        let i = f[4].parse::<usize>().unwrap();
        let o = f[5].parse::<f64>().unwrap();
        let s = f[6].parse::<f64>().unwrap();
        let scale = f[7].parse::<f64>().unwrap();
        let k = f[8].parse::<f64>().unwrap();
        let y = evaluate(key,&cases[&cid],t,&x)[i].to_f64();
        let bound = k*T::EPSILON.to_f64()*scale;
        assert!(y.is_finite() && (y-o).abs()<=bound, "{key} {cid} {i}: {y} vs {o}, bound {bound}");
        assert!((o-s).abs()<=f64::EPSILON*scale);
        coverage.insert(key);
    }
    assert_eq!(coverage.len(),21);
}

#[test]
// Given fresh independent derivative references, when f64 calls run, then every component agrees within its established bound.
fn fresh_derivatives_f64() { replay::<f64>(); }

#[test]
// Given fresh independent derivative references, when f32 calls run, then every component agrees within its established bound.
fn fresh_derivatives_f32() { replay::<f32>(); }

fn temperature_call<T: Float>(model: usize, p: &Interaction<'_,T>, t: T, x: &[T], work: &mut [f64], out: &mut [T]) -> Result<(),Error> {
    let n = x.len();
    let geometry = vec![T::from_f64(1.0);n];
    let alpha = vec![T::from_f64(0.0);n*n];
    match model {
        0 => wilson_ln_gamma_dt(p,t,x,work,out),
        1 => nrtl_ln_gamma_dt(p,&alpha,&alpha,t,x,work,out),
        2 => uniquac_ln_gamma_dt(&geometry,&geometry,p,t,x,work,out),
        _ => {
            let main = [0];
            let counts = vec![T::from_f64(1.0);n];
            let groups = Groups::new(n,1,&geometry[..1],&geometry[..1],&main,&counts).unwrap();
            let psi = Interaction::new(1,&[],&[],&[],&[]).unwrap();
            unifac_dortmund_ln_gamma_dt(&groups,&psi,t,x,work,out)
        }
    }
}

fn temperature_boundaries<T: Float>() {
    for n in 1..=3 {
        let p = Interaction::new(n,&[],&[],&[],&[]).unwrap();
        let x = vec![T::from_f64(1.0);n];
        for (model,need) in [2*n,4*n,2*n,7].into_iter().enumerate() {
            let mut work = vec![0.0;need];
            let mut out = vec![T::from_f64(0.0);n];
            temperature_call(model,&p,T::from_f64(320.0),&x,&mut work,&mut out).unwrap();
            assert!(out.iter().all(|v|v.to_f64().is_finite()));
            assert!(matches!(temperature_call(model,&p,T::from_f64(320.0),&x,&mut work[..need-1],&mut out),Err(Error::InvalidInput{name:"work",..})));
            assert!(matches!(temperature_call(model,&p,T::from_f64(320.0),&x,&mut work,&mut out[..n-1]),Err(Error::InvalidInput{name:"out",..})));
            for bad in [0.0,-1.0,f64::NAN,f64::INFINITY,f64::NEG_INFINITY] {
                assert!(matches!(temperature_call(model,&p,T::from_f64(bad),&x,&mut work,&mut out),Err(Error::InvalidInput{name:"t",..})));
            }
            for invalid in [0.0,-1.0] {
                let bad = vec![T::from_f64(invalid);n];
                assert!(matches!(temperature_call(model,&p,T::from_f64(320.0),&bad,&mut work,&mut out),Err(Error::InvalidInput{name:"x",..})));
            }
            let mut endpoint = vec![T::from_f64(0.0);n];
            endpoint[n-1] = T::from_f64(1.0);
            temperature_call(model,&p,T::from_f64(320.0),&endpoint,&mut work,&mut out).unwrap();
            assert!(out.iter().all(|v|v.to_f64().is_finite()));
        }
    }
}

#[test]
// Given n=1,2,3 temperature forms, when lengths and invalid domains are checked, then exact lengths and zero amounts succeed and failures name the field, both widths.
fn temperature_lengths_and_domains_both_widths() {
    temperature_boundaries::<f64>();
    temperature_boundaries::<f32>();
}

#[test]
// Given uncertain EDH inputs, when errors occur, then their distinct variants are retained.
fn uncertain_error_variants() {
    use ricemath_activity::uncertain::UncertainError;
    use ricemath_activity::uncertain_electrolyte::edh_ln_gamma_propagate;
    assert!(matches!(edh_ln_gamma_propagate([1.0_f64,1.5,0.0],[0.0,0.0,0.1],2,1,None),Err(UncertainError::Unavailable(_))));
    assert!(matches!(edh_ln_gamma_propagate([1.0_f64,1.5,0.3],[-1.0,0.0,0.0],2,1,None),Err(UncertainError::BadStdDev{..})));
    let bad = [[1.0,2.0,0.0],[2.0,1.0,0.0],[0.0,0.0,1.0]];
    assert!(matches!(edh_ln_gamma_propagate([1.0_f64,1.5,0.3],[0.01,0.1,0.02],2,1,Some(&bad)),Err(UncertainError::BadCorrelation{..})));
}
