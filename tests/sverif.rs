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
