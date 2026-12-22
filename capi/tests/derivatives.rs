//! Given independent derivative references, when called through C, then both types agree.
use core::ptr;
use ricemath_activity::Float;
use ricemath_activity_capi::*;
use std::collections::HashMap;

fn numbers(s: &str) -> Vec<f64> {
    if s == "-" {
        Vec::new()
    } else {
        s.split(',').map(|v| v.parse().unwrap()).collect()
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
        result
            .entry(row[0].to_owned())
            .or_default()
            .insert(row[1].to_owned(), numbers(row[2]));
    }
    result
}

#[test]
fn references_and_invalid_temperature() {
    let cases = cases();
    let mut seen = std::collections::HashSet::new();
    for data in [
        include_str!("../../tests/data/derivatives_t.tsv"),
        include_str!("../../tests/data/derivatives_n.tsv"),
    ] {
        for line in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
            let row: Vec<_> = line.split('\t').collect();
            let c = &cases[row[1]];
            let get = |key: &str| -> Vec<f64> {
                c.get(key).map_or_else(Vec::new, |v| {
                    v.iter().map(|v| <f64 as Float>::from_f64(*v)).collect()
                })
            };
            let [a, b, e, f, alpha, r, q] = ["a", "b", "e", "f", "alpha", "r", "q"].map(get);
            let x: Vec<f64> = numbers(row[3])
                .into_iter()
                .map(<f64 as Float>::from_f64)
                .collect();
            let n = x.len();
            let table = RmActivityInteraction {
                n,
                a: a.as_ptr(),
                a_len: a.len(),
                b: b.as_ptr(),
                b_len: b.len(),
                e: e.as_ptr(),
                e_len: e.len(),
                f: f.as_ptr(),
                f_len: f.len(),
            };
            let nrtl = RmActivityNrtl {
                tau: table,
                alpha: alpha.as_ptr(),
                alpha_len: alpha.len(),
            };
            let uniquac = RmActivityUniquac {
                tau: table,
                r: r.as_ptr(),
                r_len: r.len(),
                q: q.as_ptr(),
                q_len: q.len(),
            };
            let da: Vec<f64> = alpha.iter().map(|v| *v / 1024.0).collect();
            let expected = numbers(row[4]);
            let mut work = vec![0.0; 4 * n];
            let mut out = vec![0.0; expected.len()];
            for invalid in [false, true] {
                let t = if invalid {
                    0.0
                } else {
                    <f64 as Float>::from_f64(row[2].parse().unwrap())
                };
                // SAFETY: all model arrays live through the call; outputs and scratch are disjoint.
                let code = unsafe {
                    match row[0] {
                        "wilson_ln_gamma_dt" => rm_activity_wilson_ln_gamma_dt(
                            &table,
                            t,
                            x.as_ptr(),
                            n,
                            work.as_mut_ptr(),
                            work.len(),
                            out.as_mut_ptr(),
                            out.len(),
                            ptr::null_mut(),
                        ),
                        "wilson_excess_enthalpy" => rm_activity_wilson_excess_enthalpy(
                            &table,
                            t,
                            x.as_ptr(),
                            n,
                            work.as_mut_ptr(),
                            work.len(),
                            out.as_mut_ptr(),
                            ptr::null_mut(),
                        ),
                        "nrtl_ln_gamma_dt" => rm_activity_nrtl_ln_gamma_dt(
                            &nrtl,
                            t,
                            x.as_ptr(),
                            n,
                            da.as_ptr(),
                            da.len(),
                            work.as_mut_ptr(),
                            work.len(),
                            out.as_mut_ptr(),
                            out.len(),
                            ptr::null_mut(),
                        ),
                        "nrtl_excess_enthalpy" => rm_activity_nrtl_excess_enthalpy(
                            &nrtl,
                            t,
                            x.as_ptr(),
                            n,
                            da.as_ptr(),
                            da.len(),
                            work.as_mut_ptr(),
                            work.len(),
                            out.as_mut_ptr(),
                            ptr::null_mut(),
                        ),
                        "uniquac_ln_gamma_dt" => rm_activity_uniquac_ln_gamma_dt(
                            &uniquac,
                            t,
                            x.as_ptr(),
                            n,
                            work.as_mut_ptr(),
                            work.len(),
                            out.as_mut_ptr(),
                            out.len(),
                            ptr::null_mut(),
                        ),
                        "uniquac_excess_enthalpy" => rm_activity_uniquac_excess_enthalpy(
                            &uniquac,
                            t,
                            x.as_ptr(),
                            n,
                            work.as_mut_ptr(),
                            work.len(),
                            out.as_mut_ptr(),
                            ptr::null_mut(),
                        ),
                        "wilson_ln_gamma_dn" => rm_activity_wilson_ln_gamma_dn(
                            &table,
                            t,
                            x.as_ptr(),
                            n,
                            work.as_mut_ptr(),
                            work.len(),
                            out.as_mut_ptr(),
                            out.len(),
                            ptr::null_mut(),
                        ),
                        _ => panic!("unknown function"),
                    }
                };
                if invalid {
                    assert_eq!(
                        rm_activity_error_kind(code),
                        RM_ACTIVITY_INVALID_INPUT,
                        "{line}"
                    );
                } else {
                    assert_eq!(code, 0, "{line}");
                    let bound = row[5].parse::<f64>().unwrap()
                        * row[6].parse::<f64>().unwrap()
                        * <f64 as Float>::EPSILON.to_f64();
                    for (got, want) in out.iter().zip(&expected) {
                        assert!(
                            (got.to_f64() - want).abs() <= bound,
                            "{line}: {got} vs {want}"
                        );
                    }
                }
            }
            seen.insert(row[0].to_owned());
        }
    }
    assert_eq!(seen.len(), 7);
}

#[test]
fn references_and_invalid_temperature_f32() {
    let cases = cases();
    let mut seen = std::collections::HashSet::new();
    for data in [
        include_str!("../../tests/data/derivatives_t.tsv"),
        include_str!("../../tests/data/derivatives_n.tsv"),
    ] {
        for line in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
            let row: Vec<_> = line.split('\t').collect();
            let c = &cases[row[1]];
            let get = |key: &str| -> Vec<f32> {
                c.get(key).map_or_else(Vec::new, |v| {
                    v.iter().map(|v| <f32 as Float>::from_f64(*v)).collect()
                })
            };
            let [a, b, e, f, alpha, r, q] = ["a", "b", "e", "f", "alpha", "r", "q"].map(get);
            let x: Vec<f32> = numbers(row[3])
                .into_iter()
                .map(<f32 as Float>::from_f64)
                .collect();
            let n = x.len();
            let table = RmActivityInteraction {
                n,
                a: a.as_ptr(),
                a_len: a.len(),
                b: b.as_ptr(),
                b_len: b.len(),
                e: e.as_ptr(),
                e_len: e.len(),
                f: f.as_ptr(),
                f_len: f.len(),
            };
            let nrtl = RmActivityNrtl {
                tau: table,
                alpha: alpha.as_ptr(),
                alpha_len: alpha.len(),
            };
            let uniquac = RmActivityUniquac {
                tau: table,
                r: r.as_ptr(),
                r_len: r.len(),
                q: q.as_ptr(),
                q_len: q.len(),
            };
            let da: Vec<f32> = alpha.iter().map(|v| *v / 1024.0).collect();
            let expected = numbers(row[4]);
            let mut work = vec![0.0; 4 * n];
            let mut out = vec![0.0; expected.len()];
            for invalid in [false, true] {
                let t = if invalid {
                    0.0
                } else {
                    <f32 as Float>::from_f64(row[2].parse().unwrap())
                };
                // SAFETY: all model arrays live through the call; outputs and scratch are disjoint.
                let code = unsafe {
                    match row[0] {
                        "wilson_ln_gamma_dt" => rm_activity_wilson_ln_gamma_dt_f32(
                            &table,
                            t,
                            x.as_ptr(),
                            n,
                            work.as_mut_ptr(),
                            work.len(),
                            out.as_mut_ptr(),
                            out.len(),
                            ptr::null_mut(),
                        ),
                        "wilson_excess_enthalpy" => rm_activity_wilson_excess_enthalpy_f32(
                            &table,
                            t,
                            x.as_ptr(),
                            n,
                            work.as_mut_ptr(),
                            work.len(),
                            out.as_mut_ptr(),
                            ptr::null_mut(),
                        ),
                        "nrtl_ln_gamma_dt" => rm_activity_nrtl_ln_gamma_dt_f32(
                            &nrtl,
                            t,
                            x.as_ptr(),
                            n,
                            da.as_ptr(),
                            da.len(),
                            work.as_mut_ptr(),
                            work.len(),
                            out.as_mut_ptr(),
                            out.len(),
                            ptr::null_mut(),
                        ),
                        "nrtl_excess_enthalpy" => rm_activity_nrtl_excess_enthalpy_f32(
                            &nrtl,
                            t,
                            x.as_ptr(),
                            n,
                            da.as_ptr(),
                            da.len(),
                            work.as_mut_ptr(),
                            work.len(),
                            out.as_mut_ptr(),
                            ptr::null_mut(),
                        ),
                        "uniquac_ln_gamma_dt" => rm_activity_uniquac_ln_gamma_dt_f32(
                            &uniquac,
                            t,
                            x.as_ptr(),
                            n,
                            work.as_mut_ptr(),
                            work.len(),
                            out.as_mut_ptr(),
                            out.len(),
                            ptr::null_mut(),
                        ),
                        "uniquac_excess_enthalpy" => rm_activity_uniquac_excess_enthalpy_f32(
                            &uniquac,
                            t,
                            x.as_ptr(),
                            n,
                            work.as_mut_ptr(),
                            work.len(),
                            out.as_mut_ptr(),
                            ptr::null_mut(),
                        ),
                        "wilson_ln_gamma_dn" => rm_activity_wilson_ln_gamma_dn_f32(
                            &table,
                            t,
                            x.as_ptr(),
                            n,
                            work.as_mut_ptr(),
                            work.len(),
                            out.as_mut_ptr(),
                            out.len(),
                            ptr::null_mut(),
                        ),
                        _ => panic!("unknown function"),
                    }
                };
                if invalid {
                    assert_eq!(
                        rm_activity_error_kind(code),
                        RM_ACTIVITY_INVALID_INPUT,
                        "{line}"
                    );
                } else {
                    assert_eq!(code, 0, "{line}");
                    let bound = row[5].parse::<f64>().unwrap()
                        * row[6].parse::<f64>().unwrap()
                        * <f32 as Float>::EPSILON.to_f64();
                    for (got, want) in out.iter().zip(&expected) {
                        assert!(
                            (got.to_f64() - want).abs() <= bound,
                            "{line}: {got} vs {want}"
                        );
                    }
                }
            }
            seen.insert(row[0].to_owned());
        }
    }
    assert_eq!(seen.len(), 7);
}
