//! Independent reference replay through the C ABI, in both precisions.
#![cfg(test)]
use core::ptr;
use ricemath_activity::Float;
use ricemath_activity_capi::*;
use std::collections::HashMap;
fn numbers(s: &str) -> Vec<f64> {
    if s == "-" {
        Vec::new()
    } else {
        s.split(',')
            .map(|v| v.parse().expect("generated number"))
            .collect()
    }
}
fn cases() -> HashMap<String, HashMap<String, Vec<f64>>> {
    let mut result = HashMap::<String, HashMap<String, Vec<f64>>>::new();
    for line in include_str!("../../tests/fixtures/cases.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
    {
        let row: Vec<_> = line.split('\t').collect();
        let [case, key, value] = row.as_slice() else {
            panic!("case columns")
        };
        result
            .entry((*case).to_owned())
            .or_default()
            .insert((*key).to_owned(), numbers(value));
    }
    result
}

#[test]
#[rustfmt::skip]
fn references_and_invalid_temperature() {
    let cases = cases();
    let mut seen = std::collections::HashSet::new();
    for data in [include_str!("../../tests/data/derivatives_t.tsv"), include_str!("../../tests/data/derivatives_n.tsv")] {
        for line in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
            let row: Vec<_> = line.split('\t').collect();
            let [name, case, temp, amounts, expected, scale, k] = row.as_slice() else { panic!("reference columns") };
            let c = cases.get(*case).expect("reference case");
            let get = |key: &str| -> Vec<f64> { c.get(key).map_or_else(Vec::new, |v| v.iter().map(|v| <f64 as Float>::from_f64(*v)).collect()) };
            let [a,b,e,f,alpha,r,q] = ["a","b","e","f","alpha","r","q"].map(get);
            let x: Vec<f64> = numbers(amounts).into_iter().map(<f64 as Float>::from_f64).collect();
            let n = x.len();
            let table = RmActivityInteraction { n, a: a.as_ptr(), a_len: a.len(), b: b.as_ptr(), b_len: b.len(), e: e.as_ptr(), e_len: e.len(), f: f.as_ptr(), f_len: f.len() };
            let nrtl = RmActivityNrtl { tau: table, alpha: alpha.as_ptr(), alpha_len: alpha.len() };
            let uniquac = RmActivityUniquac { tau: table, r: r.as_ptr(), r_len: r.len(), q: q.as_ptr(), q_len: q.len() };
            let da: Vec<f64> = alpha.iter().map(|v| *v / 1024.0).collect();
            let expected = numbers(expected);
            let mut work = vec![0.0; 4*n];
            let mut out = vec![0.0; expected.len()];
            for invalid in [false, true] {
                let t = if invalid { 0.0 } else { <f64 as Float>::from_f64(temp.parse().expect("reference temperature")) };
                let code = match *name {
                    // SAFETY: live readable model arrays, disjoint exclusive scratch and output.
                    "wilson_ln_gamma_dt" => unsafe { rm_activity_wilson_ln_gamma_dt(&raw const table, t, x.as_ptr(), n, work.as_mut_ptr(), work.len(), out.as_mut_ptr(), out.len(), ptr::null_mut()) },
                    // SAFETY: live readable model arrays, disjoint exclusive scratch and output.
                    "wilson_excess_enthalpy" => unsafe { rm_activity_wilson_excess_enthalpy(&raw const table, t, x.as_ptr(), n, work.as_mut_ptr(), work.len(), out.as_mut_ptr(), ptr::null_mut()) },
                    // SAFETY: live readable model arrays, disjoint exclusive scratch and output.
                    "nrtl_ln_gamma_dt" => unsafe { rm_activity_nrtl_ln_gamma_dt(&raw const nrtl, t, x.as_ptr(), n, da.as_ptr(), da.len(), work.as_mut_ptr(), work.len(), out.as_mut_ptr(), out.len(), ptr::null_mut()) },
                    // SAFETY: live readable model arrays, disjoint exclusive scratch and output.
                    "nrtl_excess_enthalpy" => unsafe { rm_activity_nrtl_excess_enthalpy(&raw const nrtl, t, x.as_ptr(), n, da.as_ptr(), da.len(), work.as_mut_ptr(), work.len(), out.as_mut_ptr(), ptr::null_mut()) },
                    // SAFETY: live readable model arrays, disjoint exclusive scratch and output.
                    "uniquac_ln_gamma_dt" => unsafe { rm_activity_uniquac_ln_gamma_dt(&raw const uniquac, t, x.as_ptr(), n, work.as_mut_ptr(), work.len(), out.as_mut_ptr(), out.len(), ptr::null_mut()) },
                    // SAFETY: live readable model arrays, disjoint exclusive scratch and output.
                    "uniquac_excess_enthalpy" => unsafe { rm_activity_uniquac_excess_enthalpy(&raw const uniquac, t, x.as_ptr(), n, work.as_mut_ptr(), work.len(), out.as_mut_ptr(), ptr::null_mut()) },
                    // SAFETY: live readable model arrays, disjoint exclusive scratch and output.
                    "wilson_ln_gamma_dn" => unsafe { rm_activity_wilson_ln_gamma_dn(&raw const table, t, x.as_ptr(), n, work.as_mut_ptr(), work.len(), out.as_mut_ptr(), out.len(), ptr::null_mut()) },
                    _ => panic!("unknown function"),
                };
                if invalid { assert_eq!(rm_activity_error_kind(code), RM_ACTIVITY_INVALID_INPUT, "{line}"); }
                else {
                    assert_eq!(code, 0, "{line}");
                    let bound = scale.parse::<f64>().expect("reference scale") * k.parse::<f64>().expect("reference tolerance") * <f64 as Float>::EPSILON.to_f64();
                    for (got, want) in out.iter().zip(&expected) {
                        assert!((got.to_f64()-want).abs() <= bound, "{line}: {got} vs {want}");
                    }
                }
            }
            seen.insert((*name).to_owned());
        }
    }
    assert_eq!(seen.len(), 7);
}

#[test]
#[rustfmt::skip]
fn references_and_invalid_temperature_f32() {
    let cases = cases();
    let mut seen = std::collections::HashSet::new();
    for data in [include_str!("../../tests/data/derivatives_t.tsv"), include_str!("../../tests/data/derivatives_n.tsv")] {
        for line in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
            let row: Vec<_> = line.split('\t').collect();
            let [name, case, temp, amounts, expected, scale, k] = row.as_slice() else { panic!("reference columns") };
            let c = cases.get(*case).expect("reference case");
            let get = |key: &str| -> Vec<f32> { c.get(key).map_or_else(Vec::new, |v| v.iter().map(|v| <f32 as Float>::from_f64(*v)).collect()) };
            let [a,b,e,f,alpha,r,q] = ["a","b","e","f","alpha","r","q"].map(get);
            let x: Vec<f32> = numbers(amounts).into_iter().map(<f32 as Float>::from_f64).collect();
            let n = x.len();
            let table = RmActivityInteraction { n, a: a.as_ptr(), a_len: a.len(), b: b.as_ptr(), b_len: b.len(), e: e.as_ptr(), e_len: e.len(), f: f.as_ptr(), f_len: f.len() };
            let nrtl = RmActivityNrtl { tau: table, alpha: alpha.as_ptr(), alpha_len: alpha.len() };
            let uniquac = RmActivityUniquac { tau: table, r: r.as_ptr(), r_len: r.len(), q: q.as_ptr(), q_len: q.len() };
            let da: Vec<f32> = alpha.iter().map(|v| *v / 1024.0).collect();
            let expected = numbers(expected);
            let mut work = vec![0.0; 4*n];
            let mut out = vec![0.0; expected.len()];
            for invalid in [false, true] {
                let t = if invalid { 0.0 } else { <f32 as Float>::from_f64(temp.parse().expect("reference temperature")) };
                let code = match *name {
                    // SAFETY: live readable model arrays, disjoint exclusive scratch and output.
                    "wilson_ln_gamma_dt" => unsafe { rm_activity_wilson_ln_gamma_dt_f32(&raw const table, t, x.as_ptr(), n, work.as_mut_ptr(), work.len(), out.as_mut_ptr(), out.len(), ptr::null_mut()) },
                    // SAFETY: live readable model arrays, disjoint exclusive scratch and output.
                    "wilson_excess_enthalpy" => unsafe { rm_activity_wilson_excess_enthalpy_f32(&raw const table, t, x.as_ptr(), n, work.as_mut_ptr(), work.len(), out.as_mut_ptr(), ptr::null_mut()) },
                    // SAFETY: live readable model arrays, disjoint exclusive scratch and output.
                    "nrtl_ln_gamma_dt" => unsafe { rm_activity_nrtl_ln_gamma_dt_f32(&raw const nrtl, t, x.as_ptr(), n, da.as_ptr(), da.len(), work.as_mut_ptr(), work.len(), out.as_mut_ptr(), out.len(), ptr::null_mut()) },
                    // SAFETY: live readable model arrays, disjoint exclusive scratch and output.
                    "nrtl_excess_enthalpy" => unsafe { rm_activity_nrtl_excess_enthalpy_f32(&raw const nrtl, t, x.as_ptr(), n, da.as_ptr(), da.len(), work.as_mut_ptr(), work.len(), out.as_mut_ptr(), ptr::null_mut()) },
                    // SAFETY: live readable model arrays, disjoint exclusive scratch and output.
                    "uniquac_ln_gamma_dt" => unsafe { rm_activity_uniquac_ln_gamma_dt_f32(&raw const uniquac, t, x.as_ptr(), n, work.as_mut_ptr(), work.len(), out.as_mut_ptr(), out.len(), ptr::null_mut()) },
                    // SAFETY: live readable model arrays, disjoint exclusive scratch and output.
                    "uniquac_excess_enthalpy" => unsafe { rm_activity_uniquac_excess_enthalpy_f32(&raw const uniquac, t, x.as_ptr(), n, work.as_mut_ptr(), work.len(), out.as_mut_ptr(), ptr::null_mut()) },
                    // SAFETY: live readable model arrays, disjoint exclusive scratch and output.
                    "wilson_ln_gamma_dn" => unsafe { rm_activity_wilson_ln_gamma_dn_f32(&raw const table, t, x.as_ptr(), n, work.as_mut_ptr(), work.len(), out.as_mut_ptr(), out.len(), ptr::null_mut()) },
                    _ => panic!("unknown function"),
                };
                if invalid { assert_eq!(rm_activity_error_kind(code), RM_ACTIVITY_INVALID_INPUT, "{line}"); }
                else {
                    assert_eq!(code, 0, "{line}");
                    let bound = scale.parse::<f64>().expect("reference scale") * k.parse::<f64>().expect("reference tolerance") * <f32 as Float>::EPSILON.to_f64();
                    for (got, want) in out.iter().zip(&expected) {
                        assert!((got.to_f64()-want).abs() <= bound, "{line}: {got} vs {want}");
                    }
                }
            }
            seen.insert((*name).to_owned());
        }
    }
    assert_eq!(seen.len(), 7);
}

#[test]
#[rustfmt::skip]
fn ideal_page_examples() {
    let empty = [];
    let table = RmActivityInteraction { n: 1, a: empty.as_ptr(), a_len: 0, b: empty.as_ptr(), b_len: 0, e: empty.as_ptr(), e_len: 0, f: empty.as_ptr(), f_len: 0 };
    let zero = [0.0];
    let x = [1.0];
    let nrtl = RmActivityNrtl { tau: table, alpha: zero.as_ptr(), alpha_len: 1 };
    let uniquac = RmActivityUniquac { tau: table, r: x.as_ptr(), r_len: 1, q: x.as_ptr(), q_len: 1 };
    let mut work = [0.0; 4];
    let mut out = [1.0];
    // SAFETY: live model and disjoint input, output and scratch buffers.
    assert_eq!(unsafe { rm_activity_wilson_ln_gamma_dt(&raw const table, 320.0, x.as_ptr(), 1, work.as_mut_ptr(), work.len(), out.as_mut_ptr(), 1, ptr::null_mut()) }, 0);
    assert_eq!(out.first().copied(), Some(0.0));
    // SAFETY: live model and disjoint input, output and scratch buffers.
    assert_eq!(unsafe { rm_activity_wilson_excess_enthalpy(&raw const table, 320.0, x.as_ptr(), 1, work.as_mut_ptr(), work.len(), out.as_mut_ptr(), ptr::null_mut()) }, 0);
    assert_eq!(out.first().copied(), Some(0.0));
    // SAFETY: live model and disjoint input, output and scratch buffers.
    assert_eq!(unsafe { rm_activity_nrtl_ln_gamma_dt(&raw const nrtl, 320.0, x.as_ptr(), 1, zero.as_ptr(), 1, work.as_mut_ptr(), work.len(), out.as_mut_ptr(), 1, ptr::null_mut()) }, 0);
    assert_eq!(out.first().copied(), Some(0.0));
    // SAFETY: live model and disjoint input, output and scratch buffers.
    assert_eq!(unsafe { rm_activity_nrtl_excess_enthalpy(&raw const nrtl, 320.0, x.as_ptr(), 1, zero.as_ptr(), 1, work.as_mut_ptr(), work.len(), out.as_mut_ptr(), ptr::null_mut()) }, 0);
    assert_eq!(out.first().copied(), Some(0.0));
    // SAFETY: live model and disjoint input, output and scratch buffers.
    assert_eq!(unsafe { rm_activity_uniquac_ln_gamma_dt(&raw const uniquac, 320.0, x.as_ptr(), 1, work.as_mut_ptr(), work.len(), out.as_mut_ptr(), 1, ptr::null_mut()) }, 0);
    assert_eq!(out.first().copied(), Some(0.0));
    // SAFETY: live model and disjoint input, output and scratch buffers.
    assert_eq!(unsafe { rm_activity_uniquac_excess_enthalpy(&raw const uniquac, 320.0, x.as_ptr(), 1, work.as_mut_ptr(), work.len(), out.as_mut_ptr(), ptr::null_mut()) }, 0);
    assert_eq!(out.first().copied(), Some(0.0));
    // SAFETY: live model and disjoint input, output and scratch buffers.
    assert_eq!(unsafe { rm_activity_wilson_ln_gamma_dn(&raw const table, 320.0, x.as_ptr(), 1, work.as_mut_ptr(), work.len(), out.as_mut_ptr(), 1, ptr::null_mut()) }, 0);
    assert_eq!(out.first().copied(), Some(0.0));
}
