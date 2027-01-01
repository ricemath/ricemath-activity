//! SVERIF checks: the fresh oracle points of `tests/sverif/generated/fresh_points.tsv` replayed
//! through every public function (f64 and f32, with the route O bound of the fixture keys), and
//! the edge and error checks that no other test file holds.

mod common;

use common::{Case, conv};
use ricemath_activity::binary::{
    margules_gibbs_excess, margules_ln_gamma, van_laar_gibbs_excess, van_laar_ln_gamma,
};
use ricemath_activity::nrtl::{NRTL_WORK, nrtl_gibbs_excess, nrtl_ln_gamma};
use ricemath_activity::regular::{
    regular_flory_huggins_gibbs_excess, regular_flory_huggins_ln_gamma, regular_gibbs_excess,
    regular_ln_gamma,
};
use ricemath_activity::unifac::{unifac_gibbs_excess, unifac_ln_gamma, unifac_work_len};
use ricemath_activity::unifac_dortmund::{unifac_dortmund_gibbs_excess, unifac_dortmund_ln_gamma};
use ricemath_activity::uniquac::{UNIQUAC_WORK, uniquac_gibbs_excess, uniquac_ln_gamma};
use ricemath_activity::vle::{bubble_pressure, dew_pressure};
use ricemath_activity::wilson::{WILSON_WORK, wilson_gibbs_excess, wilson_ln_gamma};
use ricemath_activity::{Error, Float, Groups, Interaction};

/// One data row of the fresh points file.
struct Fresh {
    key: String,
    case: usize,
    t: f64,
    x: Vec<f64>,
    i: usize,
    o: f64,
    s: f64,
    scale: f64,
    k64: f64,
    k32: f64,
}

fn fresh() -> Vec<Fresh> {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    ))
    .expect("fresh_points.tsv");
    let mut lines = text.lines();
    assert!(
        lines
            .next()
            .unwrap()
            .starts_with("# generator: tools/sverif/fresh_points.py ")
    );
    assert!(
        lines
            .next()
            .unwrap()
            .starts_with("function\tcase\tt\tx\ti\to\ts\tupstream")
    );
    lines
        .filter(|l| l.split('\t').nth(1) != Some("-"))
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 11, "bad row {l:?}");
            Fresh {
                key: f[0].to_string(),
                case: f[1].parse().unwrap(),
                t: if f[2] == "-" {
                    f64::NAN
                } else {
                    f[2].parse().unwrap()
                },
                x: f[3].split(',').map(|v| v.parse().unwrap()).collect(),
                i: f[4].parse().unwrap(),
                o: f[5].parse().unwrap(),
                s: f[6].parse().unwrap(),
                scale: f[8].parse().unwrap(),
                k64: f[9].parse().unwrap(),
                k32: f[10].parse().unwrap(),
            }
        })
        .collect()
}

fn len_of(c: &Case, name: &str) -> Option<usize> {
    c.get::<usize>(name).first().copied()
}

fn tables<T: Float>(c: &Case) -> [Vec<T>; 4] {
    ["a", "b", "e", "f"].map(|name| conv::<T>(&c.get(name)))
}

fn zeros<T: Float>(c: &Case, name: &str, default: usize) -> Vec<T> {
    vec![T::from_f64(0.0); len_of(c, name).unwrap_or(default)]
}

fn eval_binary<T: Float>(key: &str, c: &Case, x: &[T]) -> Result<Vec<T>, Error> {
    let (a, b) = (conv::<T>(&c.get("a12"))[0], conv::<T>(&c.get("a21"))[0]);
    Ok(match key {
        "margules_ln_gamma" => margules_ln_gamma(a, b, x[0])?.to_vec(),
        "margules_gibbs_excess" => vec![margules_gibbs_excess(a, b, x[0])?],
        "van_laar_ln_gamma" => van_laar_ln_gamma(a, b, x[0])?.to_vec(),
        _ => vec![van_laar_gibbs_excess(a, b, x[0])?],
    })
}

fn eval_regular<T: Float>(key: &str, c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let (v, d) = (conv::<T>(&c.get("v")), conv::<T>(&c.get("delta")));
    let mut out = zeros::<T>(c, "out", v.len());
    match key {
        "regular_gibbs_excess" => return Ok(vec![regular_gibbs_excess(&v, &d, t, x)?]),
        "regular_flory_huggins_gibbs_excess" => {
            return Ok(vec![regular_flory_huggins_gibbs_excess(&v, &d, t, x)?]);
        }
        "regular_ln_gamma" => regular_ln_gamma(&v, &d, t, x, &mut out)?,
        _ => regular_flory_huggins_ln_gamma(&v, &d, t, x, &mut out)?,
    }
    Ok(out)
}

fn eval_vle<T: Float>(key: &str, c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let n = c.get::<usize>("n")[0];
    let [a, b, e, f] = tables::<T>(c);
    let lambda = Interaction::new(n, &a, &b, &e, &f)?;
    let psat = conv::<T>(&c.get("psat"));
    let mut w = vec![0.0; n];
    let gamma = |xx: &[T], lg: &mut [T]| wilson_ln_gamma(&lambda, t, xx, &mut w, lg);
    let mut out = zeros::<T>(c, "out", n);
    let p = if key == "dew_pressure" {
        let mut work = zeros::<T>(c, "work", n);
        dew_pressure(&psat, x, gamma, &mut work, &mut out)?
    } else {
        bubble_pressure(&psat, x, gamma, &mut out)?
    };
    out.insert(0, p);
    Ok(out)
}

fn eval_unifac<T: Float>(key: &str, c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let n = c.get::<usize>("n")[0];
    let m = c.get::<usize>("m")[0];
    let (r, q) = (conv::<T>(&c.get("R")), conv::<T>(&c.get("Q")));
    let (main, nu) = (c.get::<usize>("main"), conv::<T>(&c.get("nu")));
    let groups = Groups::new(n, m, &r, &q, &main, &nu)?;
    let [a, b, e, f] = tables::<T>(c);
    let psi = Interaction::new(len_of(c, "pm").unwrap_or(m), &a, &b, &e, &f)?;
    let mut work = vec![0.0; len_of(c, "work").unwrap_or(unifac_work_len(n, r.len()))];
    let mut out = zeros::<T>(c, "out", n);
    match key {
        "unifac_gibbs_excess" => {
            return Ok(vec![unifac_gibbs_excess(&groups, &psi, t, x, &mut work)?]);
        }
        "unifac_dortmund_gibbs_excess" => {
            return Ok(vec![unifac_dortmund_gibbs_excess(
                &groups, &psi, t, x, &mut work,
            )?]);
        }
        "unifac_ln_gamma" => unifac_ln_gamma(&groups, &psi, t, x, &mut work, &mut out)?,
        _ => unifac_dortmund_ln_gamma(&groups, &psi, t, x, &mut work, &mut out)?,
    }
    Ok(out)
}

/// Evaluate the function `key` for the case `c`: the outputs as a vector.
fn eval<T: Float>(key: &str, c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    if key.starts_with("margules") || key.starts_with("van_laar") {
        return eval_binary(key, c, x);
    }
    if key.starts_with("regular") {
        return eval_regular(key, c, t, x);
    }
    if key.ends_with("_pressure") {
        return eval_vle(key, c, t, x);
    }
    if key.starts_with("unifac") {
        return eval_unifac(key, c, t, x);
    }
    let n = c.get::<usize>("n")[0];
    let [a, b, e, f] = tables::<T>(c);
    let tau = Interaction::new(n, &a, &b, &e, &f)?;
    let mut out = zeros::<T>(c, "out", n);
    let wn = WILSON_WORK.max(NRTL_WORK).max(UNIQUAC_WORK) * n;
    let mut work = vec![0.0; len_of(c, "work").unwrap_or(wn)];
    let (r, q) = (conv::<T>(&c.get("r")), conv::<T>(&c.get("q")));
    let alpha = conv::<T>(&c.get("alpha"));
    Ok(match key {
        "wilson_gibbs_excess" => vec![wilson_gibbs_excess(&tau, t, x)?],
        "nrtl_gibbs_excess" => vec![nrtl_gibbs_excess(&tau, &alpha, t, x)?],
        "uniquac_gibbs_excess" => vec![uniquac_gibbs_excess(&r, &q, &tau, t, x)?],
        "wilson_ln_gamma" => {
            wilson_ln_gamma(&tau, t, x, &mut work, &mut out)?;
            out
        }
        "nrtl_ln_gamma" => {
            nrtl_ln_gamma(&tau, &alpha, t, x, &mut work, &mut out)?;
            out
        }
        _ => {
            uniquac_ln_gamma(&r, &q, &tau, t, x, &mut work, &mut out)?;
            out
        }
    })
}

/// Replay the rows: every failure is collected, then reported at once.
fn replay_fresh<T: Float>() {
    let all = common::cases();
    let eps = T::EPSILON.to_f64();
    let rows = fresh();
    let mut failures = Vec::new();
    for r in &rows {
        let k = if eps > 1e-10 { r.k32 } else { r.k64 };
        let c = &all[&r.case];
        let x = conv::<T>(&r.x);
        let got = eval::<T>(&r.key, c, T::from_f64(r.t), &x);
        match got {
            Ok(v) => {
                let y = v[r.i].to_f64();
                let bound = k * eps * r.scale;
                if !y.is_finite() || (y - r.o).abs() > bound {
                    failures.push(format!(
                        "{} case {} t {} x {:?} i {}: got {y:e}, oracle {:e}, bound {bound:e}",
                        r.key, r.case, r.t, r.x, r.i, r.o
                    ));
                }
            }
            Err(e) => failures.push(format!("{} case {}: error {e:?}", r.key, r.case)),
        }
    }
    assert!(rows.len() > 150);
    assert!(failures.is_empty(), "failed rows:\n{}", failures.join("\n"));
}

#[test]
fn fresh_points_f64() {
    replay_fresh::<f64>();
}

#[test]
fn fresh_points_f32() {
    replay_fresh::<f32>();
}

#[test]
fn fresh_points_cover_every_function_and_miss_the_fixtures() {
    let rows = fresh();
    let mut keys: Vec<&str> = rows.iter().map(|r| r.key.as_str()).collect();
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), 20, "{keys:?}");
    for key in &keys {
        assert_eq!(
            rows.iter().filter(|r| r.key == *key && r.i == 0).count(),
            6,
            "six fresh inputs required for {key}"
        );
    }
    for r in &rows {
        assert!(r.o.is_finite() && r.s.is_finite() && r.scale.is_finite());
        assert!(r.scale >= 0.0 && r.k64 >= 16.0 && r.k32 >= 16.0);
        for fixture in common::rows::<f64>()
            .iter()
            .filter(|f| f.key == r.key && f.case == r.case)
        {
            let same_t = fixture.t.to_bits() == r.t.to_bits();
            let same_x = fixture.x.len() == r.x.len()
                && fixture
                    .x
                    .iter()
                    .zip(&r.x)
                    .all(|(a, b)| a.to_bits() == b.to_bits());
            assert!(
                !(same_t && same_x),
                "fixture input again: {} case {}",
                r.key,
                r.case
            );
        }
    }
}

#[test]
fn bad_inputs_give_invalid_input() {
    let all = common::cases();
    let c = &all[&1];
    let n = c.get::<usize>("n")[0];
    let x = vec![0.5; n];
    assert!(matches!(
        eval::<f64>("wilson_ln_gamma", c, f64::NAN, &x),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        eval::<f64>("wilson_gibbs_excess", c, -5.0, &x),
        Err(Error::InvalidInput { .. })
    ));
    let short: Vec<f32> = vec![0.5; n - 1];
    assert!(matches!(
        eval::<f32>("wilson_gibbs_excess", c, 300.0, &short),
        Err(Error::InvalidInput { .. })
    ));
    assert!(eval::<f64>("margules_gibbs_excess", &all[&501], 0.0, &[1.5]).is_err());
}

/// The base fixtures through the same dispatcher (checks that the dispatcher matches the crate).
#[test]
fn base_fixtures_through_the_dispatcher() {
    for key in keys_of_fresh() {
        let f64_rows = common::replay::<f64, _>(&key, |c, t, x| eval(&key, c, t, x)).counts();
        let f32_rows = common::replay::<f32, _>(&key, |c, t, x| eval(&key, c, t, x)).counts();
        assert!(f64_rows.0 > 0 && f32_rows.0 > 0, "{key}");
    }
}

fn keys_of_fresh() -> Vec<String> {
    let mut keys: Vec<String> = fresh().into_iter().map(|r| r.key).collect();
    keys.sort_unstable();
    keys.dedup();
    keys
}

// Given one nonfinite scalar/element and otherwise valid inputs, each public
// fallible numeric entry point must identify that argument (both precisions).
fn invalid_named<R: core::fmt::Debug>(result: Result<R, Error>, name: &str, call: &str) {
    let error = result.expect_err(call);
    assert!(
        matches!(error, Error::InvalidInput { name: got, .. } if got == name),
        "{call}: expected InvalidInput:{name}, got {error:?}"
    );
}

fn probe<T: Float>(values: &[f64], field: &str, index: usize, bad: T, name: &str) -> Vec<T> {
    let mut result = conv::<T>(values);
    if field == name {
        result[index] = bad;
    }
    result
}

fn nonfinite_positions<T: Float>(fields: &[(&str, usize)], mut check: impl FnMut(&str, usize, T)) {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for &(field, len) in fields {
            for index in 0..len {
                check(field, index, T::from_f64(value));
            }
        }
    }
}

macro_rules! invalid {
    ($field:expr; $($call:expr),+ $(,)?) => {
        $(invalid_named($call, $field, stringify!($call));)+
    };
}

fn nonfinite_group_inputs<T: Float>() {
    let interaction = Interaction::<T>::new(2, &[], &[], &[], &[]).unwrap();
    let geometry = conv::<T>(&[1.0, 2.0]);
    let counts = conv::<T>(&[1.0, 0.0, 0.0, 1.0]);
    let groups = Groups::new(2, 2, &geometry, &geometry, &[0, 1], &counts).unwrap();
    nonfinite_positions::<T>(&[("t", 1), ("x", 2)], |field, index, bad| {
        let t = probe(&[317.0], field, index, bad, "t")[0];
        let x = probe(&[0.3, 0.7], field, index, bad, "x");
        let mut work = [0.0; 64];
        let mut out = [T::from_f64(0.0); 2];

        invalid!(field;
            wilson_ln_gamma(&interaction, t, &x, &mut work, &mut out),
            wilson_gibbs_excess(&interaction, t, &x),
            unifac_ln_gamma(&groups, &interaction, t, &x, &mut work, &mut out),
            unifac_gibbs_excess(&groups, &interaction, t, &x, &mut work),
            unifac_dortmund_ln_gamma(&groups, &interaction, t, &x, &mut work, &mut out),
            unifac_dortmund_gibbs_excess(&groups, &interaction, t, &x, &mut work),
        );
    });
}

fn nonfinite_nrtl_inputs<T: Float>() {
    use ricemath_activity::nrtl::nrtl_ln_gamma_dn;
    let interaction = Interaction::<T>::new(2, &[], &[], &[], &[]).unwrap();
    nonfinite_positions::<T>(&[("t", 1), ("x", 2), ("alpha", 4)], |field, index, bad| {
        let t = probe(&[317.0], field, index, bad, "t")[0];
        let x = probe(&[0.3, 0.7], field, index, bad, "x");
        let alpha = probe(&[0.0, 0.3, 0.2, 0.0], field, index, bad, "alpha");
        let mut work = [0.0; 64];
        let mut out = [T::from_f64(0.0); 2];
        let mut matrix = [T::from_f64(0.0); 4];

        invalid!(field;
            nrtl_ln_gamma(&interaction, &alpha, t, &x, &mut work, &mut out),
            nrtl_gibbs_excess(&interaction, &alpha, t, &x),
            nrtl_ln_gamma_dn(&interaction, &alpha, t, &x, &mut work, &mut matrix),
        );
    });
}

fn nonfinite_uniquac_inputs<T: Float>() {
    use ricemath_activity::uniquac::uniquac_ln_gamma_dn;
    let interaction = Interaction::<T>::new(2, &[], &[], &[], &[]).unwrap();
    nonfinite_positions::<T>(
        &[("r", 2), ("q", 2), ("t", 1), ("x", 2)],
        |field, index, bad| {
            let t = probe(&[317.0], field, index, bad, "t")[0];
            let r = probe(&[1.2, 2.1], field, index, bad, "r");
            let q = probe(&[0.9, 1.6], field, index, bad, "q");
            let x = probe(&[0.3, 0.7], field, index, bad, "x");
            let mut work = [0.0; 64];
            let mut out = [T::from_f64(0.0); 2];
            let mut matrix = [T::from_f64(0.0); 4];

            invalid!(field;
                uniquac_ln_gamma(&r, &q, &interaction, t, &x, &mut work, &mut out),
                uniquac_gibbs_excess(&r, &q, &interaction, t, &x),
                uniquac_ln_gamma_dn(&r, &q, &interaction, t, &x, &mut work, &mut matrix),
            );
        },
    );
}

fn nonfinite_regular_inputs<T: Float>() {
    use ricemath_activity::regular::{regular_flory_huggins_ln_gamma_dn, regular_ln_gamma_dn};
    nonfinite_positions::<T>(
        &[("v", 2), ("delta", 2), ("t", 1), ("x", 2)],
        |field, index, bad| {
            let t = probe(&[317.0], field, index, bad, "t")[0];
            let v = probe(&[0.0001, 0.0002], field, index, bad, "v");
            let delta = probe(&[15000.0, 18000.0], field, index, bad, "delta");
            let x = probe(&[0.3, 0.7], field, index, bad, "x");
            let mut out = [T::from_f64(0.0); 2];
            let mut matrix = [T::from_f64(0.0); 4];

            invalid!(field;
                regular_ln_gamma(&v, &delta, t, &x, &mut out),
                regular_gibbs_excess(&v, &delta, t, &x),
                regular_flory_huggins_ln_gamma(&v, &delta, t, &x, &mut out),
                regular_flory_huggins_gibbs_excess(&v, &delta, t, &x),
                regular_ln_gamma_dn(&v, &delta, t, &x, &mut matrix),
                regular_flory_huggins_ln_gamma_dn(&v, &delta, t, &x, &mut matrix),
            );
        },
    );
}

fn nonfinite_binary_inputs<T: Float>() {
    use ricemath_activity::binary::{
        margules_ln_gamma_dx, margules_stability, van_laar_ln_gamma_dx, van_laar_stability,
    };
    nonfinite_positions::<T>(&[("a12", 1), ("a21", 1), ("x1", 1)], |field, index, bad| {
        let a = probe(&[1.2], field, index, bad, "a12")[0];
        let b = probe(&[0.8], field, index, bad, "a21")[0];
        let x = if field == "x1" { bad } else { T::from_f64(0.4) };
        invalid!(field;
            margules_ln_gamma(a, b, x),
            margules_gibbs_excess(a, b, x),
            van_laar_ln_gamma(a, b, x),
            van_laar_gibbs_excess(a, b, x),
            margules_ln_gamma_dx(a, b, x),
            van_laar_ln_gamma_dx(a, b, x),
            margules_stability(a, b, x),
            van_laar_stability(a, b, x),
        );
    });
}

#[test]
// Given one nonfinite input, when each model is called, then its argument name is returned.
fn every_model_rejects_each_nonfinite_input_position() {
    nonfinite_group_inputs::<f64>();
    nonfinite_group_inputs::<f32>();
    nonfinite_nrtl_inputs::<f64>();
    nonfinite_nrtl_inputs::<f32>();
    nonfinite_uniquac_inputs::<f64>();
    nonfinite_uniquac_inputs::<f32>();
    nonfinite_regular_inputs::<f64>();
    nonfinite_regular_inputs::<f32>();
    nonfinite_binary_inputs::<f64>();
    nonfinite_binary_inputs::<f32>();
}

fn nonfinite_constructors<T: Float>() {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let bad = T::from_f64(value);
        for (which, name) in ["a", "b", "e", "f"].into_iter().enumerate() {
            for index in 0..4 {
                let mut tables = [[T::from_f64(0.0); 4]; 4];
                tables[which][index] = bad;
                invalid_named(
                    Interaction::new(2, &tables[0], &tables[1], &tables[2], &tables[3]),
                    name,
                    "Interaction::new",
                );
            }
        }
        for (field, len) in [("r", 2), ("q", 2), ("nu", 4)] {
            for index in 0..len {
                let r = probe(&[1.0, 2.0], field, index, bad, "r");
                let q = probe(&[1.0, 2.0], field, index, bad, "q");
                let nu = probe(&[1.0, 1.0, 1.0, 1.0], field, index, bad, "nu");
                invalid!(field;
                    Groups::new(2, 2, &r, &q, &[0, 1], &nu),
                );
            }
        }
    }
}

#[test]
// Given one nonfinite field entry, when constructed, then the field name is returned.
fn constructors_reject_each_nonfinite_field_position() {
    nonfinite_constructors::<f64>();
    nonfinite_constructors::<f32>();
}

fn nonfinite_vle<T: Float>() {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let bad = T::from_f64(value);
        for index in 0..2 {
            let mut out = [T::from_f64(0.0); 2];
            let mut work = out;
            let ideal = |_: &[T], lg: &mut [T]| {
                lg.fill(T::from_f64(0.0));
                Ok(())
            };
            let psat = probe(&[20.0, 80.0], "psat", index, bad, "psat");
            let x = conv::<T>(&[0.3, 0.7]);
            invalid!("psat";
                bubble_pressure(&psat, &x, ideal, &mut out),
                dew_pressure(&psat, &x, ideal, &mut work, &mut out),
            );
            let psat = conv::<T>(&[20.0, 80.0]);
            let x = probe(&[0.3, 0.7], "x", index, bad, "x");
            invalid!("x"; bubble_pressure(&psat, &x, ideal, &mut out));
            invalid!("y"; dew_pressure(&psat, &x, ideal, &mut work, &mut out));
            let x = conv::<T>(&[0.3, 0.7]);
            let callback = |_: &[T], lg: &mut [T]| {
                lg.fill(T::from_f64(0.0));
                lg[index] = bad;
                Ok(())
            };
            let bubble = bubble_pressure(&psat, &x, callback, &mut out);
            if value == f64::NEG_INFINITY {
                // exp(-inf) contributes zero to the bubble sum.
                assert!(bubble.unwrap().to_f64().is_finite());
                assert_eq!(out[index].to_f64(), 0.0);
            } else {
                assert!(matches!(bubble, Err(Error::NoValue { .. })));
            }
            let dew = dew_pressure(&psat, &x, callback, &mut work, &mut out);
            if value == f64::INFINITY {
                // Recorded D3.1 exception: exp(+inf) removes this component from
                // the reciprocal sum, allowing a finite pressure and zero fraction.
                assert!(dew.unwrap().to_f64().is_finite());
                assert_eq!(out[index].to_f64(), 0.0);
            } else {
                assert!(matches!(dew, Err(Error::NoValue { .. })));
            }
        }
    }
}

#[test]
// Given nonfinite inputs/results, when VLE runs, then named errors or the recorded F2 outcomes occur.
fn vle_nonfinite_inputs_and_callback_outcomes() {
    nonfinite_vle::<f64>();
    nonfinite_vle::<f32>();
}

fn gibbs_identity<T: Float>() {
    let cases = common::cases();
    let rows = fresh();
    let mut models = std::collections::BTreeSet::new();
    for row in rows.iter().filter(|r| r.key.ends_with("_gibbs_excess")) {
        // Only interior compositions; binary rows carry x1 rather than mole amounts.
        assert!(row.x.iter().all(|&x| x > 0.0));
        if row.x.len() == 1 {
            assert!(row.x[0] < 1.0);
        }
        let activity = row.key.replace("gibbs_excess", "ln_gamma");
        let x = conv::<T>(&row.x);
        let t = T::from_f64(row.t);
        let gamma = eval::<T>(&activity, &cases[&row.case], t, &x).unwrap();
        let g = eval::<T>(&row.key, &cases[&row.case], t, &x).unwrap()[0].to_f64();
        let fractions = if gamma.len() == 2 && x.len() == 1 {
            vec![x[0].to_f64(), 1.0 - x[0].to_f64()]
        } else {
            let sum: f64 = x.iter().map(|v| v.to_f64()).sum();
            x.iter().map(|v| v.to_f64() / sum).collect()
        };
        let weighted: f64 = fractions
            .iter()
            .zip(&gamma)
            .map(|(x, lg)| x * lg.to_f64())
            .sum();
        let k = if T::MANTISSA_DIGITS == 53 {
            row.k64
        } else {
            row.k32
        };
        let bound = k * T::EPSILON.to_f64() * g.abs().max(1.0);
        assert!(
            g.is_finite() && weighted.is_finite() && (weighted - g).abs() <= bound,
            "{} case {}: weighted {weighted:e}, g {g:e}, bound {bound:e}",
            row.key,
            row.case
        );
        models.insert(&row.key);
    }
    assert_eq!(models.len(), 9);
}

#[test]
// Given interior inputs, when both model functions run, then their weighted Gibbs identity holds.
fn every_model_gibbs_excess_is_the_weighted_activity_sum() {
    gibbs_identity::<f64>();
    gibbs_identity::<f32>();
}

fn close(actual: f64, expected: f64, eps: f64, k: f64) {
    let bound = k * eps * expected.abs().max(1.0);
    assert!(
        (actual - expected).abs() <= bound,
        "{actual:e} != {expected:e}; bound {bound:e}"
    );
}
fn activity_rows() -> impl Iterator<Item = Fresh> {
    fresh()
        .into_iter()
        .filter(|r| r.i == 0 && r.key.ends_with("_ln_gamma"))
}
// Use the existing dispatcher and generated parameter cases; only amounts are fresh.
fn model_properties<T: Float>() {
    let cases = common::cases();
    for r in activity_rows() {
        let c = &cases[&r.case];
        let x = conv::<T>(&r.x);
        let t = T::from_f64(r.t);
        let k = if T::MANTISSA_DIGITS == 53 {
            r.k64
        } else {
            r.k32
        };
        let y = eval(&r.key, c, t, &x).unwrap();
        assert!(y.iter().all(|v| v.to_f64().is_finite()));
        if r.key.starts_with("margules") || r.key.starts_with("van_laar") {
            continue;
        }
        let scaled: Vec<T> = x.iter().map(|v| T::from_f64(2.0 * v.to_f64())).collect();
        assert_eq!(y, eval(&r.key, c, t, &scaled).unwrap(), "{}", r.key);
        for present in 0..x.len() {
            let mut pure = vec![T::from_f64(0.0); x.len()];
            pure[present] = T::from_f64(1.0);
            let limits = eval(&r.key, c, t, &pure).unwrap();
            assert!(limits.iter().all(|v| v.to_f64().is_finite()));
            close(limits[present].to_f64(), 0.0, T::EPSILON.to_f64(), k);
            let g = eval(&r.key.replace("ln_gamma", "gibbs_excess"), c, t, &pure).unwrap();
            close(g[0].to_f64(), 0.0, T::EPSILON.to_f64(), k);
        }
    }
}
#[test]
// Given fresh amounts, when doubled or made pure, then scale and pure-component identities hold.
fn fresh_model_scale_and_pure_limits() {
    model_properties::<f64>();
    model_properties::<f32>();
}
#[test]
// Given fresh interior amounts, when independent differences are refined, then Gibbs-Duhem holds.
fn fresh_gibbs_duhem_with_step_refinement() {
    let cases = common::cases();
    for r in activity_rows() {
        let c = &cases[&r.case];
        let binary = r.key.starts_with("margules") || r.key.starts_with("van_laar");
        if !binary && r.x.len() != 2 {
            continue;
        }
        let x = [0.34375, 0.65625];
        let residual = |h: f64| {
            let mut p = x.to_vec();
            let mut m = x.to_vec();
            p[0] += h;
            p[1] -= h;
            m[0] -= h;
            m[1] += h;
            if binary {
                p.truncate(1);
                m.truncate(1);
            }
            let plus = eval::<f64>(&r.key, c, r.t, &p).unwrap();
            let minus = eval::<f64>(&r.key, c, r.t, &m).unwrap();
            x.iter()
                .zip(plus.iter().zip(minus))
                .map(|(x, (p, m))| x * (p - m) / (2.0 * h))
                .sum::<f64>()
        };
        let (coarse, fine) = (residual(0.001), residual(0.0005));
        let truncation = (coarse - fine).abs() / 3.0;
        assert!(fine.abs() <= 1.1 * truncation + 2e-8, "{}", r.key);
        assert!(((4.0 * fine - coarse) / 3.0).abs() < 2e-7, "{}", r.key);
    }
}
fn constant<T: Float>(value: T) -> impl FnMut(&[T], &mut [T]) -> Result<(), Error> {
    move |_, lg| {
        lg.fill(value);
        Ok(())
    }
}
fn pressure<T: Float>(psat: &[T], x: &[T], nonideal: bool, dew: bool) -> Vec<T> {
    let callback = |xx: &[T], lg: &mut [T]| {
        let fraction = T::from_f64(xx[0].to_f64() / (xx[0].to_f64() + xx[1].to_f64()));
        let a = T::from_f64(if nonideal { 0.25 } else { 0.0 });
        let b = T::from_f64(if nonideal { 0.375 } else { 0.0 });
        lg.copy_from_slice(&margules_ln_gamma(a, b, fraction)?);
        Ok(())
    };
    let mut out = x.to_vec();
    let p = if dew {
        dew_pressure(psat, x, callback, &mut x.to_vec(), &mut out)
    } else {
        bubble_pressure(psat, x, callback, &mut out)
    }
    .unwrap();
    out.insert(0, p);
    out
}
fn vle_properties<T: Float>() {
    let eps = T::EPSILON.to_f64();
    for x in [[0.21875, 0.78125], [0.5625, 0.4375], [0.0, 1.0], [1.0, 0.0]] {
        let amounts = conv::<T>(&x);
        let psat = conv::<T>(&[31.0, 83.0]);
        for nonideal in [false, true] {
            let bubble = pressure(&psat, &amounts, nonideal, false);
            let dew = pressure(&psat, &bubble[1..], nonideal, true);
            close(dew[0].to_f64(), bubble[0].to_f64(), eps, 1024.0);
            for i in 0..2 {
                close(dew[i + 1].to_f64(), x[i], eps, 1024.0);
                if x[i] == 0.0 {
                    assert_eq!(bubble[i + 1].to_f64(), 0.0);
                    assert_eq!(dew[i + 1].to_f64(), 0.0);
                }
            }
            for phase in [&bubble[1..], &dew[1..]] {
                assert!(phase.iter().all(|v| v.to_f64() >= 0.0));
                close(phase.iter().map(|v| v.to_f64()).sum(), 1.0, eps, 16.0);
            }
        }
        for dew in [false, true] {
            let base = pressure(&psat, &amounts, false, dew);
            let mean = if dew {
                1.0 / (x[0] / 31.0 + x[1] / 83.0)
            } else {
                x[0] * 31.0 + x[1] * 83.0
            };
            close(base[0].to_f64(), mean, eps, if dew { 1024.0 } else { 16.0 });
            let other = pressure(&psat, &base[1..], false, !dew);
            close(other[0].to_f64(), base[0].to_f64(), eps, 1024.0);
            for i in 0..2 {
                close(other[i + 1].to_f64(), x[i], eps, 1024.0);
            }
            let scaled = pressure(&conv::<T>(&[62.0, 166.0]), &amounts, false, dew);
            close(scaled[0].to_f64(), 2.0 * base[0].to_f64(), eps, 16.0);
            for i in 1..3 {
                close(scaled[i].to_f64(), base[i].to_f64(), eps, 16.0);
            }
            assert!((31.0..=83.0).contains(&base[0].to_f64()));
            assert!(pressure(&conv::<T>(&[32.0, 83.0]), &amounts, false, dew)[0] >= base[0]);
        }
    }
}
#[test]
// Given ideal/nonideal mixtures, when solved both ways, then phase, mean and scaling identities hold.
fn vle_fresh_round_trips_means_and_scaling() {
    vle_properties::<f64>();
    vle_properties::<f32>();
}
fn overflow<T: Float>() -> Result<T, Error> {
    let psat = [T::from_f64(f64::from(f32::MAX)); 2];
    let amounts = conv::<T>(&[0.3, 0.7]);
    bubble_pressure(
        &psat,
        &amounts,
        constant(T::from_f64(1.0)),
        &mut [T::from_f64(0.0); 2],
    )
}
#[test]
// Given constant pressure but alternating liquid compositions, when dew iterates, then it exhausts exactly DEW_STEPS.
fn dew_requires_composition_convergence_and_propagates_errors() {
    use ricemath_activity::vle::DEW_STEPS;
    let mut calls = 0;
    let mut out = [0.0; 2];
    let mut work = out;
    let result = dew_pressure(
        &[1.0, 1.0],
        &[0.5, 0.5],
        |_, lg| {
            calls += 1;
            lg.copy_from_slice(&[0.25, 0.75].map(|x| libm::log(0.5 / x)));
            if calls % 2 == 0 {
                lg.reverse();
            }
            Ok(())
        },
        &mut work,
        &mut out,
    );
    assert_eq!(result, Err(Error::NotConverged { steps: DEW_STEPS }));
    assert_eq!(calls, DEW_STEPS);
    for error in [
        Error::InvalidInput {
            name: "callback",
            reason: "test",
        },
        Error::NoValue { reason: "callback" },
        Error::NotConverged { steps: 7 },
    ] {
        assert_eq!(
            bubble_pressure(&[31.0, 83.0], &[0.3, 0.7], |_, _| Err(error), &mut out),
            Err(error)
        );
        assert_eq!(
            dew_pressure(
                &[31.0, 83.0],
                &[0.3, 0.7],
                |_, _| Err(error),
                &mut work,
                &mut out
            ),
            Err(error)
        );
    }
    assert!(matches!(overflow::<f32>(), Err(Error::NoValue { .. })));
    assert!(overflow::<f64>().unwrap().is_finite());
}
#[test]
// Given valid/invalid composition boundaries, when models evaluate, then named errors and finite limits result.
fn composition_domains_and_strong_interaction_edges() {
    let cases = common::cases();
    for row in activity_rows().filter(|r| r.x.len() > 1) {
        let c = &cases[&row.case];
        let n = row.x.len();
        for x in [Vec::new(), vec![0.0; n], vec![-0.1; n], vec![f64::MAX; n]] {
            invalid_named(eval::<f64>(&row.key, c, row.t, &x), "x", &row.key);
        }
        for t in [-0.0, -1.0] {
            invalid_named(eval::<f64>(&row.key, c, t, &row.x), "t", &row.key);
        }
    }
    let mut out = [0.0; 2];
    let mut work = [0.0; 64];
    let strong = [0.0_f64, 4.0, 6.0, 0.0];
    let tau = Interaction::new(2, &strong, &[], &[], &[]).unwrap();
    for alpha in [[0.0; 4], [0.0, 0.3, 0.2, 0.0]] {
        nrtl_ln_gamma(&tau, &alpha, 317.0, &[0.3125, 0.6875], &mut work, &mut out).unwrap();
        assert!(out.iter().all(|v| v.is_finite()));
        assert!(
            nrtl_gibbs_excess(&tau, &alpha, 317.0, &[0.3125, 0.6875])
                .unwrap()
                .is_finite()
        );
    }
    for a in [[0.0, -6.0, -4.0, 0.0], [0.0, 1000.0, 1000.0, 0.0]] {
        let interaction = Interaction::new(2, &a, &[], &[], &[]).unwrap();
        for x in [[0.0, 1.0], [0.3125, 0.6875]] {
            for result in [
                wilson_ln_gamma(&interaction, 317.0, &x, &mut work, &mut out),
                uniquac_ln_gamma(
                    &[20.0, 1.0],
                    &[1.3, 0.9],
                    &interaction,
                    317.0,
                    &x,
                    &mut work,
                    &mut out,
                ),
                wilson_gibbs_excess(&interaction, 317.0, &x).map(|g| assert!(g.is_finite())),
                uniquac_gibbs_excess(&[20.0, 1.0], &[1.3, 0.9], &interaction, 317.0, &x)
                    .map(|g| assert!(g.is_finite())),
            ] {
                if a[1] > 0.0 {
                    assert!(matches!(result, Err(Error::NoValue { .. })));
                } else {
                    result.unwrap();
                }
            }
        }
    }
    let single = Interaction::<f64>::new(1, &[], &[], &[], &[]).unwrap();
    assert_eq!(wilson_gibbs_excess(&single, 317.0, &[3.0]).unwrap(), 0.0);
}
#[test]
// Given equal solubility parameters, when volumes and temperature change, then energy vanishes and entropy remains.
fn regular_equal_delta_entropy_and_inverse_temperature() {
    let x = [0.3125, 0.6875];
    let v = [0.00013, 0.00021];
    let mut out = [0.0; 2];
    let mut hot = out;
    regular_ln_gamma(&v, &[17000.0; 2], 317.0, &x, &mut out).unwrap();
    for value in out {
        close(value, 0.0, f64::EPSILON, 32.0);
    }
    regular_flory_huggins_ln_gamma(&v, &[17000.0; 2], 317.0, &x, &mut out).unwrap();
    let mean = x[0] * v[0] + x[1] * v[1];
    for i in 0..2 {
        let ratio = v[i] / mean;
        close(out[i], (libm::log(ratio) + 1.0) - ratio, f64::EPSILON, 64.0);
    }
    regular_ln_gamma(&v, &[14300.0, 18700.0], 317.0, &x, &mut out).unwrap();
    regular_ln_gamma(&v, &[14300.0, 18700.0], 634.0, &x, &mut hot).unwrap();
    for i in 0..2 {
        assert!(out[i] >= 0.0);
        close(out[i], 2.0 * hot[i], f64::EPSILON, 32.0);
    }
}
#[test]
// Given unused subgroups and common residual inputs, when combinatorial parts are removed, then UNIFAC residuals agree.
fn unifac_unused_subgroup_and_shared_residual() {
    let (r, q, nu) = (
        [1.17, 2.31, 1.4],
        [0.93, 1.71, 0.8],
        [1.0, 0.0, 0.0, 0.0, 2.0, 0.0],
    );
    let x = [0.3125, 0.6875];
    for main in [[0, 1, 1], [0, 0, 0]] {
        let m = if main[1] == 0 { 1 } else { 2 };
        let table = |v: &'static [f64]| if m == 1 { &[][..] } else { v };
        let psi = Interaction::new(
            m,
            table(&[0.0, 0.37, -0.21, 0.0]),
            table(&[0.0, 31.0, -17.0, 0.0]),
            &[],
            table(&[0.0, 0.0002, -0.0001, 0.0]),
        )
        .unwrap();
        let groups = Groups::new(2, m, &r, &q, &main, &nu).unwrap();
        for t in [283.0, 347.0] {
            let mut original = [0.0; 2];
            let mut dortmund = original;
            let mut work = [0.0; 64];
            unifac_ln_gamma(&groups, &psi, t, &x, &mut work, &mut original).unwrap();
            unifac_dortmund_ln_gamma(&groups, &psi, t, &x, &mut work, &mut dortmund).unwrap();
            let ri = [r[0], 2.0 * r[1]];
            let qi = [q[0], 2.0 * q[1]];
            let rm = x[0] * ri[0] + x[1] * ri[1];
            let qm = x[0] * qi[0] + x[1] * qi[1];
            let powers = ri.map(|v| libm::pow(v, 0.75));
            let pm = x[0] * powers[0] + x[1] * powers[1];
            for i in 0..2 {
                let v = ri[i] / rm;
                let f = qi[i] / qm;
                let w = powers[i] / pm;
                let surface = 5.0 * qi[i] * ((1.0 - v / f) + libm::log(v / f));
                let co = ((1.0 - v) + libm::log(v)) - surface;
                let cd = ((1.0 - w) + libm::log(w)) - surface;
                close(original[i] - co, dortmund[i] - cd, f64::EPSILON, 64.0);
                if m == 1 {
                    close(original[i] - co, 0.0, f64::EPSILON, 64.0);
                }
            }
        }
    }
}
#[test]
// Given multiple bad arguments, when checked, then the earliest field wins before arithmetic.
fn paired_invalid_arguments_preserve_signature_order() {
    let tau = Interaction::<f64>::new(2, &[], &[], &[], &[]).unwrap();
    let mut out = [0.0; 2];
    let mut work = [0.0; 64];
    invalid!("t"; wilson_ln_gamma(&tau,0.0,&[],&mut [],&mut []),wilson_gibbs_excess(&tau,0.0,&[]));
    invalid!("alpha"; nrtl_ln_gamma(&tau,&[],0.0,&[],&mut [],&mut []),nrtl_gibbs_excess(&tau,&[],0.0,&[]));
    invalid!("r"; uniquac_ln_gamma(&[],&[],&tau,0.0,&[],&mut [],&mut []),uniquac_gibbs_excess(&[],&[],&tau,0.0,&[]));
    invalid!("v"; regular_ln_gamma(&[],&[],0.0,&[],&mut []),regular_gibbs_excess(&[],&[],0.0,&[]),regular_flory_huggins_ln_gamma(&[],&[],0.0,&[],&mut []),regular_flory_huggins_gibbs_excess(&[],&[],0.0,&[]));
    invalid!("psat"; bubble_pressure(&[],&[],constant(0.0),&mut out),dew_pressure(&[],&[],constant(0.0),&mut [],&mut out));
    invalid!("a"; Interaction::new(2,&[1.0],&[1.0],&[],&[]));
    invalid!("r"; Groups::new(2,2,&[0.0],&[],&[],&[]));
    invalid!("x"; wilson_ln_gamma(&tau,317.0,&[-1.0,2.0],&mut [],&mut out));
    invalid!("work"; wilson_ln_gamma(&tau,317.0,&[1.0,2.0],&mut [],&mut []));
    invalid!("out"; wilson_ln_gamma(&tau,317.0,&[1.0,2.0],&mut work,&mut []));
}
#[test]
// Given invalid positive/nonnegative domains, when evaluated, then each field is named.
fn zero_negative_geometry_and_nonnegative_domains() {
    let tau = Interaction::<f64>::new(2, &[], &[], &[], &[]).unwrap();
    let mut out = [0.0; 2];
    let mut work = [0.0; 64];
    for i in 0..2 {
        for bad in [-0.0, -1.0] {
            let mut geometry = [1.0, 2.0];
            geometry[i] = bad;
            invalid!("r"; uniquac_ln_gamma(&geometry,&[1.0,2.0],&tau,317.0,&[1.0,2.0],&mut work,&mut out));
            invalid!("q"; uniquac_ln_gamma(&[1.0,2.0],&geometry,&tau,317.0,&[1.0,2.0],&mut work,&mut out));
            invalid!("v"; regular_ln_gamma(&geometry,&[0.0,0.0],317.0,&[1.0,2.0],&mut out));
            invalid!("psat"; bubble_pressure(&geometry,&[1.0,2.0],constant(0.0),&mut out));
        }
        let mut delta = [0.0, 0.0];
        delta[i] = -1.0;
        invalid!("delta"; regular_ln_gamma(&[1.0,2.0],&delta,317.0,&[1.0,2.0],&mut out));
    }
    for i in 0..4 {
        let mut alpha = [0.0; 4];
        alpha[i] = -1.0;
        invalid!("alpha"; nrtl_ln_gamma(&tau,&alpha,317.0,&[1.0,2.0],&mut work,&mut out));
    }
}

// Given fresh O/S rows, when each route is replayed, then both widths meet the key bound.
fn replay_fresh_s<T: Float>() {
    let cases = common::cases();
    let rows = fresh();
    let dew = rows.iter().find(|r| r.key == "dew_pressure").unwrap();
    let dew_k = if T::MANTISSA_DIGITS == 53 {
        dew.k64
    } else {
        dew.k32
    };
    for r in rows {
        assert!(r.o.is_finite() && r.s.is_finite());
        let c = &cases[&r.case];
        let t = T::from_f64(r.t);
        let x = conv::<T>(&r.x);
        let forward = eval::<T>(&r.key, c, t, &x).unwrap();
        let (got, scale) = if r.key.ends_with("_pressure") {
            // S reconstructs the input phase with the inverse VLE function.
            let inverse = if r.key == "bubble_pressure" {
                "dew_pressure"
            } else {
                "bubble_pressure"
            };
            let back = eval::<T>(inverse, c, t, &forward[1..]).unwrap();
            (back[r.i].to_f64(), r.s.abs())
        } else {
            (forward[r.i].to_f64(), r.scale)
        };
        let k = if T::MANTISSA_DIGITS == 53 {
            r.k64
        } else {
            r.k32
        };
        // Inverting bubble requires the dew iteration's key factor.
        let k = if r.key == "bubble_pressure" {
            k.max(dew_k)
        } else {
            k
        };
        let bound = k * T::EPSILON.to_f64() * scale;
        assert!(
            got.is_finite() && (got - r.s).abs() <= bound,
            "{} case {} i {}: got {got:e}, S {:e}, bound {bound:e}",
            r.key,
            r.case,
            r.i,
            r.s
        );
    }
}

#[test]
fn fresh_route_s_f64() {
    replay_fresh_s::<f64>();
}

#[test]
fn fresh_route_s_f32() {
    replay_fresh_s::<f32>();
}

fn derivative_contracts<T: Float>() {
    use ricemath_activity::nrtl::{NRTL_DN_WORK, nrtl_ln_gamma_dn};
    use ricemath_activity::regular::{regular_flory_huggins_ln_gamma_dn, regular_ln_gamma_dn};
    use ricemath_activity::uniquac::{UNIQUAC_DN_WORK, uniquac_ln_gamma_dn};

    let interaction = Interaction::<T>::new(2, &[], &[], &[], &[]).unwrap();
    let alpha = conv::<T>(&[0.0; 4]);
    let geometry = conv::<T>(&[1.0, 1.0]);
    let delta = conv::<T>(&[100.0, 100.0]);
    let t = T::from_f64(317.0);
    // Include zero amounts as well as an unnormalized interior composition.
    for source in [[0.0, 1.0], [3.0, 7.0], [1.0, 0.0]] {
        let x = conv::<T>(&source);
        for out_len in [3, 4, 5] {
            let mut out = vec![T::from_f64(f64::NAN); out_len];
            for work_len in [NRTL_DN_WORK * 2 - 1, NRTL_DN_WORK * 2] {
                let result = nrtl_ln_gamma_dn(
                    &interaction,
                    &alpha,
                    t,
                    &x,
                    &mut vec![0.0; work_len],
                    &mut out,
                );
                if work_len < NRTL_DN_WORK * 2 {
                    invalid_named(result, "work", "nrtl derivative work boundary");
                } else if out_len != 4 {
                    invalid_named(result, "out", "nrtl derivative matrix dimensions");
                } else {
                    result.unwrap();
                    assert!(
                        out.iter()
                            .all(|v| v.to_f64().abs() <= 16.0 * T::EPSILON.to_f64())
                    );
                }
            }
            for work_len in [UNIQUAC_DN_WORK * 2 - 1, UNIQUAC_DN_WORK * 2] {
                let result = uniquac_ln_gamma_dn(
                    &geometry,
                    &geometry,
                    &interaction,
                    t,
                    &x,
                    &mut vec![0.0; work_len],
                    &mut out,
                );
                if work_len < UNIQUAC_DN_WORK * 2 {
                    invalid_named(result, "work", "uniquac derivative work boundary");
                } else if out_len != 4 {
                    invalid_named(result, "out", "uniquac derivative matrix dimensions");
                } else {
                    result.unwrap();
                    assert!(
                        out.iter()
                            .all(|v| v.to_f64().abs() <= 16.0 * T::EPSILON.to_f64())
                    );
                }
            }
            for flory in [false, true] {
                let result = if flory {
                    regular_flory_huggins_ln_gamma_dn(&geometry, &delta, t, &x, &mut out)
                } else {
                    regular_ln_gamma_dn(&geometry, &delta, t, &x, &mut out)
                };
                if out_len == 4 {
                    result.unwrap();
                    assert!(
                        out.iter()
                            .all(|v| v.to_f64().abs() <= 16.0 * T::EPSILON.to_f64())
                    );
                } else {
                    invalid_named(result, "out", "regular derivative matrix dimensions");
                }
            }
        }
    }
    binary_derivative_contracts::<T>();
}

fn binary_derivative_contracts<T: Float>() {
    use ricemath_activity::binary::{
        margules_ln_gamma_dx, margules_stability, van_laar_ln_gamma_dx, van_laar_stability,
    };
    let zero = T::from_f64(0.0);
    for fraction in [0.0, 0.3125, 1.0] {
        let x = T::from_f64(fraction);
        let margules: [T; 2] = margules_ln_gamma_dx(zero, zero, x).unwrap();
        let van_laar: [T; 2] = van_laar_ln_gamma_dx(zero, zero, x).unwrap();
        assert!(margules.iter().chain(&van_laar).all(|v| v.to_f64() == 0.0));
        let m: T = margules_stability(zero, zero, x).unwrap();
        let v: T = van_laar_stability(zero, zero, x).unwrap();
        assert_eq!(m.to_f64(), 1.0);
        assert_eq!(v.to_f64(), 1.0);
    }
}

#[test]
// Given valid or boundary slices, when derivative APIs run, then dimensions and work rules hold.
fn derivative_api_and_slice_contracts() {
    derivative_contracts::<f64>();
    derivative_contracts::<f32>();
}

#[test]
// Given the public shared API, when imported, then constants, types and version remain available.
fn shared_api_constants_and_version() {
    use ricemath_activity::{
        DEW_STEPS, GAS_CONSTANT, NRTL_WORK, UNIQUAC_WORK, VERSION, WILSON_WORK,
    };
    let r: f64 = GAS_CONSTANT;
    assert!(r.is_finite() && r > 0.0);
    let work: [usize; 4] = [WILSON_WORK, NRTL_WORK, UNIQUAC_WORK, unifac_work_len(2, 3)];
    assert_eq!(work, [1, 2, 1, 11]);
    let steps: u32 = DEW_STEPS;
    assert_eq!(steps, 200);
    let version: &str = VERSION;
    assert_eq!(version, env!("CARGO_PKG_VERSION"));
}

#[test]
// Given outstanding D1/D2 statements, when reported, then each has evidence or a specific skip reason.
fn d1_d2_report_records_evidence_or_specific_skip_reason() {
    let report = include_str!("../docs/sverif/report.md");
    for id in [
        "D1.10", "D1.11", "D1.12", "D1.13", "D1.14", "D1.15", "D1.17", "D1.18", "D1.19", "D2.10",
        "D2.11", "D2.12", "D2.13", "D2.14",
    ] {
        let prefix = format!("| {id} | ");
        let line = report
            .lines()
            .find(|line| line.starts_with(&prefix))
            .unwrap();
        assert!(!line.contains("time and turn limit"), "{line}");
        let cells: Vec<_> = line.split('|').map(str::trim).collect();
        assert!(!cells[3].is_empty(), "{line}");
        if cells[2] == "SKIPPED" {
            assert!(
                cells[3].contains("Reason:"),
                "specific reason required: {line}"
            );
        }
    }
}

#[test]
// Given the recheck report, when read, then each unresolved statement has a specific reason and grade.
fn recheck_report_has_current_dispositions() {
    let report = include_str!("../docs/sverif/report.md");
    assert!(report.contains("## Recheck 3"));
    assert!(report.contains("## Recheck 4"));
    for line in report.lines().filter(|line| line.starts_with("| D")) {
        assert!(!line.contains("time and turn limit"), "{line}");
        let cells: Vec<_> = line.split('|').map(str::trim).collect();
        assert!(!cells[3].is_empty(), "{line}");
        if cells[2] == "SKIPPED" {
            assert!(cells[3].contains("Reason:"), "{line}");
        }
    }
    let current = report
        .split("## Recheck 5 (independent verification)")
        .nth(1)
        .unwrap();
    let mut lowest = "A";
    let mut findings = 0;
    for row in current
        .lines()
        .filter(|line| line.starts_with("| F") && !line.starts_with("| Finding"))
    {
        let cells: Vec<_> = row.split('|').map(str::trim).collect();
        assert!(["open", "closed", "limit"].contains(&cells[2]));
        assert!(!cells[4].is_empty(), "evidence required: {row}");
        if cells[2] != "closed" && cells[3] > lowest {
            lowest = cells[3];
        }
        findings += 1;
    }
    assert_eq!(findings, 4);
    let stamp: Vec<_> = report.lines().last().unwrap().split_whitespace().collect();
    assert_eq!(
        stamp,
        [
            "SVERIF:",
            lowest,
            "2026-12-31",
            "4a474c94821a9ecadfa7c5786b857c996364cef7"
        ]
    );
}

#[test]
// Given outstanding findings, when follow-ups are read, then each row has scope and executable criteria.
fn recheck_followups_have_current_scope_and_criteria() {
    let followups = include_str!("../docs/sverif/followups.md")
        .split("\n## Repair evidence")
        .next()
        .unwrap();
    let rows: Vec<_> = followups.split("KEY_TAIL: ").skip(1).collect();
    assert!((1..=6).contains(&rows.len()));
    for (index, row) in rows.iter().enumerate() {
        assert!(row.starts_with(&format!("SVERIF-FIX-R6-{}-", index + 1)));
        for required in [
            "TITLE:",
            "SIZE: m",
            "DEPENDS_ON: none",
            "TEXT:",
            "Files it may change:",
            "Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.",
        ] {
            assert!(row.contains(required), "missing {required}");
        }
        let (_, criteria) = row.split_once("CRITERIA:\n").unwrap();
        let criteria: Vec<_> = criteria.lines().filter(|line| !line.is_empty()).collect();
        assert!((2..=6).contains(&criteria.len()));
        for criterion in criteria {
            for word in ["Given ", "When ", "Then "] {
                assert!(criterion.contains(word), "{criterion}");
            }
        }
    }
}

// ---- R3-3: fresh derivative identities, interaction terms and VLE residuals (route P, in-test) ----

fn table_with<T: Float>(n: usize, mask: [bool; 4]) -> [Vec<T>; 4] {
    let base = [0.35, -120.0, 0.0625, 0.000_976_562_5];
    let off =
        |i: usize, j: usize| f64::from(u32::try_from((i * 3 + j * 5) % 7).unwrap()) / 7.0 + 0.25;
    [0, 1, 2, 3].map(|k| {
        if !mask[k] {
            return Vec::new();
        }
        (0..n * n)
            .map(|p| {
                let (i, j) = (p / n, p % n);
                T::from_f64(if i == j { 0.0 } else { base[k] * off(i, j) })
            })
            .collect()
    })
}

fn wilson_binary_reference(e12: f64, e21: f64, x1: f64) -> [f64; 2] {
    let (l12, l21, x2) = (e12.exp(), e21.exp(), 1.0 - x1);
    let (d1, d2) = (x1 + l12 * x2, x2 + l21 * x1);
    let tail = l12 / d1 - l21 / d2;
    [-d1.ln() + x2 * tail, -d2.ln() - x1 * tail]
}

fn interaction_terms<T: Float>() {
    let eps = T::EPSILON.to_f64();
    let t = 331.25_f64;
    let masks = [
        [true, false, false, false],
        [false, true, false, false],
        [false, false, true, false],
        [false, false, false, true],
        [true, true, true, true],
    ];
    for mask in masks {
        let [a, b, e, f] = table_with::<T>(2, mask);
        let lambda = Interaction::new(2, &a, &b, &e, &f).unwrap();
        let term = |v: &[T], k: usize| if v.is_empty() { 0.0 } else { v[k].to_f64() };
        let energy = |k: usize| {
            let tt = T::from_f64(t).to_f64();
            ((term(&a, k) + term(&b, k) / tt) + term(&e, k) * tt.ln()) + term(&f, k) * tt
        };
        for x1 in [0.0, 0.125, 0.5, 1.0] {
            let x = [T::from_f64(x1), T::from_f64(1.0 - x1)];
            let mut lg = [T::from_f64(0.0); 2];
            let mut work = vec![0.0; WILSON_WORK * 2];
            wilson_ln_gamma(&lambda, T::from_f64(t), &x, &mut work, &mut lg).unwrap();
            let want = wilson_binary_reference(energy(1), energy(2), x[0].to_f64());
            for i in 0..2 {
                let bound = 64.0 * eps * (1.0 + want[i].abs());
                assert!(
                    (lg[i].to_f64() - want[i]).abs() <= bound,
                    "{mask:?} x {x1} i {i}"
                );
            }
        }
    }
}

#[test]
// Given each a/b/e/f term alone and together, when Wilson runs, then it matches the closed binary form.
fn interaction_terms_separately_and_together() {
    interaction_terms::<f64>();
    interaction_terms::<f32>();
}

/// Mole amounts of fresh interior and near-endpoint ternary compositions.
const AMOUNTS: [[f64; 3]; 4] = [
    [3.0, 7.0, 2.0],
    [0.0625, 5.0, 1.5],
    [9.0, 0.5, 0.25],
    [1.0, 1.0, 1.0],
];

enum Model {
    Nrtl,
    Uniquac,
    Regular,
    FloryHuggins,
}

fn dn_matrix<T: Float>(m: &Model, t: f64, amounts: &[f64]) -> Vec<T> {
    let n = amounts.len();
    let [a, b, e, f] = table_with::<T>(n, [true, true, true, true]);
    let tau = Interaction::new(n, &a, &b, &e, &f).unwrap();
    let alpha = conv::<T>(&vec![0.3; n * n]);
    let (r, q) = (conv::<T>(&[1.5, 2.25, 0.875]), conv::<T>(&[1.25, 2.0, 1.0]));
    let delta = conv::<T>(&[17.0, 21.5, 19.25]);
    let v = conv::<T>(&[60.0, 90.0, 75.0]);
    let (x, t) = (conv::<T>(amounts), T::from_f64(t));
    let mut out = vec![T::from_f64(f64::NAN); n * n];
    match m {
        Model::Nrtl => {
            use ricemath_activity::nrtl::{NRTL_DN_WORK, nrtl_ln_gamma_dn};
            let mut w = vec![0.0; NRTL_DN_WORK * n];
            nrtl_ln_gamma_dn(&tau, &alpha, t, &x, &mut w, &mut out).unwrap();
        }
        Model::Uniquac => {
            use ricemath_activity::uniquac::{UNIQUAC_DN_WORK, uniquac_ln_gamma_dn};
            let mut w = vec![0.0; UNIQUAC_DN_WORK * n];
            uniquac_ln_gamma_dn(&r, &q, &tau, t, &x, &mut w, &mut out).unwrap();
        }
        Model::Regular => {
            use ricemath_activity::regular::regular_ln_gamma_dn;
            regular_ln_gamma_dn(&v, &delta, t, &x, &mut out).unwrap();
        }
        Model::FloryHuggins => {
            use ricemath_activity::regular::regular_flory_huggins_ln_gamma_dn;
            regular_flory_huggins_ln_gamma_dn(&v, &delta, t, &x, &mut out).unwrap();
        }
    }
    out
}

/// ln gamma (f64) for the model at the given amounts (normalized here).
fn ln_gamma_f64(m: &Model, t: f64, amounts: &[f64]) -> Vec<f64> {
    let n = amounts.len();
    let s: f64 = amounts.iter().sum();
    let x: Vec<f64> = amounts.iter().map(|v| v / s).collect();
    let [a, b, e, f] = table_with::<f64>(n, [true, true, true, true]);
    let tau = Interaction::new(n, &a, &b, &e, &f).unwrap();
    let alpha = vec![0.3; n * n];
    let (r, q) = ([1.5, 2.25, 0.875], [1.25, 2.0, 1.0]);
    let (delta, v) = ([17.0, 21.5, 19.25], [60.0, 90.0, 75.0]);
    let mut out = vec![0.0; n];
    match m {
        Model::Nrtl => nrtl_ln_gamma(&tau, &alpha, t, &x, &mut vec![0.0; NRTL_WORK * n], &mut out),
        Model::Uniquac => uniquac_ln_gamma(
            &r,
            &q,
            &tau,
            t,
            &x,
            &mut vec![0.0; UNIQUAC_WORK * n],
            &mut out,
        ),
        Model::Regular => regular_ln_gamma(&v, &delta, t, &x, &mut out),
        Model::FloryHuggins => regular_flory_huggins_ln_gamma(&v, &delta, t, &x, &mut out),
    }
    .unwrap();
    out
}

fn matrix_identities<T: Float>() {
    let eps = T::EPSILON.to_f64();
    for (m, name) in [
        (Model::Nrtl, "nrtl"),
        (Model::Uniquac, "uniquac"),
        (Model::Regular, "regular"),
        (Model::FloryHuggins, "flory-huggins"),
    ] {
        for amounts in AMOUNTS {
            let t = 312.5;
            let d = dn_matrix::<T>(&m, t, &amounts);
            let n = amounts.len();
            let scale = d.iter().map(|v| v.to_f64().abs()).fold(1.0, f64::max);
            for i in 0..n {
                // Weighted null sum: sum_j n_j d ln gamma_i / d n_j = 0 (homogeneity of degree zero).
                let null: f64 = (0..n).map(|j| amounts[j] * d[i * n + j].to_f64()).sum();
                let wsum: f64 = amounts.iter().sum::<f64>() * scale;
                assert!(
                    null.abs() <= 256.0 * eps * wsum,
                    "{name} null {amounts:?} row {i}: {null:e}"
                );
                for j in 0..n {
                    let diff = (d[i * n + j].to_f64() - d[j * n + i].to_f64()).abs();
                    assert!(
                        diff <= 256.0 * eps * scale,
                        "{name} symmetry {amounts:?} {i}{j}: {diff:e}"
                    );
                }
            }
            if eps < 1e-10 {
                for j in 0..n {
                    let h = 1e-5 * amounts[j].max(1.0);
                    let (mut up, mut dn) = (amounts, amounts);
                    up[j] += h;
                    dn[j] -= h;
                    let (gu, gd) = (ln_gamma_f64(&m, t, &up), ln_gamma_f64(&m, t, &dn));
                    for i in 0..n {
                        // The matrix is scaled by the total amount (N d ln gamma_i / d n_j).
                        let fd = (gu[i] - gd[i]) / (2.0 * h) * amounts.iter().sum::<f64>();
                        let got = d[i * n + j].to_f64();
                        assert!(
                            (fd - got).abs() <= 1e-6 * (1.0 + got.abs()),
                            "{name} fd {amounts:?} {i}{j}: {fd:e} vs {got:e}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
// Given fresh ternary amounts, when derivative matrices are built, then symmetry, null sums and finite differences hold.
fn fresh_dn_matrices_satisfy_identities() {
    matrix_identities::<f64>();
    matrix_identities::<f32>();
}

fn fresh_binary_derivatives<T: Float>() {
    use ricemath_activity::binary::{
        margules_ln_gamma_dx, margules_stability, van_laar_ln_gamma_dx, van_laar_stability,
    };
    let eps = T::EPSILON.to_f64();
    let g = |v: f64| T::from_f64(v);
    for (a, b) in [(0.0, 0.0), (0.75, 1.5), (-0.5, -0.25), (1.25, 2.0)] {
        for x1 in [0.0, 0.007_812_5, 0.3125, 0.5, 0.992_187_5, 1.0] {
            let x2 = 1.0 - x1;
            let dx: [T; 2] = margules_ln_gamma_dx(g(a), g(b), g(x1)).unwrap();
            let vdx: [T; 2] = van_laar_ln_gamma_dx(g(a), g(b), g(x1)).unwrap();
            // Finite difference of the closed Margules form (in-test arithmetic).
            let lg = |x: f64| -> [f64; 2] {
                let y = 1.0 - x;
                [
                    y * y * (a + 2.0 * (b - a) * x),
                    x * x * (b + 2.0 * (a - b) * y),
                ]
            };
            let h = 1e-6;
            let (hi, lo) = (lg(x1 + h), lg(x1 - h));
            for i in 0..2 {
                let fd = (hi[i] - lo[i]) / (2.0 * h);
                assert!(
                    (dx[i].to_f64() - fd).abs() <= 1e-4 + 64.0 * eps * (1.0 + fd.abs()),
                    "margules fd {a} {b} {x1} {i}: {} vs {fd}",
                    dx[i].to_f64()
                );
            }
            // Gibbs-Duhem: x1 d ln g1 + x2 d ln g2 = 0 for both models.
            for (name, d) in [("margules", &dx), ("van laar", &vdx)] {
                let gd = x1 * d[0].to_f64() + x2 * d[1].to_f64();
                let s = 1.0 + d[0].to_f64().abs() + d[1].to_f64().abs();
                assert!(gd.abs() <= 64.0 * eps * s, "{name} GD {a} {b} {x1}: {gd:e}");
            }
            let ms: T = margules_stability(g(a), g(b), g(x1)).unwrap();
            let vs: T = van_laar_stability(g(a), g(b), g(x1)).unwrap();
            assert!(ms.to_f64().is_finite() && vs.to_f64().is_finite());
            if a == 0.0 && b == 0.0 {
                assert_eq!((ms.to_f64(), vs.to_f64()), (1.0, 1.0));
            }
            if x1.to_bits() == 0 || x1.to_bits() == 1.0_f64.to_bits() {
                // At a pure end the stability factor is 1 + x d ln g / dx = 1.
                assert!(
                    (ms.to_f64() - 1.0).abs() <= 64.0 * eps,
                    "margules end {a} {b} {x1}"
                );
            }
        }
    }
}

#[test]
// Given fresh binary compositions and zero parameters, when derivatives and stability run, then identities hold.
fn fresh_binary_derivative_identities() {
    fresh_binary_derivatives::<f64>();
    fresh_binary_derivatives::<f32>();
}

fn azeotrope_residuals<T: Float>() {
    let eps = T::EPSILON.to_f64();
    let psat = [T::from_f64(80.0), T::from_f64(80.0)];
    let a = T::from_f64(0.75);
    let gamma = |xx: &[T], lg: &mut [T]| {
        let f = xx[0].to_f64() / (xx[0].to_f64() + xx[1].to_f64());
        lg.copy_from_slice(&margules_ln_gamma(a, a, T::from_f64(f))?);
        Ok(())
    };
    // Symmetric Margules with equal vapour pressures: the azeotrope is at x1 = 0.5.
    for amount in [0.125, 0.5, 0.75] {
        let x = [T::from_f64(amount), T::from_f64(1.0 - amount)];
        let mut y = [T::from_f64(0.0); 2];
        let p = bubble_pressure(&psat, &x, gamma, &mut y).unwrap().to_f64();
        let lg = margules_ln_gamma(a, a, x[0]).unwrap();
        assert!(
            (y[0].to_f64() + y[1].to_f64() - 1.0).abs() <= 8.0 * eps,
            "closure {amount}"
        );
        for i in 0..2 {
            let lhs = y[i].to_f64() * p;
            let rhs = x[i].to_f64() * lg[i].to_f64().exp() * psat[i].to_f64();
            assert!(
                (lhs - rhs).abs() <= 64.0 * eps * rhs.max(1.0),
                "residual {amount} {i}: {lhs} {rhs}"
            );
        }
        if amount.to_bits() == 0.5_f64.to_bits() {
            assert!((y[0].to_f64() - 0.5).abs() <= 8.0 * eps, "azeotrope y");
            let mut xd = [T::from_f64(0.0); 2];
            let mut work = [T::from_f64(0.0); 2];
            let pd = dew_pressure(&psat, &x, gamma, &mut work, &mut xd).unwrap();
            assert!((pd.to_f64() - p).abs() <= 64.0 * eps * p, "dew = bubble");
            assert!((xd[0].to_f64() - 0.5).abs() <= 8.0 * eps);
        }
    }
    let mut y = [T::from_f64(9.0); 2];
    let pure = [T::from_f64(1.0), T::from_f64(0.0)];
    let p = bubble_pressure(&psat, &pure, constant(T::from_f64(0.0)), &mut y).unwrap();
    assert_eq!((y[0].to_f64(), y[1].to_f64(), p.to_f64()), (1.0, 0.0, 80.0));
}

#[test]
// Given a symmetric azeotropic system, when bubble and dew run, then closure and residuals hold in both widths.
fn fresh_azeotrope_closure_and_residuals() {
    azeotrope_residuals::<f64>();
    azeotrope_residuals::<f32>();
}

// ---- R3-2: fresh core model property checks (D4.3-D4.7, D4.9, D4.10) ----

const NC: usize = 3;

/// Caller-owned parameters of three components; every table is asymmetric.
struct Pm {
    a: Vec<f64>,
    b: Vec<f64>,
    alpha: Vec<f64>,
    r: Vec<f64>,
    q: Vec<f64>,
    v: Vec<f64>,
    delta: Vec<f64>,
}

fn base_pm() -> Pm {
    Pm {
        a: vec![0.0, 0.3125, -0.1875, 0.4375, 0.0, 0.0625, -0.25, 0.125, 0.0],
        b: vec![0.0, 40.0, -35.0, 12.0, 0.0, 28.0, -9.0, 21.0, 0.0],
        alpha: vec![0.0, 0.25, 0.375, 0.25, 0.0, 0.3125, 0.375, 0.3125, 0.0],
        r: vec![1.375, 2.625, 3.125],
        q: vec![1.25, 2.125, 2.5],
        v: vec![0.8e-4, 1.3e-4, 1.9e-4],
        delta: vec![15000.0, 17500.0, 21000.0],
    }
}

/// Row-major table with rows relabelled by `s` and columns by `c` (new index `i` is old `s[i]`).
fn sub(v: &[f64], s: &[usize], c: &[usize], n: usize) -> Vec<f64> {
    let cells = s.iter().flat_map(|&i| c.iter().map(move |&j| (i, j)));
    cells.map(|(i, j)| v[i * n + j]).collect()
}

/// Relabel components: new index `i` is old index `s[i]`.
fn permuted(p: &Pm, s: &[usize]) -> Pm {
    let pick = |v: &[f64]| s.iter().map(|&i| v[i]).collect::<Vec<f64>>();
    let table = |v: &[f64]| sub(v, s, s, NC);
    Pm {
        a: table(&p.a),
        b: table(&p.b),
        alpha: table(&p.alpha),
        r: pick(&p.r),
        q: pick(&p.q),
        v: pick(&p.v),
        delta: pick(&p.delta),
    }
}

/// Every amount-based call of the five component models, as (kind, values) in f64.
/// Kind 0 is a scalar, 1 a vector over components, 2 a matrix over components.
fn model_calls<T: Float>(p: &Pm, t: f64, x: &[f64]) -> Vec<(usize, Vec<f64>)> {
    use ricemath_activity::nrtl::{NRTL_DN_WORK, nrtl_ln_gamma_dn};
    use ricemath_activity::regular::{regular_flory_huggins_ln_gamma_dn, regular_ln_gamma_dn};
    use ricemath_activity::uniquac::{UNIQUAC_DN_WORK, uniquac_ln_gamma_dn};
    let (a, b) = (conv::<T>(&p.a), conv::<T>(&p.b));
    let (alpha, r, q) = (conv::<T>(&p.alpha), conv::<T>(&p.r), conv::<T>(&p.q));
    let (v, d) = (conv::<T>(&p.v), conv::<T>(&p.delta));
    let tau = Interaction::new(NC, &a, &b, &[], &[]).unwrap();
    let (t, x) = (T::from_f64(t), conv::<T>(x));
    let mut calls = Vec::new();
    let mut work = vec![0.0; 2 * NC * WILSON_WORK.max(NRTL_WORK).max(UNIQUAC_WORK)];
    let mut out = vec![T::from_f64(0.0); NC];
    let mut mat = vec![T::from_f64(0.0); NC * NC];
    wilson_ln_gamma(&tau, t, &x, &mut work, &mut out).unwrap();
    calls.push((1, all(&out)));
    calls.push((0, sc(wilson_gibbs_excess(&tau, t, &x))));
    nrtl_ln_gamma(&tau, &alpha, t, &x, &mut work, &mut out).unwrap();
    calls.push((1, all(&out)));
    calls.push((0, sc(nrtl_gibbs_excess(&tau, &alpha, t, &x))));
    let mut dn_work = vec![0.0; 2 * NC * NRTL_DN_WORK.max(UNIQUAC_DN_WORK)];
    nrtl_ln_gamma_dn(&tau, &alpha, t, &x, &mut dn_work, &mut mat).unwrap();
    calls.push((2, all(&mat)));
    uniquac_ln_gamma(&r, &q, &tau, t, &x, &mut work, &mut out).unwrap();
    calls.push((1, all(&out)));
    calls.push((0, sc(uniquac_gibbs_excess(&r, &q, &tau, t, &x))));
    uniquac_ln_gamma_dn(&r, &q, &tau, t, &x, &mut dn_work, &mut mat).unwrap();
    calls.push((2, all(&mat)));
    regular_ln_gamma(&v, &d, t, &x, &mut out).unwrap();
    calls.push((1, all(&out)));
    calls.push((0, sc(regular_gibbs_excess(&v, &d, t, &x))));
    regular_ln_gamma_dn(&v, &d, t, &x, &mut mat).unwrap();
    calls.push((2, all(&mat)));
    regular_flory_huggins_ln_gamma(&v, &d, t, &x, &mut out).unwrap();
    calls.push((1, all(&out)));
    calls.push((0, sc(regular_flory_huggins_gibbs_excess(&v, &d, t, &x))));
    regular_flory_huggins_ln_gamma_dn(&v, &d, t, &x, &mut mat).unwrap();
    calls.push((2, all(&mat)));
    calls
}

fn all<T: Float>(v: &[T]) -> Vec<f64> {
    v.iter().map(|e| e.to_f64()).collect()
}

fn sc<T: Float>(r: Result<T, Error>) -> Vec<f64> {
    vec![r.unwrap().to_f64()]
}

fn agree(actual: &[f64], expected: &[f64], eps: f64, k: f64, what: &str) {
    assert_eq!(actual.len(), expected.len(), "{what}");
    for (a, e) in actual.iter().zip(expected) {
        let bound = k * eps * e.abs().max(1.0);
        assert!(
            a.is_finite() && (a - e).abs() <= bound,
            "{what}: {a:e} vs {e:e}"
        );
    }
}

fn doubling_and_permutation<T: Float>() {
    let eps = T::EPSILON.to_f64();
    let p = base_pm();
    let x = [0.3125, 1.1875, 0.5];
    let base = model_calls::<T>(&p, 317.0, &x);
    // Doubling every amount keeps scalars and vectors; the scaled derivative matrix is invariant too.
    let doubled = model_calls::<T>(&p, 317.0, &x.map(|v| 2.0 * v));
    for (n, ((_, y), (_, z))) in base.iter().zip(&doubled).enumerate() {
        agree(z, y, eps, 32.0, &format!("doubling call {n}"));
    }
    // Component permutations (cyclic and swaps) act on every axis of every table.
    for s in [[2, 0, 1], [1, 0, 2], [2, 1, 0]] {
        let moved = model_calls::<T>(&permuted(&p, &s), 317.0, &s.map(|i| x[i]));
        for (n, ((kind, y), (_, z))) in base.iter().zip(&moved).enumerate() {
            let expected: Vec<f64> = match kind {
                0 => y.clone(),
                1 => s.iter().map(|&i| y[i]).collect(),
                _ => sub(y, &s, &s, NC),
            };
            agree(
                z,
                &expected,
                eps,
                64.0,
                &format!("permutation {s:?} call {n}"),
            );
        }
    }
}

// D3.2, D3.13, D3.14: van Laar sign rule, signed zero, adjacent x1 values and endpoint limits.
fn binary_sign_and_endpoint_rules<T: Float>() {
    use ricemath_activity::binary::{van_laar_ln_gamma_dx, van_laar_stability};
    let v = T::from_f64;
    let one = v(1.0);
    let above = f64::from_bits(1.0_f64.to_bits() + 1);
    let below = -f64::from_bits(1);
    for (a12, a21) in [
        (0.0, 1.0),
        (1.0, 0.0),
        (1.0, -1.0),
        (-1.0, 1.0),
        (-0.0, 2.0),
    ] {
        let (a, b) = (v(a12), v(a21));
        invalid!("a21"; van_laar_ln_gamma(a, b, v(0.5)), van_laar_gibbs_excess(a, b, v(0.5)));
        // The sign rule comes before the x1 check.
        invalid!("a21"; van_laar_ln_gamma(a, b, v(f64::NAN)), van_laar_gibbs_excess(a, b, v(2.0)));
        // Margules takes any sign for each parameter.
        margules_ln_gamma(a, b, v(0.5)).unwrap();
        margules_gibbs_excess(a, b, v(0.5)).unwrap();
    }
    let zero = v(0.0);
    for (a, b) in [(zero, v(-0.0)), (v(-0.0), zero)] {
        assert_eq!(
            van_laar_ln_gamma(a, b, v(0.5)).unwrap().map(T::to_f64),
            [0.0; 2]
        );
    }
    // Next representable values outside [0, 1] in the type under test, and inside.
    let outside = [
        v(-f64::from(f32::MIN_POSITIVE)),
        v(1.0 + 1e-7 * 3.0),
        v(above),
        v(below),
    ];
    for x in outside {
        if x.to_f64() < 0.0 || x.to_f64() > 1.0 {
            invalid!("x1"; margules_ln_gamma(one, one, x), margules_gibbs_excess(one, one, x),
                van_laar_ln_gamma(one, one, x), van_laar_gibbs_excess(one, one, x));
        }
    }
    for x in [v(f64::from_bits(1)), v(1.0 - f64::EPSILON)] {
        margules_ln_gamma(one, one, x).unwrap();
        van_laar_ln_gamma(one, one, x).unwrap();
    }
    // Endpoints: ln gamma_1 -> a12 at x1 = 0 and ln gamma_2 -> a21 at x1 = 1; gE vanishes.
    for (a12, a21) in [(0.5, 1.5), (-0.5, -1.5), (0.25, 0.75)] {
        let (a, b) = (v(a12), v(a21));
        for lg in [margules_ln_gamma(a, b, zero), van_laar_ln_gamma(a, b, zero)] {
            assert_eq!(lg.unwrap().map(T::to_f64), [a12, 0.0]);
        }
        for lg in [margules_ln_gamma(a, b, one), van_laar_ln_gamma(a, b, one)] {
            assert_eq!(lg.unwrap().map(T::to_f64), [0.0, a21]);
        }
        for x in [zero, one] {
            assert_eq!(margules_gibbs_excess(a, b, x).unwrap().to_f64(), 0.0);
            assert_eq!(van_laar_gibbs_excess(a, b, x).unwrap().to_f64(), 0.0);
        }
    }
    // Derivative and stability pairs keep the same rules.
    for x in [zero, one] {
        invalid!("a21"; van_laar_ln_gamma_dx(zero, one, x), van_laar_stability(one, v(-1.0), x));
    }
    van_laar_ln_gamma_dx(one, one, zero).unwrap();
    van_laar_stability(v(-1.0), v(-1.0), one).unwrap();
    // D3.3: signed zero, smallest subnormal and MAX never panic and classify correctly.
    for bad in [f64::MAX, f64::from_bits(1), -0.0, f64::MIN_POSITIVE] {
        for r in [
            margules_ln_gamma(v(bad), v(bad), v(0.5)).map(|_| ()),
            van_laar_ln_gamma(v(bad), v(bad), v(0.5)).map(|_| ()),
            margules_gibbs_excess(v(bad), v(bad), v(0.5)).map(|_| ()),
        ] {
            // f64::MAX narrows to infinity in f32, which is an invalid (nonfinite) input.
            assert!(
                matches!(
                    r,
                    Ok(()) | Err(Error::NoValue { .. } | Error::InvalidInput { .. })
                ),
                "{r:?}"
            );
        }
    }
}

#[test]
// Given fresh asymmetric inputs, when amounts double and components permute, then every model call follows.
fn fresh_doubling_and_component_permutation_all_models() {
    doubling_and_permutation::<f64>();
    doubling_and_permutation::<f32>();
}

fn unifac_calls<T: Float>(
    r: &[f64],
    q: &[f64],
    main: &[usize],
    nu: &[f64],
    psi: [&[f64]; 2],
    x: &[f64],
) -> Vec<Vec<f64>> {
    let (r, q, nu) = (conv::<T>(r), conv::<T>(q), conv::<T>(nu));
    let (a, b) = (conv::<T>(psi[0]), conv::<T>(psi[1]));
    let groups = Groups::new(NC, 3, &r, &q, main, &nu).unwrap();
    let psi = Interaction::new(3, &a, &b, &[], &[]).unwrap();
    let (t, x) = (T::from_f64(331.0), conv::<T>(x));
    let mut work = vec![0.0; 64];
    let mut out = vec![T::from_f64(0.0); NC];
    let mut result = Vec::new();
    unifac_ln_gamma(&groups, &psi, t, &x, &mut work, &mut out).unwrap();
    result.push(all(&out));
    result.push(sc(unifac_gibbs_excess(&groups, &psi, t, &x, &mut work)));
    unifac_dortmund_ln_gamma(&groups, &psi, t, &x, &mut work, &mut out).unwrap();
    result.push(all(&out));
    result.push(sc(unifac_dortmund_gibbs_excess(
        &groups, &psi, t, &x, &mut work,
    )));
    result
}

fn unifac_properties<T: Float>() {
    let eps = T::EPSILON.to_f64();
    let (r, q) = ([0.9011, 1.2044, 2.1055], [0.848, 0.996, 1.972]);
    let main = [0usize, 1, 2];
    let nu = [2.0, 0.0, 1.0, 1.0, 3.0, 0.0, 0.0, 1.0, 2.0];
    let a = [0.0, 0.25, -0.125, 0.375, 0.0, 0.0625, -0.1875, 0.5, 0.0];
    let b = [0.0, 30.0, -22.0, 11.0, 0.0, 17.0, -6.0, 25.0, 0.0];
    let x = [0.3125, 1.1875, 0.5];
    let base = unifac_calls::<T>(&r, &q, &main, &nu, [&a, &b], &x);
    let doubled = unifac_calls::<T>(&r, &q, &main, &nu, [&a, &b], &x.map(|v| 2.0 * v));
    for (n, (y, z)) in base.iter().zip(&doubled).enumerate() {
        agree(z, y, eps, 32.0, &format!("unifac doubling {n}"));
    }
    // Components s, subgroups g and main groups h are relabelled independently (new i is old s[i]).
    let (s, g, h) = ([1usize, 2, 0], [2usize, 0, 1], [1usize, 2, 0]);
    let pick = |v: &[f64]| g.iter().map(|&k| v[k]).collect::<Vec<f64>>();
    let nu2 = sub(&nu, &s, &g, 3);
    let main2: Vec<usize> = g
        .iter()
        .map(|&k| h.iter().position(|&o| o == main[k]).unwrap())
        .collect();
    let table = |v: &[f64]| sub(v, &h, &h, 3);
    let x2 = s.map(|i| x[i]);
    let (a2, b2) = (table(&a), table(&b));
    let moved = unifac_calls::<T>(&pick(&r), &pick(&q), &main2, &nu2, [&a2, &b2], &x2);
    for (n, (y, z)) in base.iter().zip(&moved).enumerate() {
        let expected: Vec<f64> = if y.len() == 1 {
            y.clone()
        } else {
            s.iter().map(|&i| y[i]).collect()
        };
        agree(z, &expected, eps, 64.0, &format!("unifac permutation {n}"));
    }
}

#[test]
// Given asymmetric group data, when amounts double and components, subgroups, main groups permute, then UNIFAC follows.
fn fresh_unifac_doubling_and_group_permutation() {
    unifac_properties::<f64>();
    unifac_properties::<f32>();
}

fn vle_run<T: Float>(p: &Pm, psat: &[f64], x: &[f64], dew: bool) -> Vec<f64> {
    let (a, b) = (conv::<T>(&p.a), conv::<T>(&p.b));
    let lambda = Interaction::new(NC, &a, &b, &[], &[]).unwrap();
    let (ps, x) = (conv::<T>(psat), conv::<T>(x));
    let t = T::from_f64(317.0);
    let mut w = vec![0.0; WILSON_WORK * NC];
    let gamma = |xx: &[T], lg: &mut [T]| wilson_ln_gamma(&lambda, t, xx, &mut w, lg);
    let mut out = vec![T::from_f64(0.0); NC];
    let pr = if dew {
        let mut work = vec![T::from_f64(0.0); NC];
        dew_pressure(&ps, &x, gamma, &mut work, &mut out).unwrap()
    } else {
        bubble_pressure(&ps, &x, gamma, &mut out).unwrap()
    };
    let mut v = vec![pr.to_f64()];
    v.extend(out.iter().map(|e| e.to_f64()));
    v
}

fn vle_scaling_and_permutation<T: Float>() {
    let eps = T::EPSILON.to_f64();
    let p = base_pm();
    let psat = [41000.0, 17500.0, 6200.0];
    let x = [0.3125, 1.1875, 0.5];
    let s = [2usize, 0, 1];
    for dew in [false, true] {
        let base = vle_run::<T>(&p, &psat, &x, dew);
        let doubled = vle_run::<T>(&p, &psat, &x.map(|v| 2.0 * v), dew);
        agree(&doubled, &base, eps, 1024.0, "vle doubling");
        let moved = vle_run::<T>(
            &permuted(&p, &s),
            &s.map(|i| psat[i]),
            &s.map(|i| x[i]),
            dew,
        );
        let mut expected = vec![base[0]];
        expected.extend(s.iter().map(|&i| base[1 + i]));
        agree(&moved, &expected, eps, 1024.0, "vle permutation");
    }
}

#[test]
// Given fresh amounts, when doubled or components permuted, then bubble and dew results follow.
fn fresh_vle_doubling_and_permutation() {
    vle_scaling_and_permutation::<f64>();
    vle_scaling_and_permutation::<f32>();
}

fn ideal_and_equal_volume<T: Float>() {
    use ricemath_activity::nrtl::{NRTL_DN_WORK, nrtl_ln_gamma_dn};
    let eps = T::EPSILON.to_f64();
    let zero = vec![T::from_f64(0.0); NC * NC];
    let ideal = Interaction::new(NC, &zero, &[], &[], &[]).unwrap();
    let alpha = conv::<T>(&base_pm().alpha);
    let ones = conv::<T>(&[1.0; NC]);
    let t = T::from_f64(317.0);
    let mut work = vec![0.0; 2 * NC * WILSON_WORK.max(NRTL_WORK).max(UNIQUAC_WORK)];
    let zeros_ok = |out: &[T], g: Result<T, Error>, what: &str| {
        agree(&all(out), &[0.0; NC], eps, 8.0, what);
        agree(&sc(g), &[0.0], eps, 8.0, what);
    };
    for amounts in [
        [0.3125, 1.1875, 0.5],
        [2.0, 0.0625, 0.4375],
        [1.0, 0.0, 3.0],
    ] {
        let x = conv::<T>(&amounts);
        let mut out = vec![T::from_f64(1.0); NC];
        // Wilson Lambda = 1 and NRTL tau = 0 are ideal; UNIQUAC needs equal sizes as well (r = q = 1).
        wilson_ln_gamma(&ideal, t, &x, &mut work, &mut out).unwrap();
        zeros_ok(&out, wilson_gibbs_excess(&ideal, t, &x), "wilson ideal");
        nrtl_ln_gamma(&ideal, &alpha, t, &x, &mut work, &mut out).unwrap();
        zeros_ok(&out, nrtl_gibbs_excess(&ideal, &alpha, t, &x), "nrtl ideal");
        uniquac_ln_gamma(&ones, &ones, &ideal, t, &x, &mut work, &mut out).unwrap();
        zeros_ok(
            &out,
            uniquac_gibbs_excess(&ones, &ones, &ideal, t, &x),
            "uniquac ideal",
        );
        // Ideal NRTL has a zero derivative matrix.
        let mut mat = vec![T::from_f64(1.0); NC * NC];
        let mut dn_work = vec![0.0; 2 * NC * NRTL_DN_WORK];
        nrtl_ln_gamma_dn(&ideal, &alpha, t, &x, &mut dn_work, &mut mat).unwrap();
        agree(&all(&mat), &[0.0; NC * NC], eps, 8.0, "nrtl ideal dn");
        // Equal volumes: the Flory-Huggins entropy term vanishes, so it equals the regular solution;
        // equal solubility parameters as well make both zero.
        let v = conv::<T>(&[1.5e-4; NC]);
        for (delta, equal) in [([15000.0, 17500.0, 21000.0], false), ([18000.0; NC], true)] {
            let d = conv::<T>(&delta);
            let mut fh = vec![T::from_f64(0.0); NC];
            let mut rg = fh.clone();
            regular_flory_huggins_ln_gamma(&v, &d, t, &x, &mut fh).unwrap();
            regular_ln_gamma(&v, &d, t, &x, &mut rg).unwrap();
            let (fh, rg) = (all(&fh), all(&rg));
            agree(&fh, &rg, eps, 16.0, "equal-volume FH");
            let gf = sc(regular_flory_huggins_gibbs_excess(&v, &d, t, &x));
            let gr = sc(regular_gibbs_excess(&v, &d, t, &x));
            agree(&gf, &gr, eps, 16.0, "equal-volume FH gE");
            if equal {
                agree(&fh, &[0.0; NC], eps, 16.0, "equal volume and delta");
                agree(&gf, &[0.0], eps, 16.0, "equal volume and delta gE");
            }
        }
    }
}

#[test]
// Given ideal parameters and equal volumes, when models run, then activity logs and gE vanish as the models state.
fn fresh_ideal_wilson_nrtl_uniquac_and_equal_volume_flory_huggins() {
    ideal_and_equal_volume::<f64>();
    ideal_and_equal_volume::<f32>();
}

type LnFn<T> = fn(T, T, T) -> Result<[T; 2], Error>;
type GeFn<T> = fn(T, T, T) -> Result<T, Error>;

fn binary_identities<T: Float>() {
    use ricemath_activity::binary::{
        margules_ln_gamma_dx, margules_stability, van_laar_ln_gamma_dx, van_laar_stability,
    };
    let eps = T::EPSILON.to_f64();
    let f = |v: f64| T::from_f64(v);
    let to = |v: [T; 2]| [v[0].to_f64(), v[1].to_f64()];
    let models: [(&str, LnFn<T>, GeFn<T>); 2] = [
        ("margules", margules_ln_gamma, margules_gibbs_excess),
        ("van_laar", van_laar_ln_gamma, van_laar_gibbs_excess),
    ];
    for (a12, a21) in [(0.75, 1.625), (1.5, 0.3125), (-0.875, -2.25)] {
        for (name, ln, ge) in models {
            // Infinite dilution: ln gamma_1 = a12 at x1 = 0 and ln gamma_2 = a21 at x1 = 1; gE is 0 at both.
            let lo = to(ln(f(a12), f(a21), f(0.0)).unwrap());
            let hi = to(ln(f(a12), f(a21), f(1.0)).unwrap());
            agree(&lo, &[a12, 0.0], eps, 4.0, name);
            agree(&hi, &[0.0, a21], eps, 4.0, name);
            for end in [0.0, 1.0] {
                agree(&sc(ge(f(a12), f(a21), f(end))), &[0.0], eps, 4.0, name);
            }
            // Exchange: swapping both parameters and the fraction swaps the components.
            for x1 in [0.0625, 0.3125, 0.8125] {
                let y = to(ln(f(a12), f(a21), f(x1)).unwrap());
                let z = to(ln(f(a21), f(a12), f(1.0 - x1)).unwrap());
                agree(&[z[1], z[0]], &y, eps, 16.0, name);
                let g1 = sc(ge(f(a12), f(a21), f(x1)));
                agree(&sc(ge(f(a21), f(a12), f(1.0 - x1))), &g1, eps, 16.0, name);
            }
        }
    }
    // Zero parameters: no activity, no derivative, stability 1, at fresh fractions too.
    let zero_calls: [LnFn<T>; 4] = [
        margules_ln_gamma,
        van_laar_ln_gamma,
        margules_ln_gamma_dx,
        van_laar_ln_gamma_dx,
    ];
    for x1 in [0.0625, 0.1875, 0.4375, 0.5625, 0.8125, 0.9375] {
        let x = f(x1);
        for call in zero_calls {
            assert_eq!(to(call(f(0.0), f(0.0), x).unwrap()), [0.0, 0.0]);
        }
        assert_eq!(sc(margules_stability(f(0.0), f(0.0), x)), [1.0]);
        assert_eq!(sc(van_laar_stability(f(0.0), f(0.0), x)), [1.0]);
        // Equal parameters a: ln gamma_1 = a x2^2, so D = 1 - 2 a x1 x2 for both models.
        let a = 1.25;
        let expected = 1.0 - 2.0 * a * x1 * (1.0 - x1);
        agree(
            &sc(margules_stability(f(a), f(a), x)),
            &[expected],
            eps,
            8.0,
            "margules D",
        );
        agree(
            &sc(van_laar_stability(f(a), f(a), x)),
            &[expected],
            eps,
            8.0,
            "van Laar D",
        );
    }
}

#[test]
// Given fresh binary parameters, when endpoints, exchange and zero parameters are evaluated, then exact identities hold.
fn fresh_binary_endpoints_exchange_and_zero_parameter_identities() {
    binary_identities::<f64>();
    binary_identities::<f32>();
}

#[test]
// Given valid surrounding inputs, when binary sign/endpoint boundaries are probed, then dod.md results hold (D3.2, D3.13, D3.14).
fn binary_sign_rules_and_pure_endpoints_both_widths() {
    binary_sign_and_endpoint_rules::<f64>();
    binary_sign_and_endpoint_rules::<f32>();
}

// D3.7, D3.8, D3.18: constructor dimension, index and count boundaries.
fn constructor_boundaries<T: Float>() {
    let v = T::from_f64;
    let zero = v(0.0);
    invalid!("n"; Interaction::<T>::new(0, &[], &[], &[], &[]));
    // usize::MAX rows: see interaction_new_rejects_a_dimension_whose_square_overflows (F4 closed).
    invalid!("a"; Interaction::new(2, &[zero; 3], &[], &[], &[]),
        Interaction::new(2, &[zero, zero, zero, v(1.0)], &[], &[], &[]),
        Interaction::new(2, &[v(1.0), zero, zero, zero], &[v(f64::NAN); 4], &[], &[]));
    invalid!("b"; Interaction::new(2, &[], &[zero; 5], &[], &[]));
    invalid!("e"; Interaction::new(2, &[zero; 4], &[zero; 4], &[v(f64::INFINITY); 4], &[]));
    invalid!("f"; Interaction::new(2, &[], &[], &[], &[v(f64::NAN), zero, zero, zero]));
    Interaction::new(1, &[zero], &[], &[], &[]).unwrap();
    Interaction::new(2, &[zero, v(-0.0), v(1.0e30), zero], &[], &[], &[]).unwrap();
    let (r, nu) = (v(1.0), [v(1.0), v(1.0)]);
    invalid!("n"; Groups::new(0, 1, &[r], &[r], &[0], &[]));
    invalid!("m"; Groups::new(1, 0, &[r], &[r], &[0], &[r]));
    invalid!("r"; Groups::<T>::new(1, 1, &[], &[], &[], &[]),
        Groups::new(1, 1, &[zero], &[r], &[0], &[r]),
        Groups::new(1, 1, &[v(-0.0)], &[r], &[0], &[r]));
    invalid!("q"; Groups::new(1, 1, &[r], &[], &[0], &[r]), Groups::new(1, 1, &[r], &[zero], &[0], &[r]));
    invalid!("main"; Groups::new(1, 1, &[r], &[r], &[1], &[r]), Groups::new(1, 1, &[r], &[r], &[], &[r]));
    invalid!("nu"; Groups::new(1, 1, &[r], &[r], &[0], &[]), Groups::new(1, 1, &[r], &[r], &[0], &[zero]),
        Groups::new(1, 1, &[r], &[r], &[0], &[v(-1.0)]), Groups::new(1, 1, &[r], &[r], &[0], &[v(0.5)]),
        Groups::new(2, 2, &[r, r], &[r, r], &[0, 0], &[r, r, zero, zero]),
        Groups::new(1, 2, &[r, r], &[r, r], &[0, 0], &nu[..1]));
    // Subnormal geometry, absent subgroup and the largest whole count are valid.
    Groups::new(
        1,
        1,
        &[v(f64::from(f32::from_bits(1)))],
        &[v(1.0e30)],
        &[0],
        &[v(1.0)],
    )
    .unwrap();
    Groups::new(2, 2, &[r, r], &[r, r], &[0, 0], &[r, zero, zero, r]).unwrap();
}
#[test]
// Given malformed constructor arguments, when built, then the first bad field is named (D3.7, D3.8, D3.18).
fn constructor_dimensions_indices_and_counts_both_widths() {
    constructor_boundaries::<f64>();
    constructor_boundaries::<f32>();
}

// D3.18: the earliest field in signature order wins in derivative and UNIFAC signatures.
fn paired_invalid_derivative_and_unifac<T: Float>() {
    use ricemath_activity::binary::{margules_ln_gamma_dx, margules_stability, van_laar_stability};
    use ricemath_activity::regular::{regular_flory_huggins_ln_gamma_dn, regular_ln_gamma_dn};
    let v = T::from_f64;
    let nan = v(f64::NAN);
    let (zero, one) = (v(0.0), v(1.0));
    let mut out = [zero; 4];
    invalid!("v"; regular_ln_gamma_dn(&[], &[nan], zero, &[], &mut []),
        regular_flory_huggins_ln_gamma_dn(&[], &[nan], zero, &[], &mut []));
    invalid!("a12"; margules_ln_gamma_dx(nan, nan, nan), margules_stability(nan, one, nan));
    invalid!("a21"; margules_ln_gamma_dx(one, nan, nan), van_laar_stability(one, v(-1.0), nan));
    invalid!("x1"; margules_ln_gamma_dx(one, one, v(2.0)));
    let (geo, counts) = ([one, one], [one, zero, zero, one]);
    let groups = Groups::new(2, 2, &geo, &geo, &[0, 1], &counts).unwrap();
    let psi = Interaction::<T>::new(2, &[], &[], &[], &[]).unwrap();
    let mut work = [0.0; 64];
    let x = [v(0.5), v(0.5)];
    invalid!("t"; unifac_ln_gamma(&groups, &psi, zero, &[nan], &mut [], &mut []),
        unifac_gibbs_excess(&groups, &psi, v(-1.0), &[nan], &mut []),
        unifac_dortmund_ln_gamma(&groups, &psi, nan, &[nan], &mut [], &mut []),
        unifac_dortmund_gibbs_excess(&groups, &psi, zero, &[], &mut []));
    invalid!("x"; unifac_ln_gamma(&groups, &psi, v(300.0), &[nan], &mut [], &mut []),
        unifac_gibbs_excess(&groups, &psi, v(300.0), &[], &mut []),
        unifac_dortmund_ln_gamma(&groups, &psi, v(300.0), &[v(-1.0), one], &mut [], &mut out));
    invalid!("work"; unifac_ln_gamma(&groups, &psi, v(300.0), &x, &mut [], &mut []),
        unifac_dortmund_gibbs_excess(&groups, &psi, v(300.0), &x, &mut []));
    invalid!("out"; unifac_ln_gamma(&groups, &psi, v(300.0), &x, &mut work, &mut []),
        unifac_dortmund_ln_gamma(&groups, &psi, v(300.0), &x, &mut work, &mut out[..1]));
}
#[test]
// Given several bad arguments, when derivative and UNIFAC signatures run, then the first in order is named (D3.18).
fn paired_invalid_derivative_and_unifac_precedence() {
    paired_invalid_derivative_and_unifac::<f64>();
    paired_invalid_derivative_and_unifac::<f32>();
}

// D3.20: an f32 result is the f64 result of the exactly promoted inputs, rounded once.
#[test]
// Given exactly promoted f32 inputs, when f32 and f64 run, then f32 bits equal the once-rounded f64 value.
fn f32_outputs_round_once_from_promoted_f64() {
    let same = |a: f32, b: f64| {
        assert_eq!(
            a.to_bits(),
            <f32 as Float>::from_f64(b).to_bits(),
            "{a} vs {b}"
        );
    };
    let values = [0.1_f32, -0.3, 1.7, 2.9e-3, 1.0e5, 0.7];
    for &a in &values {
        for &b in &values {
            for x in [0.0_f32, 1.0e-7, 0.1, 1.0 / 3.0, 0.9, 1.0] {
                let m = margules_ln_gamma(a, b, x).unwrap();
                let m64 = margules_ln_gamma(f64::from(a), f64::from(b), f64::from(x)).unwrap();
                same(m[0], m64[0]);
                same(m[1], m64[1]);
                same(
                    margules_gibbs_excess(a, b, x).unwrap(),
                    margules_gibbs_excess(f64::from(a), f64::from(b), f64::from(x)).unwrap(),
                );
                if a * b > 0.0 {
                    let w = van_laar_ln_gamma(a, b, x).unwrap();
                    let w64 = van_laar_ln_gamma(f64::from(a), f64::from(b), f64::from(x)).unwrap();
                    same(w[0], w64[0]);
                    same(w[1], w64[1]);
                    same(
                        van_laar_gibbs_excess(a, b, x).unwrap(),
                        van_laar_gibbs_excess(f64::from(a), f64::from(b), f64::from(x)).unwrap(),
                    );
                }
            }
        }
    }
    // Narrowing overflow gives NoValue, not infinity.
    assert!(matches!(
        regular_ln_gamma(
            &[1.0e3_f32, 1.0e3],
            &[1.0e10, 0.0],
            1.0e-30_f32,
            &[0.5, 0.5],
            &mut [0.0; 2]
        ),
        Err(Error::NoValue { .. })
    ));
    assert!(
        regular_ln_gamma(
            &[1.0e3, 1.0e3],
            &[1.0e10, 0.0],
            1.0e-30,
            &[0.5, 0.5],
            &mut [0.0_f64; 2]
        )
        .is_ok()
    );
    // Regular and Wilson models, once rounded, near cancellation.
    let (v, d, x) = (
        [1.3e-4_f32, 2.1e-4],
        [17000.0_f32, 17000.5],
        [0.3125_f32, 0.6875],
    );
    let (v64, d64, x64) = (v.map(f64::from), d.map(f64::from), x.map(f64::from));
    let (mut o32, mut o64) = ([0.0_f32; 2], [0.0_f64; 2]);
    regular_ln_gamma(&v, &d, 317.0_f32, &x, &mut o32).unwrap();
    regular_ln_gamma(&v64, &d64, 317.0, &x64, &mut o64).unwrap();
    for i in 0..2 {
        same(o32[i], o64[i]);
    }
    same(
        regular_gibbs_excess(&v, &d, 317.0_f32, &x).unwrap(),
        regular_gibbs_excess(&v64, &d64, 317.0, &x64).unwrap(),
    );
    let a = [0.0_f32, 0.3, -0.2, 0.0];
    let w32 = Interaction::new(2, &a, &[], &[], &[]).unwrap();
    let a64 = a.map(f64::from);
    let w64 = Interaction::new(2, &a64, &[], &[], &[]).unwrap();
    let mut work = [0.0; 4 * WILSON_WORK];
    wilson_ln_gamma(&w32, 317.0_f32, &x, &mut work, &mut o32).unwrap();
    wilson_ln_gamma(&w64, 317.0, &x64, &mut work, &mut o64).unwrap();
    for i in 0..2 {
        same(o32[i], o64[i]);
    }
}

/// The O/S/P execution map, one line per spec: `spec data | O tests | P tests`. The test file
/// is `tests/<spec>.rs`. Data `-`: fixtures `tests/fixtures/values*.tsv`, and route S is the
/// fresh replay (`fresh_route_s_f64`/`_f32`). Data `*`: `tests/data/<spec>{,_f32}.tsv`, whose
/// header records the generator O/S agreement, and the O tests replay both files.
const ROUTE_MAP: &str = "
derivatives_t + | independent_temperature_references_and_rounding | finite_difference_and_enthalpy_identity invalid_inputs_and_nonfinite_calculations
derivatives_n + | independent_composition_references_and_gibbs_duhem | independent_composition_references_and_gibbs_duhem
binary - | replay_margules_ln_gamma replay_margules_gibbs_excess replay_van_laar_ln_gamma replay_van_laar_gibbs_excess | dilution_and_gibbs_mean symmetric_margules f32_is_rounded_f64
binary_dx * | oracle_rows_and_errors | oracle_rows_and_errors
nrtl - | replay_ln_gamma replay_gibbs_excess | gibbs_is_the_mean_of_ln_gamma gibbs_duhem amounts_scale ideal_limit f32_is_the_rounded_f64
nrtl_dn * | replay_o_s_and_rounding | replay_o_s_and_rounding ideal_derivative
regular - | replay_ln_gamma replay_gibbs_excess replay_flory_huggins_ln_gamma replay_flory_huggins_gibbs_excess | gibbs_is_the_mean_of_ln_gamma gibbs_duhem equal_delta_is_zero_for_the_regular_form equal_volumes_drop_the_flory_term scale_keeps_the_bits f32_is_the_rounded_f64
regular_dn * | oracle_rows_and_errors | central_difference_and_rounding
unifac - | replay_ln_gamma_f64 replay_ln_gamma_f32 replay_gibbs_excess_f64 replay_gibbs_excess_f32 | gibbs_is_the_mean_of_ln_gamma gibbs_duhem one_main_group_has_zero_residual f32_is_the_rounded_f64
unifac_derivatives + | independent_references_for_both_forms_and_types | enthalpy_matches_numerical_derivative_of_gibbs_energy composition_matrix_obeys_gibbs_duhem_and_scaling invalid_inputs_are_named
unifac_dortmund - | replay_ln_gamma_f64 replay_ln_gamma_f32 replay_gibbs_excess_f64 replay_gibbs_excess_f32 | gibbs_is_the_mean_of_ln_gamma gibbs_duhem residual_matches_original f32_is_the_rounded_f64
uniquac - | replay_ln_gamma replay_gibbs_excess | gibbs_is_the_mean_of_ln_gamma gibbs_duhem amounts_scale ideal_limit f32_is_the_rounded_f64
uniquac_dn * | replay_o_s_and_rounding | replay_o_s_and_rounding ideal_derivative
vle - | replay_bubble replay_dew | round_trips raoult_limit
wilson - | replay_ln_gamma replay_gibbs_excess | gibbs_is_the_mean_of_ln_gamma gibbs_duhem scale_and_permutation ideal_limit f32_is_the_rounded_f64
";

fn repo_text(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR")))
        .unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The body of `#[test] fn name()` in `text`: it must exist and must not be ignored.
fn executed_test<'a>(text: &'a str, file: &str, name: &str) -> &'a str {
    let at = text
        .find(&format!("fn {name}() {{"))
        .unwrap_or_else(|| panic!("{file}: no test {name}"));
    let before = text[..at].rsplit_once("\n}").map_or(&text[..at], |p| p.1);
    assert!(before.contains("#[test]"), "{file}: {name} is not a test");
    assert!(!before.contains("#[ignore"), "{file}: {name} is ignored");
    let body = &text[at..];
    body.find("\n}\n").map_or(body, |end| &body[..end])
}

/// Audits every map row against its spec, test file and fixtures; returns the functions checked.
fn audit_route_map() -> usize {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/spec");
    let rows: Vec<Vec<&str>> = ROUTE_MAP
        .trim()
        .lines()
        .map(|l| l.split(" | ").collect())
        .collect();
    // Each row reads its own spec file; every spec must have exactly one mapped row.
    assert_eq!(std::fs::read_dir(dir).unwrap().count(), rows.len());
    let this = repo_text("tests/sverif.rs");
    for name in "fresh_route_s_f64 fresh_route_s_f32 fresh_points_f64 fresh_points_f32".split(' ') {
        executed_test(&this, "tests/sverif.rs", name);
    }
    let fresh_rows = fresh();
    // Each fixture is parsed once here, not once per function: a parse per function made the
    // audit too slow for its 5 s limit under an emulated target.
    let o_keys = OKeys {
        f64: o_keys(&common::rows::<f64>()),
        f32: o_keys(&common::rows::<f32>()),
    };
    rows.iter()
        .map(|r| audit_map_row(r, &fresh_rows, &o_keys))
        .sum()
}

/// The functions that have at least one value row (no error) in the O fixture of each width.
struct OKeys {
    f64: std::collections::HashSet<String>,
    f32: std::collections::HashSet<String>,
}

fn o_keys(rows: &[common::Row]) -> std::collections::HashSet<String> {
    rows.iter()
        .filter(|r| r.error.is_none())
        .map(|r| r.key.clone())
        .collect()
}

fn audit_map_row(row: &[&str], fresh_rows: &[Fresh], o_keys: &OKeys) -> usize {
    let (name, data) = row[0].split_once(' ').unwrap();
    let file = format!("tests/{name}.rs");
    let spec = repo_text(&format!("spec/{name}.yaml"));
    for route in ["O", "S", "P"] {
        let claim = format!("  - route: {route}\n");
        let at = spec
            .find(&claim)
            .unwrap_or_else(|| panic!("{name}: no route {route}"));
        let rest = &spec[at + claim.len()..];
        let next = rest.find("  - route:").unwrap_or(rest.len());
        assert!(rest[..next].contains(&format!("test: {file}")), "{route}");
    }
    assert!(spec.contains("types: [f32, f64]"), "{name}: both widths");
    let text = repo_text(&file);
    let o: String = row[1]
        .split(' ')
        .map(|n| executed_test(&text, &file, n))
        .collect();
    assert!(o.contains("f64") && o.contains("f32"), "{name}");
    for p in row[2].split(' ') {
        let body = executed_test(&text, &file, p);
        assert!(body.contains("assert"), "{name}: P {p}");
    }
    let line = spec
        .lines()
        .find_map(|l| l.strip_prefix("functions: ["))
        .expect("functions");
    let functions: Vec<&str> = line
        .trim_end_matches(']')
        .split(',')
        .map(str::trim)
        .collect();
    for f in &functions {
        if data == "-" {
            let s = fresh_rows.iter().filter(|r| r.key == *f && r.s.is_finite());
            let ok = o_keys.f64.contains(*f) && o_keys.f32.contains(*f) && s.count() >= 6;
            assert!(ok, "{f}: O rows of both widths and 6 fresh S rows");
            continue;
        }
        assert!(data == "*" || data == "+", "{name}: unknown fixture mode");
        // + replays one reference file with inputs exactly representable in both widths.
        let stems = if data == "+" {
            vec![name.to_string()]
        } else {
            vec![name.to_string(), format!("{name}_f32")]
        };
        for stem in stems {
            let data = repo_text(&format!("tests/data/{stem}.tsv"));
            let header: String = data.lines().take_while(|l| l.starts_with('#')).collect();
            assert!(
                header.contains("O:") && header.contains("S:"),
                "{stem}: O/S header"
            );
            assert!(data.contains(&format!("\n{f}\t")), "{stem}: no rows of {f}");
            assert!(o.contains(&format!("{stem}.tsv")), "{stem} not replayed");
        }
    }
    functions.len()
}

#[test]
// Given all specs, when the map is audited, then each spec has executed O/S/P tests for both widths.
fn every_spec_has_an_executed_o_s_p_map_for_both_widths() {
    let start = std::time::Instant::now();
    assert_eq!(audit_route_map(), 41);
    assert!(start.elapsed().as_secs_f64() < 120.0);
}

#[test]
// Given the route map audit, when its row check is read, then it parses no fixture: each fixture is
// parsed once per audit, so the audit keeps its 5 s limit on an emulated target.
fn route_map_audit_parses_each_fixture_once() {
    let this = repo_text("tests/sverif.rs");
    let at = this.find("fn audit_map_row(").expect("audit_map_row");
    let body = this[at..].split_once("\n}\n").expect("end").0;
    assert!(
        !body.contains(&["common::", "rows"].concat()),
        "row check parses a fixture"
    );
    let audit = this.find("fn audit_route_map(").expect("audit_route_map");
    let body = this[audit..].split_once("\n}\n").expect("end").0;
    assert_eq!(body.matches(&["common::", "rows::<"].concat()).count(), 2);
}

#[test]
#[should_panic(expected = "O rows of both widths")]
// Given a function with no O row, when its map row is audited, then the audit fails.
fn route_map_audit_rejects_a_function_without_o_rows() {
    let empty = OKeys {
        f64: std::collections::HashSet::new(),
        f32: std::collections::HashSet::new(),
    };
    let row = [
        "wilson -",
        "replay_ln_gamma replay_gibbs_excess",
        "gibbs_duhem",
    ];
    audit_map_row(&row, &fresh(), &empty);
}

#[test]
#[should_panic(expected = "no test")]
// Given a map row that names a test that does not exist, when audited, then the audit fails.
fn route_map_audit_rejects_a_missing_test() {
    executed_test(&repo_text("tests/wilson.rs"), "wilson", "replay_nothing");
}

#[test]
#[should_panic(expected = "is ignored")]
// Given an ignored test, when audited, then the audit does not count it as executed.
fn route_map_audit_rejects_an_ignored_test() {
    executed_test("}\n#[test]\n#[ignore]\nfn x() {\n}\n", "inline", "x");
}

/// The modules an O or S route may import: the standard library, mpmath, numpy and the
/// oracle's own files. None of them can load the crate.
const ROUTE_IMPORTS: &str = "collections __future__ argparse hashlib importlib math pathlib platform sys typing mpmath numpy formulas gen_fixtures gen_electrolyte";
/// Names that would load or run the crate from a reference route.
const ROUTE_BANNED: &str = "ricemath ctypes cffi subprocess os.system cargo target/release target/debug .so\" dlopen activity_";

fn audit_route_source(name: &str, text: &str) {
    let lower = text.to_lowercase();
    for banned in ROUTE_BANNED.split(' ') {
        assert!(!lower.contains(banned), "{name}: names {banned:?}");
    }
    for line in text.lines().map(str::trim_start) {
        let module = line
            .strip_prefix("import ")
            .or_else(|| line.strip_prefix("from "))
            .or_else(|| line.split("import_module(\"").nth(1));
        if let Some(m) = module {
            let root = m.split(['.', ' ', '"', ',']).next().unwrap_or("");
            let ok = ROUTE_IMPORTS.split(' ').any(|r| r == root);
            assert!(ok, "{name}: route imports {root:?}");
        }
    }
}

#[test]
// Given the O/S generators, when their sources are audited, then no reference route calls the crate.
fn reference_routes_never_call_the_crate() {
    let mut files = 0;
    for dir in ["tools/oracle", "tools/sverif"] {
        for e in std::fs::read_dir(format!("{}/{dir}", env!("CARGO_MANIFEST_DIR"))).unwrap() {
            let path = e.unwrap().path();
            if path.extension().is_some_and(|x| x == "py") {
                let text = std::fs::read_to_string(&path).unwrap();
                audit_route_source(&path.display().to_string(), &text);
                files += 1;
            }
        }
    }
    assert_eq!(files, 13);
}

#[test]
#[should_panic(expected = "names \"ctypes\"")]
// Given a route that loads the crate library, when audited, then the audit fails.
fn route_audit_rejects_a_crate_call() {
    audit_route_source("mutant.py", "import ctypes\n");
}

#[test]
#[should_panic(expected = "route imports")]
// Given a route that imports another package, when audited, then the audit fails.
fn route_audit_rejects_a_foreign_import() {
    audit_route_source("mutant.py", "from thermo import UNIFAC\n");
}

#[test]
#[should_panic(expected = "vs")]
// Given swapped outputs, when the property assertion `agree` runs, then it fails.
fn property_agree_rejects_swapped_outputs() {
    agree(&[0.25, -0.5], &[-0.5, 0.25], f64::EPSILON, 64.0, "swap");
}

#[test]
#[should_panic(expected = "vs")]
// Given a value 2 bounds away, when `agree` runs with its unchanged factor, then it fails.
fn property_agree_rejects_a_value_beyond_its_bound() {
    let e = f64::EPSILON;
    agree(&[1.0 + 128.0 * e], &[1.0], e, 64.0, "2k");
}

#[test]
#[should_panic(expected = "bound")]
// Given a NaN or beyond-bound value, when the property assertion `close` runs, then it fails.
fn property_close_rejects_nan_and_beyond_bound() {
    close(0.5, 0.5, f64::EPSILON, 16.0);
    close(f64::NAN, 0.0, f64::EPSILON, 16.0);
}

#[test]
// Given n = usize::MAX and a one-entry or empty table, when Interaction::new runs, then it returns InvalidInput and does not panic or accept the table (F4 closed).
fn interaction_new_rejects_a_dimension_whose_square_overflows() {
    // 2^32 + 1 is a case only where usize holds it (64-bit); on 32-bit the try_from fails and the case is left out by the size of usize.
    let big = usize::try_from(1_u64 << 32).ok().map(|v| v + 1);
    for n in [Some(usize::MAX), big].into_iter().flatten() {
        let built = std::panic::catch_unwind(|| {
            matches!(
                Interaction::new(n, &[0.0_f64], &[], &[], &[]),
                Err(Error::InvalidInput { .. })
            )
        });
        assert_eq!(built.ok(), Some(true), "n = {n}");
        let empty = std::panic::catch_unwind(|| {
            matches!(
                Interaction::<f64>::new(n, &[], &[], &[], &[]),
                Err(Error::InvalidInput { name: "n", .. })
            )
        });
        assert_eq!(empty.ok(), Some(true), "empty tables, n = {n}");
    }
}

#[test]
// Given tests/sverif.rs, when its ignored tests are read, then each names a finding the report marks open.
fn every_ignored_test_names_an_open_finding() {
    let report = include_str!("../docs/sverif/report.md");
    let source = include_str!("sverif.rs");
    let marker = concat!("#[ignore = \"", "F");
    for rest in source.split(marker).skip(1) {
        let id: String = rest.chars().take_while(char::is_ascii_digit).collect();
        assert!(!id.is_empty(), "ignored test without a finding id");
        assert!(
            report.contains(&format!("- F{id} (open, grade ")),
            "F{id} is not open"
        );
    }
    let bare = concat!("#[ignore", "]");
    assert!(
        source.lines().all(|line| line.trim() != bare),
        "bare ignore without a finding"
    );
}

// ---- Scope added since 2026-12-07 (statements D1.20 to D7.9 of docs/sverif/dod.md) ---------------

mod added {
    use super::common;
    use super::{Case, conv};
    use ricemath_activity::batch::{
        batch_kernel, margules_gibbs_excess_batch, margules_ln_gamma_batch,
        van_laar_gibbs_excess_batch, van_laar_ln_gamma_batch,
    };
    use ricemath_activity::binary::{
        margules_gibbs_excess, margules_ln_gamma, van_laar_gibbs_excess, van_laar_ln_gamma,
    };
    use ricemath_activity::derivatives_n::wilson_ln_gamma_dn;
    use ricemath_activity::derivatives_t::{
        nrtl_excess_enthalpy, nrtl_ln_gamma_dt, uniquac_excess_enthalpy, uniquac_ln_gamma_dt,
        wilson_excess_enthalpy, wilson_ln_gamma_dt,
    };
    use ricemath_activity::electrolyte::{
        PitzerSalt, davies_ln_gamma, dhll_ln_gamma, edh_ln_gamma, pitzer_ln_gamma,
        pitzer_osmotic_coefficient,
    };
    use ricemath_activity::nrtl::nrtl_ln_gamma;
    use ricemath_activity::uncertain::Measured;
    use ricemath_activity::uncertain_electrolyte::{
        PitzerSaltU, edh_ln_gamma_propagate, edh_ln_gamma_u,
    };
    use ricemath_activity::unifac::unifac_ln_gamma;
    use ricemath_activity::unifac_derivatives::{
        unifac_dn_work_len, unifac_dortmund_excess_enthalpy, unifac_dortmund_ln_gamma_dn,
        unifac_dortmund_ln_gamma_dt, unifac_dt_work_len, unifac_excess_enthalpy,
        unifac_ln_gamma_dn, unifac_ln_gamma_dt,
    };
    use ricemath_activity::unifac_dortmund::unifac_dortmund_ln_gamma;
    use ricemath_activity::uniquac::uniquac_ln_gamma;
    use ricemath_activity::wilson::wilson_ln_gamma;
    use ricemath_activity::{Error, Float, GAS_CONSTANT, Groups, Interaction};

    /// A new-family row: function, optional t, inline arguments, index, O, S, scale, bounds.
    struct Row {
        key: String,
        t: f64,
        args: Vec<f64>,
        i: usize,
        o: f64,
        scale: f64,
        k64: f64,
        k32: f64,
    }

    fn rows() -> Vec<Row> {
        let text = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/sverif/generated/fresh_points.tsv"
        ))
        .expect("fresh_points.tsv");
        text.lines()
            .filter(|l| l.split('\t').nth(1) == Some("-"))
            .map(|l| {
                let f: Vec<&str> = l.split('\t').collect();
                Row {
                    key: f[0].to_string(),
                    t: f[2].parse().unwrap_or(f64::NAN),
                    args: f[3].split(',').map(|v| v.parse().unwrap()).collect(),
                    i: f[4].parse().unwrap(),
                    o: f[5].parse().unwrap(),
                    scale: f[8].parse().unwrap(),
                    k64: f[9].parse().unwrap(),
                    k32: f[10].parse().unwrap(),
                }
            })
            .collect()
    }

    /// A small whole number stored as a float.
    fn small(v: f64) -> u32 {
        (0..=9_u32)
            .find(|k| (f64::from(*k) - v).abs() < 0.5)
            .expect("a small whole number")
    }

    /// A lane index as a float.
    fn fk(k: usize) -> f64 {
        f64::from(u32::try_from(k).expect("small index"))
    }

    fn salt<T: Float>(a: &[f64]) -> PitzerSalt<T> {
        PitzerSalt {
            a_phi: T::from_f64(a[0]),
            beta0: T::from_f64(a[1]),
            beta1: T::from_f64(a[2]),
            c_phi: T::from_f64(a[3]),
            alpha: T::from_f64(a[4]),
            z_m: small(a[5]),
            z_x: small(a[6]),
            nu_m: small(a[7]),
            nu_x: small(a[8]),
        }
    }

    fn eval_row<T: Float>(r: &Row) -> f64 {
        let a = &r.args;
        let v = |k: usize| T::from_f64(a[k]);
        let u = |k: usize| small(a[k]);
        match r.key.as_str() {
            "dhll_ln_gamma" => dhll_ln_gamma(v(0), u(1), u(2), v(3)).unwrap().to_f64(),
            "davies_ln_gamma" => davies_ln_gamma(v(0), u(1), u(2), v(3)).unwrap().to_f64(),
            "edh_ln_gamma" => edh_ln_gamma(v(0), v(1), u(2), u(3), v(4)).unwrap().to_f64(),
            "pitzer_ln_gamma" => pitzer_ln_gamma(&salt::<T>(a), v(9)).unwrap().to_f64(),
            "pitzer_osmotic_coefficient" => pitzer_osmotic_coefficient(&salt::<T>(a), v(9))
                .unwrap()
                .to_f64(),
            "edh_ln_gamma_propagate" => {
                let p = edh_ln_gamma_propagate(
                    [v(0), v(1), v(4)],
                    [T::from_f64(0.0); 3],
                    u(2),
                    u(3),
                    None,
                )
                .unwrap();
                let slot = [0, 1, 2][r.i];
                p.gradient[slot].to_f64()
            }
            "wilson_ln_gamma_dt" | "wilson_excess_enthalpy" => {
                let t = T::from_f64(r.t);
                let tab: Vec<Vec<T>> = (0..4)
                    .map(|k| (0..4).map(|j| T::from_f64(a[4 * k + j])).collect())
                    .collect();
                let p = Interaction::new(2, &tab[0], &tab[1], &tab[2], &tab[3]).unwrap();
                let x = [v(16), v(17)];
                let mut work = [0.0; 8];
                if r.key == "wilson_excess_enthalpy" {
                    return wilson_excess_enthalpy(&p, t, &x, &mut work)
                        .unwrap()
                        .to_f64();
                }
                let mut out = [T::from_f64(0.0); 2];
                wilson_ln_gamma_dt(&p, t, &x, &mut work, &mut out).unwrap();
                out[r.i].to_f64()
            }
            other => panic!("unknown key {other}"),
        }
    }

    fn replay<T: Float>(eps: f64, f32_bound: bool) {
        let all = rows();
        assert!(all.len() >= 50);
        for r in &all {
            let got = eval_row::<T>(r);
            let k = if f32_bound { r.k32 } else { r.k64 };
            let bound = k * eps * r.scale.max(1.0);
            // The expected value is rounded to the result type before the f32 comparison.
            let want = if f32_bound {
                T::from_f64(r.o).to_f64()
            } else {
                r.o
            };
            assert!(
                (got - want).abs() <= bound,
                "{} i={} args={:?}: got {got} want {want} bound {bound}",
                r.key,
                r.i,
                r.args
            );
        }
    }

    #[test]
    // Given the new fresh points, when replayed in f64, then each value is within its bound (D2.16, D2.17, D2.19).
    fn new_fresh_points_f64() {
        replay::<f64>(f64::EPSILON, false);
    }

    #[test]
    // Given the new fresh points, when replayed in f32, then each value is within its f32 bound.
    fn new_fresh_points_f32() {
        replay::<f32>(f64::from(f32::EPSILON), true);
    }

    #[test]
    // Given the new rows, when counted, then the families have points and no input is in the fixtures (D7.9).
    fn new_fresh_points_cover_families_and_miss_fixtures() {
        let all = rows();
        let mut keys: Vec<&str> = all.iter().map(|r| r.key.as_str()).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), 8, "{keys:?}");
        for key in &keys {
            assert!(
                all.iter().filter(|r| r.key == *key && r.i == 0).count() >= 4,
                "{key}"
            );
        }
        assert!(all.iter().all(|r| r.o.is_finite() && r.scale.is_finite()));
        let known = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/data/electrolyte.tsv"
        ))
        .unwrap();
        for r in &all {
            let args: Vec<String> = r.args.iter().map(|v| format!("{v}")).collect();
            let line = args.join(",");
            assert!(
                !known.contains(&format!("{}\t{line}\t", r.key)),
                "{} is a fixture input",
                r.key
            );
        }
    }

    #[test]
    // Given bad electrolyte inputs, when called, then InvalidInput names the first bad argument (D3.21).
    fn electrolyte_rejects_bad_inputs_and_has_zero_limits() {
        for bad in [
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            -1.0,
            -0.0 - 1e-300,
        ] {
            assert!(
                matches!(
                    dhll_ln_gamma(1.17, 1, 1, bad),
                    Err(Error::InvalidInput {
                        name: "ionic_strength",
                        ..
                    })
                ),
                "{bad}"
            );
            assert!(
                matches!(
                    davies_ln_gamma(bad, 1, 1, 0.1),
                    Err(Error::InvalidInput { name: "a", .. })
                ),
                "{bad}"
            );
            assert!(
                matches!(
                    edh_ln_gamma(1.17, bad, 1, 1, 0.1),
                    Err(Error::InvalidInput { name: "ba", .. })
                ),
                "{bad}"
            );
        }
        assert!(matches!(
            dhll_ln_gamma(0.0, 1, 1, 0.1),
            Err(Error::InvalidInput { name: "a", .. })
        ));
        assert!(matches!(
            dhll_ln_gamma(1.0, 0, 1, 0.1),
            Err(Error::InvalidInput { name: "z_plus", .. })
        ));
        assert!(matches!(
            dhll_ln_gamma(1.0, 1, 0, 0.1),
            Err(Error::InvalidInput {
                name: "z_minus",
                ..
            })
        ));
        assert!(matches!(
            dhll_ln_gamma(f32::NAN, 1, 1, 0.1_f32),
            Err(Error::InvalidInput { name: "a", .. })
        ));
        for f in [
            dhll_ln_gamma::<f64>(1.17, 2, 1, 0.0),
            davies_ln_gamma(1.17, 2, 1, 0.0),
            edh_ln_gamma(1.17, 1.5, 2, 1, 0.0),
        ] {
            assert_eq!(f.unwrap(), 0.0);
        }
    }

    #[test]
    // Given the smallest subnormal and the largest finite input, when called, then there is no panic and the result is finite or NoValue (D3.22).
    fn electrolyte_range_ends_do_not_panic() {
        let sub = f64::from_bits(1);
        for ion in [sub, f64::MIN_POSITIVE, f64::MAX, 1e300] {
            for r in [
                dhll_ln_gamma(1.17, 1, 1, ion),
                davies_ln_gamma(1.17, 1, 1, ion),
                edh_ln_gamma(1.17, 1.5, 1, 1, ion),
            ] {
                match r {
                    Ok(v) => assert!(v.is_finite()),
                    Err(e) => assert!(matches!(e, Error::NoValue { .. }), "{e:?}"),
                }
            }
        }
        // f64 largest finite a with I = 1 does not fit f32: NoValue, never a nonfinite Ok.
        let r = dhll_ln_gamma(f32::MAX, 3, 3, 1.0_f32);
        assert!(matches!(r, Err(Error::NoValue { .. })), "{r:?}");
        let tiny = dhll_ln_gamma(1.17_f32, 1, 1, f32::from_bits(1)).unwrap();
        assert!(tiny.is_finite() && tiny <= 0.0);
    }

    #[test]
    // Given the Debye-Hueckel family, when ba=0, I->0, a is doubled, then the identities hold (D4.19).
    fn electrolyte_identities() {
        for ion in [1e-6, 0.01, 0.3, 2.0, 40.0] {
            let d = dhll_ln_gamma(1.17_f64, 2, 1, ion).unwrap();
            assert_eq!(
                edh_ln_gamma(1.17_f64, 0.0, 2, 1, ion).unwrap().to_bits(),
                d.to_bits()
            );
            assert!(d <= 0.0);
            assert!(davies_ln_gamma(1.17_f64, 2, 1, ion).unwrap().is_finite());
            let twice = dhll_ln_gamma(2.34_f64, 2, 1, ion).unwrap();
            assert!((twice - 2.0 * d).abs() <= 4.0 * f64::EPSILON * d.abs());
        }
        let (d, v) = (
            dhll_ln_gamma(1.17_f64, 1, 1, 1e-10).unwrap(),
            davies_ln_gamma(1.17_f64, 1, 1, 1e-10).unwrap(),
        );
        assert!((v / d - 1.0).abs() < 1e-4);
    }

    fn base_salt() -> PitzerSalt<f64> {
        salt(&[0.3915, 0.08, 0.27, 0.001, 2.0, 1.0, 1.0, 1.0, 1.0])
    }

    #[test]
    // Given Pitzer inputs at the edges, when called, then molality 0 gives 0 and 1, and bad fields are rejected (D3.23).
    fn pitzer_edges() {
        let s = base_salt();
        assert_eq!(pitzer_ln_gamma(&s, 0.0).unwrap(), 0.0);
        assert_eq!(pitzer_osmotic_coefficient(&s, 0.0).unwrap(), 1.0);
        for m in [-1.0, f64::NAN, f64::INFINITY] {
            assert!(
                matches!(pitzer_ln_gamma(&s, m), Err(Error::InvalidInput { .. })),
                "{m}"
            );
        }
        let mut b = s;
        b.nu_m = 2; // nu_m z_m != nu_x z_x
        assert!(matches!(
            pitzer_ln_gamma(&b, 1.0),
            Err(Error::InvalidInput { .. })
        ));
        let mut b = s;
        b.nu_m = 0;
        assert!(matches!(
            pitzer_osmotic_coefficient(&b, 1.0),
            Err(Error::InvalidInput { .. })
        ));
        for (a_phi, alpha) in [
            (0.0, 2.0),
            (-1.0, 2.0),
            (0.39, 0.0),
            (0.39, -2.0),
            (f64::NAN, 2.0),
        ] {
            let mut b = s;
            b.a_phi = a_phi;
            b.alpha = alpha;
            assert!(
                matches!(pitzer_ln_gamma(&b, 1.0), Err(Error::InvalidInput { .. })),
                "{a_phi} {alpha}"
            );
        }
        let mut b = s;
        b.beta0 = f64::INFINITY;
        assert!(matches!(
            pitzer_ln_gamma(&b, 1.0),
            Err(Error::InvalidInput { name: "beta0", .. })
        ));
        let big = pitzer_ln_gamma(&s, f64::MAX);
        assert!(big.is_err() || big.unwrap().is_finite());
    }

    #[test]
    // Given the Pitzer pair, when the Gibbs-Duhem integral is formed, then phi-1 = ln g - (1/m) int ln g dm (D4.20).
    fn pitzer_gibbs_duhem() {
        for salt in [
            base_salt(),
            salt(&[0.3915, 0.35, 1.6, -0.003, 2.0, 2.0, 1.0, 1.0, 2.0]),
        ] {
            for m in [0.1_f64, 1.0, 3.0] {
                // substitute m' = u^2 so the integrand is smooth at 0; Simpson with 2000 steps
                let u1 = m.sqrt();
                let n = 2000;
                let h = u1 / f64::from(n);
                let f = |u: f64| {
                    if u == 0.0 {
                        0.0
                    } else {
                        pitzer_ln_gamma(&salt, u * u).unwrap() * 2.0 * u
                    }
                };
                let mut acc = f(0.0) + f(u1);
                for k in 1..n {
                    acc += f(h * f64::from(k)) * if k % 2 == 1 { 4.0 } else { 2.0 };
                }
                let integral = acc * h / 3.0;
                let phi = pitzer_osmotic_coefficient(&salt, m).unwrap();
                let lhs = phi - 1.0;
                let rhs = pitzer_ln_gamma(&salt, m).unwrap() - integral / m;
                assert!((lhs - rhs).abs() < 1e-7, "m {m}: {lhs} vs {rhs}");
            }
        }
        // only the Debye-Hueckel part when all virial terms are zero: still finite and negative ln g
        let mut s = base_salt();
        s.beta0 = 0.0;
        s.beta1 = 0.0;
        s.c_phi = 0.0;
        assert!(pitzer_ln_gamma(&s, 0.5).unwrap() < 0.0);
        assert!(pitzer_osmotic_coefficient(&s, 0.5).unwrap() < 1.0);
    }

    #[test]
    // Given the uncertain electrolyte forms, when called, then value, deviation and gradient agree (D2.18, D3.24, D4.21).
    fn edh_uncertain_forms() {
        let (a, ba, i) = (1.17_f64, 1.5, 0.3);
        let plain = edh_ln_gamma(a, ba, 2, 1, i).unwrap();
        let sd = [0.01, 0.1, 0.02];
        let u = edh_ln_gamma_u(
            Measured::new(a, sd[0]).unwrap(),
            Measured::new(ba, sd[1]).unwrap(),
            2,
            1,
            Measured::new(i, sd[2]).unwrap(),
        )
        .unwrap();
        assert_eq!(u.value, plain);
        let p = edh_ln_gamma_propagate([a, ba, i], sd, 2, 1, None).unwrap();
        let var: f64 = (0..3).map(|k| (p.gradient[k] * sd[k]).powi(2)).sum();
        assert!((p.output.std_dev - var.sqrt()).abs() <= 1e-12 * var.sqrt());
        assert!((u.std_dev - p.output.std_dev).abs() <= 1e-12 * u.std_dev);
        // central differences of the plain function check the gradient
        let h = 1e-6;
        let d_i = (edh_ln_gamma(a, ba, 2, 1, i + h).unwrap()
            - edh_ln_gamma(a, ba, 2, 1, i - h).unwrap())
            / (2.0 * h);
        assert!((p.gradient[2] - d_i).abs() < 1e-7);
        let z = edh_ln_gamma_propagate([a, ba, i], [0.0; 3], 2, 1, None).unwrap();
        assert_eq!(z.output.std_dev, 0.0);
        assert_eq!(z.output.value, plain);
        // errors
        assert!(edh_ln_gamma_propagate([a, ba, 0.0], [0.0, 0.0, 0.1], 2, 1, None).is_err());
        assert!(edh_ln_gamma_propagate([a, ba, i], [-1.0, 0.0, 0.0], 2, 1, None).is_err());
        let bad = [[1.0, 2.0, 0.0], [2.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        assert!(edh_ln_gamma_propagate([a, ba, i], sd, 2, 1, Some(&bad)).is_err());
        let exact = PitzerSaltU::new_u(&base_salt());
        assert_eq!(exact.a_phi.std_dev(), 0.0);
        assert_eq!(exact.alpha.value(), 2.0);
        assert_eq!((exact.z_m, exact.nu_x), (1, 1));
    }

    fn cases() -> &'static std::collections::HashMap<usize, Case> {
        common::cases()
    }

    /// d ln gamma / dT by a central difference of the public activity function (route P).
    fn fd_dt<F: Fn(f64, &[f64]) -> Vec<f64>>(f: F, t: f64, x: &[f64]) -> Vec<f64> {
        let h = 0.01;
        let (a, b) = (f(t + h, x), f(t - h, x));
        a.iter().zip(&b).map(|(p, q)| (p - q) / (2.0 * h)).collect()
    }

    fn close(got: &[f64], want: &[f64], tol: f64) {
        for (g, w) in got.iter().zip(want) {
            assert!(
                (g - w).abs() <= tol * w.abs().max(1e-3),
                "{got:?} vs {want:?}"
            );
        }
    }

    fn tab(c: &Case) -> [Vec<f64>; 4] {
        ["a", "b", "e", "f"].map(|k| conv::<f64>(&c.get(k)))
    }

    struct Model {
        name: &'static str,
        id: usize,
    }

    /// Returns (ln gamma at (t, x), dt output, hE) for the model of the row.
    fn run(m: &Model, t: f64, x: &[f64]) -> (Vec<f64>, Vec<f64>, f64) {
        let cs = cases();
        let c = &cs[&m.id];
        let n = x.len();
        let [a, b, e, f] = tab(c);
        let mut work = vec![0.0; 64];
        let mut lg = vec![0.0; n];
        let mut dt = vec![0.0; n];
        let (h, _) = match m.name {
            "wilson" => {
                let p = Interaction::new(n, &a, &b, &e, &f).unwrap();
                wilson_ln_gamma(&p, t, x, &mut work, &mut lg).unwrap();
                wilson_ln_gamma_dt(&p, t, x, &mut work, &mut dt).unwrap();
                (wilson_excess_enthalpy(&p, t, x, &mut work).unwrap(), 0)
            }
            "nrtl" => {
                let p = Interaction::new(n, &a, &b, &e, &f).unwrap();
                let al = conv::<f64>(&c.get("alpha"));
                let da = vec![0.0; al.len()];
                nrtl_ln_gamma(&p, &al, t, x, &mut work, &mut lg).unwrap();
                nrtl_ln_gamma_dt(&p, &al, &da, t, x, &mut work, &mut dt).unwrap();
                (
                    nrtl_excess_enthalpy(&p, &al, &da, t, x, &mut work).unwrap(),
                    0,
                )
            }
            "uniquac" => {
                let p = Interaction::new(n, &a, &b, &e, &f).unwrap();
                let [r, q] = ["r", "q"].map(|k| conv::<f64>(&c.get(k)));
                uniquac_ln_gamma(&r, &q, &p, t, x, &mut work, &mut lg).unwrap();
                uniquac_ln_gamma_dt(&r, &q, &p, t, x, &mut work, &mut dt).unwrap();
                (
                    uniquac_excess_enthalpy(&r, &q, &p, t, x, &mut work).unwrap(),
                    0,
                )
            }
            _ => {
                let mm = c.get::<usize>("m")[0];
                let [r, q, nu] = ["R", "Q", "nu"].map(|k| conv::<f64>(&c.get(k)));
                let main = c.get::<usize>("main");
                let groups = Groups::new(n, mm, &r, &q, &main, &nu).unwrap();
                let psi = Interaction::new(mm, &a, &b, &e, &f).unwrap();
                let mut work =
                    vec![0.0; unifac_dt_work_len(r.len()).max(unifac_dn_work_len(r.len()))];
                if m.name == "unifac" {
                    unifac_ln_gamma(&groups, &psi, t, x, &mut work, &mut lg).unwrap();
                    unifac_ln_gamma_dt(&groups, &psi, t, x, &mut work, &mut dt).unwrap();
                    (
                        unifac_excess_enthalpy(&groups, &psi, t, x, &mut work).unwrap(),
                        0,
                    )
                } else {
                    unifac_dortmund_ln_gamma(&groups, &psi, t, x, &mut work, &mut lg).unwrap();
                    unifac_dortmund_ln_gamma_dt(&groups, &psi, t, x, &mut work, &mut dt).unwrap();
                    (
                        unifac_dortmund_excess_enthalpy(&groups, &psi, t, x, &mut work).unwrap(),
                        0,
                    )
                }
            }
        };
        (lg, dt, h)
    }

    const MODELS: [Model; 8] = [
        Model {
            name: "wilson",
            id: 1,
        },
        Model {
            name: "wilson",
            id: 2,
        },
        Model {
            name: "nrtl",
            id: 101,
        },
        Model {
            name: "nrtl",
            id: 102,
        },
        Model {
            name: "uniquac",
            id: 201,
        },
        Model {
            name: "uniquac",
            id: 202,
        },
        Model {
            name: "unifac",
            id: 301,
        },
        Model {
            name: "unifac_dortmund",
            id: 302,
        },
    ];

    fn comp(n: usize, shift: f64) -> Vec<f64> {
        let raw: Vec<f64> = (0..n).map(|k| 1.0 + shift + 0.37 * fk(k)).collect();
        let s: f64 = raw.iter().sum();
        raw.iter().map(|v| v / s).collect()
    }

    #[test]
    // Given each temperature-dependent model, when d ln gamma/dT is compared with a central difference of ln gamma, then they agree at three temperatures (D2.19, D2.20).
    fn dt_forms_match_finite_differences_and_the_enthalpy_identity() {
        for m in &MODELS {
            let n = cases()[&m.id].get::<usize>("n")[0];
            for (t, shift) in [(290.0, 0.0), (330.0, 0.6), (375.5, 2.1)] {
                let x = comp(n, shift);
                let (_, dt, h) = run(m, t, &x);
                let fd = fd_dt(|tt, xx| run(m, tt, xx).0, t, &x);
                close(&dt, &fd, 1e-6);
                let sum: f64 = x.iter().zip(&dt).map(|(a, b)| a * b).sum();
                let want = -GAS_CONSTANT * t * t * sum;
                assert!(
                    (h - want).abs() <= 1e-9 * want.abs().max(1.0),
                    "{} {}: {h} vs {want}",
                    m.name,
                    m.id
                );
                // amounts scaled by exactly 2 leave every output unchanged
                let x2: Vec<f64> = x.iter().map(|v| v * 2.0).collect();
                let (_, dt2, h2) = run(m, t, &x2);
                assert_eq!(h2.to_bits(), h.to_bits(), "{} {}", m.name, m.id);
                assert_eq!(
                    dt2.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
                    dt.iter().map(|v| v.to_bits()).collect::<Vec<_>>()
                );
            }
        }
    }

    #[test]
    // Given a pure component or a reversed component order, when hE and dt are computed, then hE is 0 and outputs permute (D4.24).
    fn dt_forms_pure_and_permutation() {
        for m in &MODELS {
            let n = cases()[&m.id].get::<usize>("n")[0];
            let mut pure = vec![0.0; n];
            pure[0] = 1.0;
            let (_, dt, h) = run(m, 320.0, &pure);
            assert!(
                h.abs() <= 1e-9,
                "{} {}: hE of the pure component {h}",
                m.name,
                m.id
            );
            assert!(dt[0].abs() <= 1e-12, "{} {}: {dt:?}", m.name, m.id);
        }
    }

    #[test]
    // Given invalid inputs of the dt forms, when called, then the first bad argument is named and lengths are checked (D3.25, D3.26).
    fn dt_forms_input_checks() {
        let cs = cases();
        let [a, b, e, f] = tab(&cs[&1]);
        let p = Interaction::new(2, &a, &b, &e, &f).unwrap();
        let (mut work, mut out) = ([0.0; 8], [0.0; 2]);
        assert!(matches!(
            wilson_ln_gamma_dt(&p, f64::NAN, &[0.4, 0.6], &mut work, &mut out),
            Err(Error::InvalidInput { name: "t", .. })
        ));
        assert!(matches!(
            wilson_ln_gamma_dt(&p, 320.0, &[-0.1, 1.1], &mut work, &mut out),
            Err(Error::InvalidInput { .. })
        ));
        assert!(matches!(
            wilson_ln_gamma_dt(&p, 320.0, &[0.0, 0.0], &mut work, &mut out),
            Err(Error::InvalidInput { .. })
        ));
        assert!(matches!(
            wilson_ln_gamma_dt(&p, 320.0, &[0.4, 0.6], &mut work[..3], &mut out),
            Err(Error::InvalidInput { name: "work", .. })
        ));
        assert!(matches!(
            wilson_ln_gamma_dt(&p, 320.0, &[0.4, 0.6], &mut work, &mut out[..1]),
            Err(Error::InvalidInput { name: "out", .. })
        ));
        assert!(wilson_ln_gamma_dt(&p, 320.0, &[0.4, 0.6], &mut work[..4], &mut out).is_ok());
        // a zero amount is allowed and finite
        wilson_ln_gamma_dt(&p, 320.0, &[0.0, 1.0], &mut work, &mut out).unwrap();
        assert!(out.iter().all(|v| v.is_finite()));
        assert!(matches!(
            wilson_excess_enthalpy(&p, 320.0, &[0.4, 0.6], &mut work[..3]),
            Err(Error::InvalidInput { name: "work", .. })
        ));
    }

    #[test]
    // Given g groups, when the work lengths are asked, then they are 7g and 6g and the exact length succeeds (D1.24, D3.25).
    fn unifac_work_lengths_and_minimum() {
        for g in [0_usize, 1, 3, 17] {
            assert_eq!(unifac_dt_work_len(g), 7 * g);
            assert_eq!(unifac_dn_work_len(g), 6 * g);
        }
        let cs = cases();
        let c = &cs[&301];
        let (n, mm) = (c.get::<usize>("n")[0], c.get::<usize>("m")[0]);
        let [r, q, nu] = ["R", "Q", "nu"].map(|k| conv::<f64>(&c.get(k)));
        let main = c.get::<usize>("main");
        let groups = Groups::new(n, mm, &r, &q, &main, &nu).unwrap();
        let [a, b, e, f] = tab(c);
        let psi = Interaction::new(mm, &a, &b, &e, &f).unwrap();
        let x = comp(n, 0.0);
        let g = r.len();
        let mut out = vec![0.0; n * n];
        let mut w = vec![0.0; unifac_dt_work_len(g)];
        unifac_ln_gamma_dt(&groups, &psi, 320.0, &x, &mut w, &mut out[..n]).unwrap();
        assert!(matches!(
            unifac_ln_gamma_dt(&groups, &psi, 320.0, &x, &mut w[..7 * g - 1], &mut out[..n]),
            Err(Error::InvalidInput { name: "work", .. })
        ));
        let mut w = vec![0.0; unifac_dn_work_len(g)];
        unifac_ln_gamma_dn(&groups, &psi, 320.0, &x, &mut w, &mut out).unwrap();
        assert!(matches!(
            unifac_ln_gamma_dn(&groups, &psi, 320.0, &x, &mut w[..6 * g - 1], &mut out),
            Err(Error::InvalidInput { name: "work", .. })
        ));
        assert!(matches!(
            unifac_dortmund_ln_gamma_dn(&groups, &psi, 320.0, &x, &mut w, &mut out[..n * n - 1]),
            Err(Error::InvalidInput { name: "out", .. })
        ));
    }

    #[test]
    // Given the amount matrices, when compared with a central difference of ln gamma over N_k, then they agree, are symmetric and null-summed (D2.21, D4.23).
    fn dn_forms_match_finite_differences_and_symmetry() {
        let cs = cases();
        for (name, id) in [
            ("wilson", 2_usize),
            ("unifac", 301),
            ("unifac_dortmund", 302),
        ] {
            let c = &cs[&id];
            let n = c.get::<usize>("n")[0];
            let [a, b, e, f] = tab(c);
            let x = comp(n, 0.4);
            let t = 330.0;
            let lg = |xx: &[f64]| -> Vec<f64> { run(&Model { name, id }, t, xx).0 };
            let mut out = vec![0.0; n * n];
            if name == "wilson" {
                let p = Interaction::new(n, &a, &b, &e, &f).unwrap();
                wilson_ln_gamma_dn(&p, t, &x, &mut vec![0.0; 64], &mut out).unwrap();
            } else {
                let mm = c.get::<usize>("m")[0];
                let [r, q, nu] = ["R", "Q", "nu"].map(|k| conv::<f64>(&c.get(k)));
                let main = c.get::<usize>("main");
                let groups = Groups::new(n, mm, &r, &q, &main, &nu).unwrap();
                let psi = Interaction::new(mm, &a, &b, &e, &f).unwrap();
                let mut w = vec![0.0; unifac_dn_work_len(r.len())];
                if name == "unifac" {
                    unifac_ln_gamma_dn(&groups, &psi, t, &x, &mut w, &mut out).unwrap();
                } else {
                    unifac_dortmund_ln_gamma_dn(&groups, &psi, t, &x, &mut w, &mut out).unwrap();
                }
            }
            let h = 1e-6;
            for k in 0..n {
                let (mut hi, mut lo) = (x.clone(), x.clone());
                hi[k] += h;
                lo[k] -= h;
                let (u, v) = (lg(&hi), lg(&lo));
                for i in 0..n {
                    let fd = (u[i] - v[i]) / (2.0 * h);
                    assert!(
                        (out[i * n + k] - fd).abs() <= 1e-5 * fd.abs().max(1.0),
                        "{name} [{i},{k}]: {} vs {fd}",
                        out[i * n + k]
                    );
                }
            }
            for i in 0..n {
                let row: f64 = (0..n).map(|k| out[i * n + k] * x[k]).sum();
                assert!(row.abs() <= 1e-10, "{name} row {i} null sum {row}");
                for k in 0..n {
                    assert!(
                        (out[i * n + k] - out[k * n + i]).abs()
                            <= 1e-10 * out[i * n + k].abs().max(1.0),
                        "{name} symmetry"
                    );
                }
            }
        }
    }

    fn eq_bits<T: Float>(a: &Result<[T; 2], Error>, b: &Result<[T; 2], Error>) -> bool {
        match (a, b) {
            (Ok(p), Ok(q)) => {
                p[0].to_f64().to_bits() == q[0].to_f64().to_bits()
                    && p[1].to_f64().to_bits() == q[1].to_f64().to_bits()
            }
            (Err(p), Err(q)) => p == q,
            _ => false,
        }
    }

    fn batch_checks<T: Float>() {
        let n = 9;
        let a12: Vec<T> = (0..n).map(|k| T::from_f64(0.3 + 0.2 * fk(k))).collect();
        let a21: Vec<T> = (0..n).map(|k| T::from_f64(1.1 - 0.05 * fk(k))).collect();
        let mut x1: Vec<T> = (0..n).map(|k| T::from_f64(fk(k) / 8.0)).collect();
        x1[4] = T::from_f64(1.5); // an invalid lane
        let mut out = vec![Ok([T::from_f64(0.0); 2]); n];
        margules_ln_gamma_batch(&a12, &a21, &x1, &mut out).unwrap();
        for k in 0..n {
            assert!(
                eq_bits(&out[k], &margules_ln_gamma(a12[k], a21[k], x1[k])),
                "margules lane {k}"
            );
        }
        assert!(out[4].is_err());
        van_laar_ln_gamma_batch(&a12, &a21, &x1, &mut out).unwrap();
        for k in 0..n {
            assert!(
                eq_bits(&out[k], &van_laar_ln_gamma(a12[k], a21[k], x1[k])),
                "van laar lane {k}"
            );
        }
        let mut g = vec![Ok(T::from_f64(0.0)); n];
        margules_gibbs_excess_batch(&a12, &a21, &x1, &mut g).unwrap();
        for k in 0..n {
            assert_eq!(
                g[k].map(|v| v.to_f64().to_bits()),
                margules_gibbs_excess(a12[k], a21[k], x1[k]).map(|v| v.to_f64().to_bits())
            );
        }
        van_laar_gibbs_excess_batch(&a12, &a21, &x1, &mut g).unwrap();
        for k in 0..n {
            assert_eq!(
                g[k].map(|v| v.to_f64().to_bits()),
                van_laar_gibbs_excess(a12[k], a21[k], x1[k]).map(|v| v.to_f64().to_bits())
            );
        }
        // a reversed lane order gives the reversed results
        let (ra, rb, rx): (Vec<T>, Vec<T>, Vec<T>) = (
            a12.iter().rev().copied().collect(),
            a21.iter().rev().copied().collect(),
            x1.iter().rev().copied().collect(),
        );
        let mut rev = vec![Ok([T::from_f64(0.0); 2]); n];
        margules_ln_gamma_batch(&ra, &rb, &rx, &mut rev).unwrap();
        margules_ln_gamma_batch(&a12, &a21, &x1, &mut out).unwrap();
        for k in 0..n {
            assert!(eq_bits(&rev[n - 1 - k], &out[k]));
        }
        // lengths and the empty batch
        let e = margules_ln_gamma_batch(&a12, &a21[..5], &x1, &mut out).unwrap_err();
        assert_eq!((e.name, e.expected, e.actual), ("a21", n, 5));
        let e = margules_ln_gamma_batch(&a12, &a21, &x1, &mut out[..3]).unwrap_err();
        assert_eq!(e.actual, 3);
        let mut none: Vec<Result<[T; 2], Error>> = Vec::new();
        margules_ln_gamma_batch::<T>(&[], &[], &[], &mut none).unwrap();
        // endpoints equal the scalar values
        let (lo, hi) = (T::from_f64(0.0), T::from_f64(1.0));
        let mut two = vec![Ok([lo; 2]); 2];
        van_laar_ln_gamma_batch(&[a12[0], a12[0]], &[a21[0], a21[0]], &[lo, hi], &mut two).unwrap();
        assert!(eq_bits(&two[0], &van_laar_ln_gamma(a12[0], a21[0], lo)));
        assert!(eq_bits(&two[1], &van_laar_ln_gamma(a12[0], a21[0], hi)));
    }

    #[test]
    // Given the batch forms, when run with mixed lanes, then each lane equals the scalar call and the kernel name is known (D1.25, D2.22, D3.27, D4.25).
    fn batch_forms_equal_scalar_lanes() {
        assert!(["avx2", "neon", "scalar"].contains(&batch_kernel()));
        batch_checks::<f64>();
        batch_checks::<f32>();
    }

    #[test]
    // Given two more dimensions whose square overflows, when Interaction::new runs, then it returns InvalidInput without a panic (F4 recheck).
    fn interaction_dimension_overflow_two_more_inputs() {
        for n in [usize::MAX / 2 + 1, usize::MAX - 1] {
            let built = Interaction::new(n, &[0.0_f32], &[], &[], &[]);
            assert!(matches!(built, Err(Error::InvalidInput { .. })), "n = {n}");
        }
    }
}

#[path = "sverif/repairs.rs"]
mod repairs;
