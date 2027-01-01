//! Regressions for the independent verification repairs.

use super::common::{self, Case, conv};
use ricemath_activity::binary::{
    margules_ln_gamma_dx, margules_stability, van_laar_ln_gamma_dx, van_laar_stability,
};
use ricemath_activity::derivatives_n::wilson_ln_gamma_dn;
use ricemath_activity::derivatives_t::{
    nrtl_excess_enthalpy, nrtl_ln_gamma_dt, uniquac_excess_enthalpy, uniquac_ln_gamma_dt,
    wilson_excess_enthalpy, wilson_ln_gamma_dt,
};
use ricemath_activity::unifac_derivatives::{
    unifac_dortmund_excess_enthalpy, unifac_dortmund_ln_gamma_dn, unifac_dortmund_ln_gamma_dt,
    unifac_excess_enthalpy, unifac_ln_gamma_dn, unifac_ln_gamma_dt,
};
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
            let disposition = ledger
                .lines()
                .find(|row| row.starts_with(&format!("| {} |", cells[1])))
                .unwrap_or_else(|| panic!("missing disposition for {}", cells[1]));
            assert!(
                disposition.contains("repaired")
                    || disposition.contains("cannot close")
                    || disposition.contains("open:"),
                "{disposition}"
            );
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
        "margules_ln_gamma_dx" => margules_ln_gamma_dx(a, b, x).unwrap().to_vec(),
        "van_laar_ln_gamma_dx" => van_laar_ln_gamma_dx(a, b, x).unwrap().to_vec(),
        "margules_stability" => vec![margules_stability(a, b, x).unwrap()],
        "van_laar_stability" => vec![van_laar_stability(a, b, x).unwrap()],
        _ => panic!("unknown key {key}"),
    }
}

fn group<T: Float>(key: &str, c: &Case, t: T, x: &[T]) -> Vec<T> {
    let [a, b, e, f] = ["a", "b", "e", "f"].map(|k| conv::<T>(&c.get(k)));
    let [r, q, nu] = ["R", "Q", "nu"].map(|k| conv::<T>(&c.get(k)));
    let main = c.get::<usize>("main");
    let m = c.get::<usize>("m")[0];
    let g = Groups::new(x.len(), m, &r, &q, &main, &nu).unwrap();
    let p = Interaction::new(m, &a, &b, &e, &f).unwrap();
    let mut work = vec![0.0; 7 * r.len()];
    let mut out = vec![
        T::from_f64(0.0);
        if key.ends_with("_dn") {
            x.len() * x.len()
        } else {
            x.len()
        }
    ];
    match key {
        "unifac_ln_gamma_dt" => unifac_ln_gamma_dt(&g, &p, t, x, &mut work, &mut out).unwrap(),
        "unifac_dortmund_ln_gamma_dt" => {
            unifac_dortmund_ln_gamma_dt(&g, &p, t, x, &mut work, &mut out).unwrap();
        }
        "unifac_ln_gamma_dn" => unifac_ln_gamma_dn(&g, &p, t, x, &mut work, &mut out).unwrap(),
        "unifac_dortmund_ln_gamma_dn" => {
            unifac_dortmund_ln_gamma_dn(&g, &p, t, x, &mut work, &mut out).unwrap();
        }
        "unifac_excess_enthalpy" => {
            return vec![unifac_excess_enthalpy(&g, &p, t, x, &mut work).unwrap()];
        }
        "unifac_dortmund_excess_enthalpy" => {
            return vec![unifac_dortmund_excess_enthalpy(&g, &p, t, x, &mut work).unwrap()];
        }
        _ => panic!("unknown key {key}"),
    }
    out
}

fn evaluate<T: Float>(key: &str, c: &Case, t: T, x: &[T]) -> Vec<T> {
    if key.starts_with("margules") || key.starts_with("van_laar") {
        return binary(key, c, x[0]);
    }
    if key.starts_with("unifac") {
        return group(key, c, t, x);
    }
    let n = x.len();
    let [a, b, e, f] = ["a", "b", "e", "f"].map(|k| conv::<T>(&c.get(k)));
    let p = Interaction::new(n, &a, &b, &e, &f).unwrap();
    let mut w = vec![0.0; 4 * n];
    let mut out = vec![T::from_f64(0.0); if key.ends_with("_dn") { n * n } else { n }];
    let alpha = conv::<T>(&c.get("alpha"));
    let alpha_dt = vec![T::from_f64(0.0); alpha.len()];
    let [r, q] = ["r", "q"].map(|k| conv::<T>(&c.get(k)));
    let [v, d] = ["v", "delta"].map(|k| conv::<T>(&c.get(k)));
    match key {
        "wilson_ln_gamma_dt" => wilson_ln_gamma_dt(&p, t, x, &mut w, &mut out).unwrap(),
        "wilson_ln_gamma_dn" => wilson_ln_gamma_dn(&p, t, x, &mut w, &mut out).unwrap(),
        "wilson_excess_enthalpy" => return vec![wilson_excess_enthalpy(&p, t, x, &mut w).unwrap()],
        "nrtl_ln_gamma_dt" => {
            nrtl_ln_gamma_dt(&p, &alpha, &alpha_dt, t, x, &mut w, &mut out).unwrap();
        }
        "nrtl_excess_enthalpy" => {
            return vec![nrtl_excess_enthalpy(&p, &alpha, &alpha_dt, t, x, &mut w).unwrap()];
        }
        "nrtl_ln_gamma_dn" => {
            ricemath_activity::nrtl::nrtl_ln_gamma_dn(&p, &alpha, t, x, &mut w, &mut out).unwrap();
        }
        "uniquac_ln_gamma_dt" => uniquac_ln_gamma_dt(&r, &q, &p, t, x, &mut w, &mut out).unwrap(),
        "uniquac_excess_enthalpy" => {
            return vec![uniquac_excess_enthalpy(&r, &q, &p, t, x, &mut w).unwrap()];
        }
        "uniquac_ln_gamma_dn" => {
            ricemath_activity::uniquac::uniquac_ln_gamma_dn(&r, &q, &p, t, x, &mut w, &mut out)
                .unwrap();
        }
        "regular_ln_gamma_dn" => {
            ricemath_activity::regular::regular_ln_gamma_dn(&v, &d, t, x, &mut out).unwrap();
        }
        "regular_flory_huggins_ln_gamma_dn" => {
            ricemath_activity::regular::regular_flory_huggins_ln_gamma_dn(&v, &d, t, x, &mut out)
                .unwrap();
        }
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
        let x: Vec<T> = f[3]
            .split(',')
            .map(|s| T::from_f64(s.parse().unwrap()))
            .collect();
        let i = f[4].parse::<usize>().unwrap();
        let o = f[5].parse::<f64>().unwrap();
        let s = f[6].parse::<f64>().unwrap();
        let scale = f[7].parse::<f64>().unwrap();
        let k = f[8].parse::<f64>().unwrap();
        let y = evaluate(key, &cases[&cid], t, &x)[i].to_f64();
        let bound = k * T::EPSILON.to_f64() * scale;
        assert!(
            y.is_finite() && (y - o).abs() <= bound,
            "{key} {cid} {i}: {y} vs {o}, bound {bound}"
        );
        assert!((o - s).abs() <= f64::EPSILON * scale);
        coverage.insert(key);
    }
    assert_eq!(coverage.len(), 21);
}

#[test]
// Given fresh independent derivative references, when f64 calls run, then every component agrees within its established bound.
fn fresh_derivatives_f64() {
    replay::<f64>();
}

#[test]
// Given fresh independent derivative references, when f32 calls run, then every component agrees within its established bound.
fn fresh_derivatives_f32() {
    replay::<f32>();
}

fn temperature_call<T: Float>(
    model: usize,
    p: &Interaction<'_, T>,
    t: T,
    x: &[T],
    work: &mut [f64],
    out: &mut [T],
) -> Result<(), Error> {
    let n = x.len();
    let geometry = vec![T::from_f64(1.0); n];
    let alpha = vec![T::from_f64(0.0); n * n];
    match model {
        0 => wilson_ln_gamma_dt(p, t, x, work, out),
        1 => nrtl_ln_gamma_dt(p, &alpha, &alpha, t, x, work, out),
        2 => uniquac_ln_gamma_dt(&geometry, &geometry, p, t, x, work, out),
        _ => {
            let main = [0];
            let counts = vec![T::from_f64(1.0); n];
            let groups = Groups::new(n, 1, &geometry[..1], &geometry[..1], &main, &counts).unwrap();
            let psi = Interaction::new(1, &[], &[], &[], &[]).unwrap();
            unifac_dortmund_ln_gamma_dt(&groups, &psi, t, x, work, out)
        }
    }
}

fn temperature_boundaries<T: Float>() {
    for n in 1..=3 {
        let p = Interaction::new(n, &[], &[], &[], &[]).unwrap();
        let x = vec![T::from_f64(1.0); n];
        for (model, need) in [2 * n, 4 * n, 2 * n, 7].into_iter().enumerate() {
            let mut work = vec![0.0; need];
            let mut out = vec![T::from_f64(0.0); n];
            temperature_call(model, &p, T::from_f64(320.0), &x, &mut work, &mut out).unwrap();
            assert!(out.iter().all(|v| v.to_f64().is_finite()));
            assert!(matches!(
                temperature_call(
                    model,
                    &p,
                    T::from_f64(320.0),
                    &x,
                    &mut work[..need - 1],
                    &mut out
                ),
                Err(Error::InvalidInput { name: "work", .. })
            ));
            assert!(matches!(
                temperature_call(
                    model,
                    &p,
                    T::from_f64(320.0),
                    &x,
                    &mut work,
                    &mut out[..n - 1]
                ),
                Err(Error::InvalidInput { name: "out", .. })
            ));
            for bad in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                assert!(matches!(
                    temperature_call(model, &p, T::from_f64(bad), &x, &mut work, &mut out),
                    Err(Error::InvalidInput { name: "t", .. })
                ));
            }
            for invalid in [0.0, -1.0] {
                let bad = vec![T::from_f64(invalid); n];
                assert!(matches!(
                    temperature_call(model, &p, T::from_f64(320.0), &bad, &mut work, &mut out),
                    Err(Error::InvalidInput { name: "x", .. })
                ));
            }
            let mut endpoint = vec![T::from_f64(0.0); n];
            endpoint[n - 1] = T::from_f64(1.0);
            temperature_call(
                model,
                &p,
                T::from_f64(320.0),
                &endpoint,
                &mut work,
                &mut out,
            )
            .unwrap();
            assert!(out.iter().all(|v| v.to_f64().is_finite()));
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
    assert!(matches!(
        edh_ln_gamma_propagate([1.0_f64, 1.5, 0.0], [0.0, 0.0, 0.1], 2, 1, None),
        Err(UncertainError::Unavailable(_))
    ));
    assert!(matches!(
        edh_ln_gamma_propagate([1.0_f64, 1.5, 0.3], [-1.0, 0.0, 0.0], 2, 1, None),
        Err(UncertainError::BadStdDev { .. })
    ));
    let bad = [[1.0, 2.0, 0.0], [2.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    assert!(matches!(
        edh_ln_gamma_propagate([1.0_f64, 1.5, 0.3], [0.01, 0.1, 0.02], 2, 1, Some(&bad)),
        Err(UncertainError::BadCorrelation { .. })
    ));
}

fn finite_or_named<T: Float>(result: Result<Vec<T>, Error>, field: &str) {
    match result {
        Ok(values) => assert!(
            values.iter().all(|v| v.to_f64().is_finite()),
            "{field}: {values:?}"
        ),
        Err(Error::InvalidInput { name, .. }) => assert_eq!(name, field),
        Err(Error::NoValue { .. }) => (),
        other => panic!("unexpected outcome for {field}: {other:?}"),
    }
}

fn table_edges<T: Float>(z: T) {
    for field in 0..4 {
        let mut tables = [[T::from_f64(0.0); 4]; 4];
        tables[field][1] = z;
        let [a, b, e, f] = tables;
        let p = Interaction::new(2, &a, &b, &e, &f).unwrap();
        let mut out = [T::from_f64(0.0); 2];
        let result = ricemath_activity::wilson::wilson_ln_gamma(
            &p,
            T::from_f64(320.0),
            &[T::from_f64(0.375), T::from_f64(0.625)],
            &mut [0.0; 2],
            &mut out,
        );
        finite_or_named(result.map(|()| out.to_vec()), "t");
    }
}

fn scalar_edges<T: Float>() {
    let narrow = T::MANTISSA_DIGITS == 24;
    let sub = if narrow {
        f64::from(f32::from_bits(1))
    } else {
        f64::from_bits(1)
    };
    let max = if narrow {
        f64::from(f32::MAX)
    } else {
        f64::MAX
    };
    for edge in [-0.0, sub, max] {
        let z = T::from_f64(edge);
        for index in 0..2 {
            for field in [
                "t", "x", "v", "delta", "r", "q", "alpha", "psat", "a12", "a21", "x1",
            ] {
                let mut x = [T::from_f64(0.375), T::from_f64(0.625)];
                let mut v = [T::from_f64(0.0001); 2];
                let mut d = [T::from_f64(100.0); 2];
                let mut r = [T::from_f64(1.0); 2];
                let mut q = r;
                let mut al = [T::from_f64(0.0); 4];
                let mut ps = [T::from_f64(100.0); 2];
                let mut ab = [T::from_f64(0.5); 2];
                let mut bx = T::from_f64(0.375);
                let t = if field == "t" { z } else { T::from_f64(320.0) };
                match field {
                    "x" => x[index] = z,
                    "v" => v[index] = z,
                    "delta" => d[index] = z,
                    "r" => r[index] = z,
                    "q" => q[index] = z,
                    "alpha" => al[index + 1] = z,
                    "psat" => ps[index] = z,
                    "a12" => ab[0] = z,
                    "a21" => ab[1] = z,
                    "x1" => bx = z,
                    _ => (),
                }
                let p = Interaction::new(2, &[], &[], &[], &[]).unwrap();
                let mut work = [0.0; 8];
                let mut out = [T::from_f64(0.0); 2];
                let result = match field {
                    "v" | "delta" => {
                        ricemath_activity::regular::regular_ln_gamma(&v, &d, t, &x, &mut out)
                            .map(|()| out.to_vec())
                    }
                    "r" | "q" => ricemath_activity::uniquac::uniquac_ln_gamma(
                        &r, &q, &p, t, &x, &mut work, &mut out,
                    )
                    .map(|()| out.to_vec()),
                    "alpha" => {
                        ricemath_activity::nrtl::nrtl_ln_gamma(&p, &al, t, &x, &mut work, &mut out)
                            .map(|()| out.to_vec())
                    }
                    "psat" => ricemath_activity::vle::bubble_pressure(
                        &ps,
                        &x,
                        |_, lg| {
                            lg.fill(T::from_f64(0.0));
                            Ok(())
                        },
                        &mut out,
                    )
                    .map(|p| vec![p, out[0], out[1]]),
                    "a12" | "a21" | "x1" => {
                        ricemath_activity::binary::margules_ln_gamma(ab[0], ab[1], bx)
                            .map(|v| v.to_vec())
                    }
                    _ => ricemath_activity::wilson::wilson_ln_gamma(&p, t, &x, &mut work, &mut out)
                        .map(|()| out.to_vec()),
                };
                finite_or_named(result, field);
            }
        }
        table_edges(z);
    }
}

#[test]
// Given signed zero, subnormal and MAX field values, when representative scalar and table positions run, then results are finite or preserve the named input/nonfinite error, both widths.
fn signed_zero_subnormal_max_both_widths() {
    scalar_edges::<f64>();
    scalar_edges::<f32>();
}

#[test]
// Given fresh derivative inputs, when f32 results are compared with f64, then they are rounded once from the promoted calculation.
fn fresh_derivatives_round_once() {
    let cases = common::cases();
    for line in include_str!("generated/repairs.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
    {
        let f: Vec<_> = line.split('\t').collect();
        let c = &cases[&f[1].parse::<usize>().unwrap()];
        let x: Vec<f64> = f[3].split(',').map(|v| v.parse().unwrap()).collect();
        let t = f[2].parse().unwrap();
        let wide = evaluate::<f64>(f[0], c, t, &x);
        let narrow = evaluate::<f32>(f[0], c, f32::from_f64(t), &conv::<f32>(&x));
        for (a, b) in narrow.iter().zip(wide) {
            assert_eq!(a.to_bits(), f32::from_f64(b).to_bits(), "{}", f[0]);
        }
    }
}

#[test]
// Given present binding declarations, when the generated inventory is checked, then absent and present items remain reproducible without claiming runtime coverage.
fn binding_inventory_is_current() {
    let output = std::process::Command::new("python3")
        .args(["-I", "tools/check_sverif_bindings.py", "--check"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
}

#[test]
// Given the shared physical/version/work constants, when their item docs are inspected, then each has an associated compiling example.
fn shared_constant_examples_are_present() {
    for (path, name) in [
        ("src/lib.rs", "GAS_CONSTANT"),
        ("src/lib.rs", "VERSION"),
        ("src/nrtl.rs", "NRTL_WORK"),
    ] {
        let source =
            std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
                .unwrap();
        let before = source.split(&format!("pub const {name}:")).next().unwrap();
        let docs: Vec<_> = before
            .lines()
            .rev()
            .take_while(|line| line.starts_with("///"))
            .collect();
        assert!(
            docs.iter().any(|line| line.contains("# Examples")),
            "{name}"
        );
        assert!(docs.iter().any(|line| line.contains("Source:")), "{name}");
    }
}

#[test]
// Given exact uncertain Pitzer inputs, when both outputs run, then nominal values equal plain calls and standard deviations are exactly zero in both widths.
fn pitzer_exact_uncertainty() {
    fn check<T: Float>() {
        use ricemath_activity::electrolyte::{
            PitzerSalt, pitzer_ln_gamma, pitzer_osmotic_coefficient,
        };
        use ricemath_activity::uncertain::Measured;
        use ricemath_activity::uncertain_electrolyte::{
            PitzerSaltU, pitzer_ln_gamma_u, pitzer_osmotic_coefficient_u,
        };
        let salt = PitzerSalt {
            a_phi: T::from_f64(0.39),
            beta0: T::from_f64(0.0765),
            beta1: T::from_f64(0.2664),
            c_phi: T::from_f64(0.00127),
            alpha: T::from_f64(2.0),
            z_m: 1,
            z_x: 1,
            nu_m: 1,
            nu_x: 1,
        };
        let exact = PitzerSaltU::new_u(&salt);
        for m in [0.0, 0.125, 1.0] {
            let m = T::from_f64(m);
            let gamma = pitzer_ln_gamma_u(&exact, Measured::exact(m)).unwrap();
            let phi = pitzer_osmotic_coefficient_u(&exact, Measured::exact(m)).unwrap();
            assert_eq!(gamma.value, pitzer_ln_gamma(&salt, m).unwrap());
            assert_eq!(phi.value, pitzer_osmotic_coefficient(&salt, m).unwrap());
            assert_eq!(gamma.std_dev.to_f64(), 0.0);
            assert_eq!(phi.std_dev.to_f64(), 0.0);
        }
    }
    check::<f64>();
    check::<f32>();
}

#[test]
// Given each fresh derivative family, when its input tuples are compared with existing reference files, then at least one input per key is new and each key includes a zero-amount probe.
fn fresh_derivative_inputs_are_new_and_include_limits() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let files: Vec<_> = std::fs::read_dir(root.join("tests/data"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "tsv"))
        .map(|p| std::fs::read_to_string(p).unwrap())
        .collect();
    let mut seen = std::collections::BTreeMap::new();
    for line in include_str!("generated/repairs.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
    {
        let fields: Vec<_> = line.split('\t').collect();
        if fields[4] != "0" {
            continue;
        }
        let key = fields[0];
        let x: Vec<f64> = fields[3].split(',').map(|s| s.parse().unwrap()).collect();
        let repeated = files.iter().any(|file| {
            file.lines().any(|line| {
                let f: Vec<_> = line.split('\t').collect();
                if f.len() < 4 || f[0] != key || f[1] != fields[1] {
                    return false;
                }
                let same_t = key.starts_with("margules")
                    || key.starts_with("van_laar")
                    || f[2].parse::<f64>().ok() == fields[2].parse::<f64>().ok();
                let old_x: Option<Vec<f64>> = f[3].split(',').map(|s| s.parse().ok()).collect();
                same_t && old_x.as_deref() == Some(x.as_slice())
            })
        });
        let entry = seen.entry(key).or_insert((false, false));
        entry.0 |= !repeated;
        entry.1 |= x.contains(&0.0);
    }
    assert_eq!(seen.len(), 21);
    for (key, (fresh, limit)) in seen {
        assert!(fresh && limit, "{key}: fresh={fresh}, limit={limit}");
    }
}
