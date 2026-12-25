//! Given the UNIFAC derivative references, when replayed through the C ABI, then each export agrees
//! with the reference at the tolerance of the Rust test, and an invalid temperature gives `invalid_input`.
#![cfg(test)]
use core::ptr;
use ricemath_activity::Float;

fn index(v: f64) -> usize {
    format!("{v}").parse().expect("whole number index")
}
use ricemath_activity_capi::*;
use std::collections::HashMap;
type Cases = HashMap<String, HashMap<String, Vec<f64>>>;
fn numbers(s: &str) -> Vec<f64> {
    s.split(',')
        .map(|v| v.parse().expect("generated number"))
        .collect()
}
fn cases() -> Cases {
    let mut result = Cases::new();
    for line in include_str!("../../tests/fixtures/cases.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
    {
        let row: Vec<_> = line.split('\t').collect();
        let [case, key, value] = row.as_slice() else {
            panic!("case columns")
        };
        let v = if *value == "-" {
            Vec::new()
        } else {
            numbers(value)
        };
        result
            .entry((*case).to_owned())
            .or_default()
            .insert((*key).to_owned(), v);
    }
    result
}
#[test]
#[rustfmt::skip]
fn references_and_invalid_temperature() {
    let cases = cases();
    let mut seen = std::collections::HashSet::new();
    for line in include_str!("../../tests/data/unifac_derivatives.tsv").lines().filter(|l| !l.starts_with('#')).skip(1) {
        let row: Vec<_> = line.split('\t').collect();
        let [name, case, temp, amounts, expected, scale, k] = row.as_slice() else { panic!("columns") };
        let c = &cases[*case];
        let get = |key: &str| -> Vec<f64> { c.get(key).map_or_else(Vec::new, |s| s.iter().map(|v| <f64 as Float>::from_f64(*v)).collect()) };
        let [r, q, nu, a, b, e, f] = ["R", "Q", "nu", "a", "b", "e", "f"].map(get);
        let main: Vec<usize> = c["main"].iter().map(|v| index(*v)).collect();
        let x: Vec<f64> = numbers(amounts).into_iter().map(<f64 as Float>::from_f64).collect();
        let n = x.len();
        let m = index(c["m"][0]);
        let psi = RmActivityInteraction { n: m, a: a.as_ptr(), a_len: a.len(), b: b.as_ptr(), b_len: b.len(), e: e.as_ptr(), e_len: e.len(), f: f.as_ptr(), f_len: f.len() };
        let groups = RmActivityGroups { n, m, r: r.as_ptr(), r_len: r.len(), q: q.as_ptr(), q_len: q.len(), main: main.as_ptr(), main_len: main.len(), nu: nu.as_ptr(), nu_len: nu.len() };
        let model = RmActivityUnifac { groups, psi };
        let expected = numbers(expected);
        let mut need = 0_usize;
        let mut need_n = 0_usize;
        // SAFETY: one writable output each, null detail.
        assert_eq!(unsafe { rm_activity_unifac_dt_work_len(r.len(), &raw mut need, ptr::null_mut()) }, 0);
        // SAFETY: one writable output each, null detail.
        assert_eq!(unsafe { rm_activity_unifac_dn_work_len(r.len(), &raw mut need_n, ptr::null_mut()) }, 0);
        let mut work = vec![0.0; need.max(need_n)];
        let mut out = vec![0.0_f64; expected.len()];
        for invalid in [false, true] {
            let tt = if invalid { 0.0 } else { <f64 as Float>::from_f64(temp.parse().expect("temperature")) };
            let code = match *name {
                    // SAFETY: live readable model arrays, disjoint exclusive scratch and output.
                    "unifac_ln_gamma_dt" => unsafe { rm_activity_unifac_ln_gamma_dt(&raw const model, tt, x.as_ptr(), n, work.as_mut_ptr(), work.len(), out.as_mut_ptr(), out.len(), ptr::null_mut()) },
                    // SAFETY: live readable model arrays, disjoint exclusive scratch and output.
                    "unifac_ln_gamma_dn" => unsafe { rm_activity_unifac_ln_gamma_dn(&raw const model, tt, x.as_ptr(), n, work.as_mut_ptr(), work.len(), out.as_mut_ptr(), out.len(), ptr::null_mut()) },
                    // SAFETY: live readable model arrays, disjoint exclusive scratch and output.
                    "unifac_dortmund_ln_gamma_dt" => unsafe { rm_activity_unifac_dortmund_ln_gamma_dt(&raw const model, tt, x.as_ptr(), n, work.as_mut_ptr(), work.len(), out.as_mut_ptr(), out.len(), ptr::null_mut()) },
                    // SAFETY: live readable model arrays, disjoint exclusive scratch and output.
                    "unifac_dortmund_ln_gamma_dn" => unsafe { rm_activity_unifac_dortmund_ln_gamma_dn(&raw const model, tt, x.as_ptr(), n, work.as_mut_ptr(), work.len(), out.as_mut_ptr(), out.len(), ptr::null_mut()) },
                    // SAFETY: live readable model arrays, disjoint exclusive scratch and output.
                    "unifac_excess_enthalpy" => unsafe { rm_activity_unifac_excess_enthalpy(&raw const model, tt, x.as_ptr(), n, work.as_mut_ptr(), work.len(), out.as_mut_ptr(), ptr::null_mut()) },
                    // SAFETY: live readable model arrays, disjoint exclusive scratch and output.
                    "unifac_dortmund_excess_enthalpy" => unsafe { rm_activity_unifac_dortmund_excess_enthalpy(&raw const model, tt, x.as_ptr(), n, work.as_mut_ptr(), work.len(), out.as_mut_ptr(), ptr::null_mut()) },
                _ => panic!("unknown function"),
            };
            if invalid { assert_eq!(rm_activity_error_kind(code), RM_ACTIVITY_INVALID_INPUT, "{line}"); }
            else {
                assert_eq!(code, 0, "{line}");
                let bound = scale.parse::<f64>().expect("scale") * k.parse::<f64>().expect("k") * <f64 as Float>::EPSILON.to_f64();
                for (got, want) in out.iter().zip(&expected) {
                    assert!((got.to_f64() - want).abs() <= bound, "{line}: {got} vs {want}");
                }
            }
        }
        seen.insert((*name).to_owned());
    }
    assert_eq!(seen.len(), 6);
}

#[test]
#[rustfmt::skip]
fn references_and_invalid_temperature_f32() {
    let cases = cases();
    let mut seen = std::collections::HashSet::new();
    for line in include_str!("../../tests/data/unifac_derivatives.tsv").lines().filter(|l| !l.starts_with('#')).skip(1) {
        let row: Vec<_> = line.split('\t').collect();
        let [name, case, temp, amounts, expected, scale, k] = row.as_slice() else { panic!("columns") };
        let c = &cases[*case];
        let get = |key: &str| -> Vec<f32> { c.get(key).map_or_else(Vec::new, |s| s.iter().map(|v| <f32 as Float>::from_f64(*v)).collect()) };
        let [r, q, nu, a, b, e, f] = ["R", "Q", "nu", "a", "b", "e", "f"].map(get);
        let main: Vec<usize> = c["main"].iter().map(|v| index(*v)).collect();
        let x: Vec<f32> = numbers(amounts).into_iter().map(<f32 as Float>::from_f64).collect();
        let n = x.len();
        let m = index(c["m"][0]);
        let psi = RmActivityInteraction { n: m, a: a.as_ptr(), a_len: a.len(), b: b.as_ptr(), b_len: b.len(), e: e.as_ptr(), e_len: e.len(), f: f.as_ptr(), f_len: f.len() };
        let groups = RmActivityGroups { n, m, r: r.as_ptr(), r_len: r.len(), q: q.as_ptr(), q_len: q.len(), main: main.as_ptr(), main_len: main.len(), nu: nu.as_ptr(), nu_len: nu.len() };
        let model = RmActivityUnifac { groups, psi };
        let expected = numbers(expected);
        let mut need = 0_usize;
        let mut need_n = 0_usize;
        // SAFETY: one writable output each, null detail.
        assert_eq!(unsafe { rm_activity_unifac_dt_work_len(r.len(), &raw mut need, ptr::null_mut()) }, 0);
        // SAFETY: one writable output each, null detail.
        assert_eq!(unsafe { rm_activity_unifac_dn_work_len(r.len(), &raw mut need_n, ptr::null_mut()) }, 0);
        let mut work = vec![0.0; need.max(need_n)];
        let mut out = vec![0.0_f32; expected.len()];
        for invalid in [false, true] {
            let tt = if invalid { 0.0 } else { <f32 as Float>::from_f64(temp.parse().expect("temperature")) };
            let code = match *name {
                    // SAFETY: live readable model arrays, disjoint exclusive scratch and output.
                    "unifac_ln_gamma_dt" => unsafe { rm_activity_unifac_ln_gamma_dt_f32(&raw const model, tt, x.as_ptr(), n, work.as_mut_ptr(), work.len(), out.as_mut_ptr(), out.len(), ptr::null_mut()) },
                    // SAFETY: live readable model arrays, disjoint exclusive scratch and output.
                    "unifac_ln_gamma_dn" => unsafe { rm_activity_unifac_ln_gamma_dn_f32(&raw const model, tt, x.as_ptr(), n, work.as_mut_ptr(), work.len(), out.as_mut_ptr(), out.len(), ptr::null_mut()) },
                    // SAFETY: live readable model arrays, disjoint exclusive scratch and output.
                    "unifac_dortmund_ln_gamma_dt" => unsafe { rm_activity_unifac_dortmund_ln_gamma_dt_f32(&raw const model, tt, x.as_ptr(), n, work.as_mut_ptr(), work.len(), out.as_mut_ptr(), out.len(), ptr::null_mut()) },
                    // SAFETY: live readable model arrays, disjoint exclusive scratch and output.
                    "unifac_dortmund_ln_gamma_dn" => unsafe { rm_activity_unifac_dortmund_ln_gamma_dn_f32(&raw const model, tt, x.as_ptr(), n, work.as_mut_ptr(), work.len(), out.as_mut_ptr(), out.len(), ptr::null_mut()) },
                    // SAFETY: live readable model arrays, disjoint exclusive scratch and output.
                    "unifac_excess_enthalpy" => unsafe { rm_activity_unifac_excess_enthalpy_f32(&raw const model, tt, x.as_ptr(), n, work.as_mut_ptr(), work.len(), out.as_mut_ptr(), ptr::null_mut()) },
                    // SAFETY: live readable model arrays, disjoint exclusive scratch and output.
                    "unifac_dortmund_excess_enthalpy" => unsafe { rm_activity_unifac_dortmund_excess_enthalpy_f32(&raw const model, tt, x.as_ptr(), n, work.as_mut_ptr(), work.len(), out.as_mut_ptr(), ptr::null_mut()) },
                _ => panic!("unknown function"),
            };
            if invalid { assert_eq!(rm_activity_error_kind(code), RM_ACTIVITY_INVALID_INPUT, "{line}"); }
            else {
                assert_eq!(code, 0, "{line}");
                let bound = scale.parse::<f64>().expect("scale") * k.parse::<f64>().expect("k") * <f32 as Float>::EPSILON.to_f64();
                for (got, want) in out.iter().zip(&expected) {
                    assert!((got.to_f64() - want).abs() <= bound, "{line}: {got} vs {want}");
                }
            }
        }
        seen.insert((*name).to_owned());
    }
    assert_eq!(seen.len(), 6);
}
