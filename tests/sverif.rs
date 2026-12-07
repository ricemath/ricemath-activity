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
            .starts_with("function\tcase\tt\tx\ti\to\tupstream")
    );
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 10, "bad row {l:?}");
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
                scale: f[7].parse().unwrap(),
                k64: f[8].parse().unwrap(),
                k32: f[9].parse().unwrap(),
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
                if (y - r.o).abs() > bound {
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
    for r in &rows {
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

// Fresh asymmetric caller parameters, deliberately independent of the fixture cases.
// Reversing every component axis tests orientation as well as permutation invariance.
fn binary_model<T: Float>(id: usize, x: &[T], reverse: bool, ideal: bool) -> Vec<T> {
    let (mut a, mut b) = if ideal { (0.0, 0.0) } else { (0.75, 1.125) };
    if reverse {
        core::mem::swap(&mut a, &mut b);
    }
    let fraction = T::from_f64(x[0].to_f64() / (x[0].to_f64() + x[1].to_f64()));
    let (a, b) = (T::from_f64(a), T::from_f64(b));
    if id == 7 {
        let out = margules_ln_gamma(a, b, fraction).unwrap().to_vec();
        vec![
            out[0],
            out[1],
            margules_gibbs_excess(a, b, fraction).unwrap(),
        ]
    } else {
        let out = van_laar_ln_gamma(a, b, fraction).unwrap().to_vec();
        vec![
            out[0],
            out[1],
            van_laar_gibbs_excess(a, b, fraction).unwrap(),
        ]
    }
}
fn model<T: Float>(id: usize, x: &[T], t: T, reverse: bool, ideal: bool, matrix: bool) -> Vec<T> {
    use ricemath_activity::regular::{regular_flory_huggins_ln_gamma_dn, regular_ln_gamma_dn};
    use ricemath_activity::{nrtl::nrtl_ln_gamma_dn, uniquac::uniquac_ln_gamma_dn};
    let mut a = conv::<T>(&[0.0, 0.375, -0.21875, 0.0]);
    let mut alpha = conv::<T>(&[0.0, 0.3125, 0.1875, 0.0]);
    let mut r = conv::<T>(&[1.1875, 2.3125]);
    let mut q = conv::<T>(&[0.9375, 1.6875]);
    let mut v = conv::<T>(&[0.000_122_070_312_5, 0.000_244_140_625]);
    let mut delta = conv::<T>(&[14300.0, 18700.0]);
    if ideal {
        a.fill(T::from_f64(0.0));
        r.fill(T::from_f64(1.0));
        q.fill(T::from_f64(1.0));
        delta.fill(T::from_f64(0.0));
        v.fill(T::from_f64(0.000_122_070_312_5));
    }
    if reverse {
        a.reverse();
        alpha.reverse();
        r.reverse();
        q.reverse();
        v.reverse();
        delta.reverse();
    }
    let interaction = Interaction::new(2, &a, &[], &[], &[]).unwrap();
    let mut work = [0.0; 64];
    let mut out = vec![T::from_f64(0.0); if matrix { 4 } else { 2 }];
    if matrix {
        match id {
            1 => nrtl_ln_gamma_dn(&interaction, &alpha, t, x, &mut work, &mut out),
            2 => uniquac_ln_gamma_dn(&r, &q, &interaction, t, x, &mut work, &mut out),
            5 => regular_ln_gamma_dn(&v, &delta, t, x, &mut out),
            _ => regular_flory_huggins_ln_gamma_dn(&v, &delta, t, x, &mut out),
        }
        .unwrap();
        return out;
    }
    let g = match id {
        0 => {
            wilson_ln_gamma(&interaction, t, x, &mut work, &mut out).unwrap();
            wilson_gibbs_excess(&interaction, t, x).unwrap()
        }
        1 => {
            nrtl_ln_gamma(&interaction, &alpha, t, x, &mut work, &mut out).unwrap();
            nrtl_gibbs_excess(&interaction, &alpha, t, x).unwrap()
        }
        2 => {
            uniquac_ln_gamma(&r, &q, &interaction, t, x, &mut work, &mut out).unwrap();
            uniquac_gibbs_excess(&r, &q, &interaction, t, x).unwrap()
        }
        3 | 4 => {
            let nu = conv::<T>(if reverse {
                &[2.0, 0.0, 0.0, 1.0]
            } else {
                &[1.0, 0.0, 0.0, 2.0]
            });
            let groups = Groups::new(2, 2, &r, &q, &[0, 1], &nu).unwrap();
            // Group axes are reversed with geometry/interactions; counts above reverse both axes.
            if id == 3 {
                unifac_ln_gamma(&groups, &interaction, t, x, &mut work, &mut out).unwrap();
                unifac_gibbs_excess(&groups, &interaction, t, x, &mut work).unwrap()
            } else {
                unifac_dortmund_ln_gamma(&groups, &interaction, t, x, &mut work, &mut out).unwrap();
                unifac_dortmund_gibbs_excess(&groups, &interaction, t, x, &mut work).unwrap()
            }
        }
        5 => {
            regular_ln_gamma(&v, &delta, t, x, &mut out).unwrap();
            regular_gibbs_excess(&v, &delta, t, x).unwrap()
        }
        6 => {
            regular_flory_huggins_ln_gamma(&v, &delta, t, x, &mut out).unwrap();
            regular_flory_huggins_gibbs_excess(&v, &delta, t, x).unwrap()
        }
        _ => {
            return binary_model(id, x, reverse, ideal);
        }
    };
    out.push(g);
    out
}
fn close(actual: f64, expected: f64, eps: f64, k: f64) {
    let bound = k * eps * expected.abs().max(1.0);
    assert!(
        (actual - expected).abs() <= bound,
        "{actual:e} != {expected:e}; bound {bound:e}"
    );
}
fn model_bound(id: usize, matrix: bool) -> f64 {
    // Minimum of the activity and Gibbs key bounds; matrix keys use 256 eps.
    if matrix {
        256.0
    } else {
        [16.0, 16.0, 128.0, 32.0, 16.0, 16.0, 16.0, 16.0, 16.0][id]
    }
}
fn invariants<T: Float>() {
    let eps = T::EPSILON.to_f64();
    for id in 0..9 {
        for amount in [0.1875, 0.34375, 0.71875] {
            let x = conv::<T>(&[amount, 1.0 - amount]);
            let y = model(id, &x, T::from_f64(323.0), false, false, false);
            let doubled: Vec<T> = x.iter().map(|v| T::from_f64(v.to_f64() * 2.0)).collect();
            let z = model(id, &doubled, T::from_f64(323.0), false, false, false);
            for (a, b) in y.iter().zip(z) {
                assert_eq!(
                    a.to_f64().to_bits(),
                    b.to_f64().to_bits(),
                    "scale model {id}"
                );
            }
            let perm = model(id, &[x[1], x[0]], T::from_f64(323.0), true, false, false);
            for (a, b) in y.iter().zip([perm[1], perm[0], perm[2]]) {
                close(a.to_f64(), b.to_f64(), eps, model_bound(id, false));
            }
            if [0, 1, 2, 5, 6, 7, 8].contains(&id) {
                for value in model(id, &x, T::from_f64(323.0), false, true, false) {
                    close(value.to_f64(), 0.0, eps, model_bound(id, false));
                }
            }
        }
        for x in [[0.0, 1.0], [1.0, 0.0], [1e-25, 1.0], [1.0, 1e-25]] {
            let y = model(id, &conv::<T>(&x), T::from_f64(323.0), false, false, false);
            assert!(y.iter().all(|v| v.to_f64().is_finite()));
            if x[0] == 0.0 || x[1] == 0.0 {
                let present = usize::from(x[1] != 0.0);
                close(y[present].to_f64(), 0.0, eps, model_bound(id, false));
                close(y[2].to_f64(), 0.0, eps, model_bound(id, false));
            }
        }
    }
}
#[test]
// Given fresh interior/endpoint inputs, when scaled, permuted or idealized, then the model identities hold.
fn fresh_model_scale_permutation_pure_and_ideal_limits() {
    invariants::<f64>();
    invariants::<f32>();
}
#[test]
// Given interior inputs, when independent central differences are refined, then Gibbs-Duhem holds.
fn fresh_gibbs_duhem_with_step_refinement() {
    for id in 0..9 {
        for x in [0.21875, 0.40625, 0.6875] {
            let residual = |h: f64| {
                let plus = model(id, &[x + h, 1.0 - x - h], 331.0, false, false, false);
                let minus = model(id, &[x - h, 1.0 - x + h], 331.0, false, false, false);
                (x * (plus[0] - minus[0]) + (1.0 - x) * (plus[1] - minus[1])) / (2.0 * h)
            };
            let (coarse, fine) = (residual(0.001), residual(0.0005));
            // Central difference truncation is O(h^2); Richardson cancels its leading term.
            let truncation = (coarse - fine).abs() / 3.0;
            assert!(
                fine.abs() <= 1.1 * truncation + 2e-10,
                "model {id}: {coarse}, {fine}"
            );
            assert!(((4.0 * fine - coarse) / 3.0).abs() < 2e-9, "model {id}");
        }
    }
}
fn matrix_properties<T: Float>() {
    let eps = T::EPSILON.to_f64();
    for id in [1, 2, 5, 6] {
        for x in [0.21875, 0.40625, 0.6875] {
            let amounts = conv::<T>(&[x, 1.0 - x]);
            let d = model(id, &amounts, T::from_f64(331.0), false, false, true);
            close(d[1].to_f64(), d[2].to_f64(), eps, 256.0);
            let perm = model(
                id,
                &[amounts[1], amounts[0]],
                T::from_f64(331.0),
                true,
                false,
                true,
            );
            let doubled = conv::<T>(&[2.0 * x, 2.0 * (1.0 - x)]);
            let scaled = model(id, &doubled, T::from_f64(331.0), false, false, true);
            for i in 0..4 {
                close(d[i].to_f64(), perm[3 - i].to_f64(), eps, 256.0);
                assert_eq!(d[i].to_f64().to_bits(), scaled[i].to_f64().to_bits());
            }
            for i in 0..2 {
                close(
                    x * d[2 * i].to_f64() + (1.0 - x) * d[2 * i + 1].to_f64(),
                    0.0,
                    eps,
                    256.0,
                );
                close(
                    x * d[i].to_f64() + (1.0 - x) * d[2 + i].to_f64(),
                    0.0,
                    eps,
                    256.0,
                );
            }
            for value in model(id, &amounts, T::from_f64(331.0), false, true, true) {
                close(value.to_f64(), 0.0, eps, 256.0);
            }
            // Independent activity differences use f64 to avoid differentiating rounded f32 outputs.
            for j in 0..2 {
                let h = 1e-5;
                let mut plus = [x, 1.0 - x];
                let mut minus = plus;
                plus[j] += h;
                minus[j] -= h;
                let p = model(id, &plus, 331.0, false, false, false);
                let m = model(id, &minus, 331.0, false, false, false);
                for i in 0..2 {
                    close(
                        (p[i] - m[i]) / (2.0 * h),
                        d[2 * i + j].to_f64(),
                        eps.max(1e-10),
                        256.0,
                    );
                }
            }
        }
    }
}
#[test]
// Given fresh derivative matrices, when axes and amount scale change, then symmetry and weighted null sums hold.
fn fresh_amount_derivative_matrix_properties() {
    matrix_properties::<f64>();
    matrix_properties::<f32>();
}
fn binary_sign_domains<T: Float>(xx: T) {
    use ricemath_activity::binary::{van_laar_ln_gamma_dx, van_laar_stability};
    for (aa, bb) in [(0.0, 0.0), (0.75, 1.25), (-0.75, -1.25)] {
        let (aa, bb) = (T::from_f64(aa), T::from_f64(bb));
        assert!(
            van_laar_ln_gamma(aa, bb, xx)
                .unwrap()
                .iter()
                .all(|v| v.to_f64().is_finite())
        );
        assert!(
            van_laar_gibbs_excess(aa, bb, xx)
                .unwrap()
                .to_f64()
                .is_finite()
        );
        assert!(van_laar_ln_gamma_dx(aa, bb, xx).is_ok());
        assert!(van_laar_stability(aa, bb, xx).is_ok());
    }
    for (aa, bb) in [(0.0, 1.0), (1.0, 0.0), (-1.0, 1.0), (1.0, -1.0)] {
        let (aa, bb) = (T::from_f64(aa), T::from_f64(bb));
        invalid!("a21"; van_laar_ln_gamma(aa,bb,xx),van_laar_gibbs_excess(aa,bb,xx),van_laar_ln_gamma_dx(aa,bb,xx),van_laar_stability(aa,bb,xx));
    }
}
fn binary_properties<T: Float>() {
    use ricemath_activity::binary::{
        margules_ln_gamma_dx, margules_stability, van_laar_ln_gamma_dx, van_laar_stability,
    };
    let eps = T::EPSILON.to_f64();
    let (a, b) = (T::from_f64(0.8125), T::from_f64(1.1875));
    for x in [0.0, 0.21875, 0.5625, 1.0] {
        let xx = T::from_f64(x);
        for (d, stability) in [
            (
                margules_ln_gamma_dx(a, b, xx).unwrap(),
                margules_stability(a, b, xx).unwrap(),
            ),
            (
                van_laar_ln_gamma_dx(a, b, xx).unwrap(),
                van_laar_stability(a, b, xx).unwrap(),
            ),
        ] {
            close(
                x * d[0].to_f64() + (1.0 - x) * d[1].to_f64(),
                0.0,
                eps,
                16.0,
            );
            close(stability.to_f64(), 1.0 + x * d[0].to_f64(), eps, 16.0);
        }
        let zero = T::from_f64(0.0);
        assert!(
            van_laar_ln_gamma_dx(zero, zero, xx)
                .unwrap()
                .iter()
                .all(|v| v.to_f64() == 0.0)
        );
        assert_eq!(van_laar_stability(zero, zero, xx).unwrap().to_f64(), 1.0);
        binary_sign_domains(xx);
        let equal = margules_ln_gamma(a, a, xx).unwrap();
        let swapped = margules_ln_gamma(a, a, T::from_f64(1.0 - x)).unwrap();
        close(equal[0].to_f64(), swapped[1].to_f64(), eps, 16.0);
    }
    assert_eq!(
        margules_ln_gamma(a, b, T::from_f64(0.0)).unwrap()[0].to_f64(),
        a.to_f64()
    );
    assert_eq!(
        margules_ln_gamma(a, b, T::from_f64(1.0)).unwrap()[1].to_f64(),
        b.to_f64()
    );
    close(
        margules_stability(a, a, T::from_f64(0.5)).unwrap().to_f64(),
        1.0 - a.to_f64() / 2.0,
        eps,
        16.0,
    );
    let outside = if T::MANTISSA_DIGITS == 53 {
        [
            f64::from_bits(1 << 63 | 1),
            f64::from_bits(1.0_f64.to_bits() + 1),
        ]
    } else {
        [
            f64::from(f32::from_bits(1 << 31 | 1)),
            f64::from(f32::from_bits(1.0_f32.to_bits() + 1)),
        ]
    };
    for x in outside {
        let x = T::from_f64(x);
        invalid!("x1"; margules_ln_gamma(a,b,x),margules_gibbs_excess(a,b,x),van_laar_ln_gamma(a,b,x),van_laar_gibbs_excess(a,b,x),margules_ln_gamma_dx(a,b,x),van_laar_ln_gamma_dx(a,b,x),margules_stability(a,b,x),van_laar_stability(a,b,x));
    }
}
#[test]
// Given signed binary parameters and endpoint/interior fractions, when evaluated, then domain and derivative identities hold.
fn binary_edges_dilution_and_derivative_identities() {
    binary_properties::<f64>();
    binary_properties::<f32>();
}
fn ideal<T: Float>() -> impl FnMut(&[T], &mut [T]) -> Result<(), Error> {
    |_, lg| {
        lg.fill(T::from_f64(0.0));
        Ok(())
    }
}
fn ideal_dew_start<T: Float>(x: [f64; 2]) {
    let eps = T::EPSILON.to_f64();
    // Independent dew-start round trip, rather than only using vapor from bubble.
    let mut liquid = conv::<T>(&x);
    let mut vapor = conv::<T>(&x);
    let mut work = conv::<T>(&x);
    let pd = dew_pressure(
        &conv::<T>(&[31.0, 83.0]),
        &conv::<T>(&x),
        ideal(),
        &mut work,
        &mut liquid,
    )
    .unwrap();
    close(
        bubble_pressure(&conv::<T>(&[31.0, 83.0]), &liquid, ideal(), &mut vapor)
            .unwrap()
            .to_f64(),
        pd.to_f64(),
        eps,
        16.0,
    );
    for i in 0..2 {
        close(vapor[i].to_f64(), x[i], T::EPSILON.to_f64(), 16.0);
    }
}
fn ideal_vle_scaling<T: Float>(x: [f64; 2], p: T, y: &[T]) {
    let eps = T::EPSILON.to_f64();
    let mut work = conv::<T>(&x);
    let mut liquid = work.clone();
    let mut vapor = work.clone();
    close(p.to_f64(), x[0] * 31.0 + x[1] * 83.0, eps, 16.0);
    let harmonic = 1.0 / (x[0] / 31.0 + x[1] / 83.0);
    close(
        dew_pressure(
            &conv::<T>(&[31.0, 83.0]),
            &conv::<T>(&x),
            ideal(),
            &mut work,
            &mut liquid,
        )
        .unwrap()
        .to_f64(),
        harmonic,
        eps,
        1024.0,
    );
    assert!((31.0..=83.0).contains(&p.to_f64()));
    let doubled = conv::<T>(&[62.0, 166.0]);
    close(
        bubble_pressure(&doubled, &conv::<T>(&x), ideal(), &mut vapor)
            .unwrap()
            .to_f64(),
        2.0 * p.to_f64(),
        eps,
        16.0,
    );
    for i in 0..2 {
        close(vapor[i].to_f64(), y[i].to_f64(), eps, 16.0);
    }
    close(
        dew_pressure(&doubled, &conv::<T>(&x), ideal(), &mut work, &mut liquid)
            .unwrap()
            .to_f64(),
        2.0 * harmonic,
        eps,
        1024.0,
    );
    assert!(
        bubble_pressure(
            &conv::<T>(&[32.0, 83.0]),
            &conv::<T>(&x),
            ideal(),
            &mut vapor
        )
        .unwrap()
        .to_f64()
            >= p.to_f64()
    );
}
fn vle_properties<T: Float>() {
    let eps = T::EPSILON.to_f64();
    for x in [[0.21875, 0.78125], [0.5625, 0.4375], [0.0, 1.0], [1.0, 0.0]] {
        let amounts = conv::<T>(&x);
        let psat = conv::<T>(&[31.0, 83.0]);
        for nonideal in [false, true] {
            let callback = |xx: &[T], lg: &mut [T]| {
                if nonideal {
                    let s = xx[0].to_f64() + xx[1].to_f64();
                    lg.copy_from_slice(&margules_ln_gamma(
                        T::from_f64(0.25),
                        T::from_f64(0.375),
                        T::from_f64(xx[0].to_f64() / s),
                    )?);
                } else {
                    lg.fill(T::from_f64(0.0));
                }
                Ok(())
            };
            let mut y = amounts.clone();
            let mut liquid = amounts.clone();
            let mut work = amounts.clone();
            let p = bubble_pressure(&psat, &amounts, callback, &mut y).unwrap();
            let pd = dew_pressure(&psat, &y, callback, &mut work, &mut liquid).unwrap();
            close(pd.to_f64(), p.to_f64(), eps, 1024.0);
            let mut vapor = amounts.clone();
            close(
                bubble_pressure(&psat, &liquid, callback, &mut vapor)
                    .unwrap()
                    .to_f64(),
                pd.to_f64(),
                eps,
                16.0,
            );
            for i in 0..2 {
                close(liquid[i].to_f64(), x[i], eps, 1024.0);
                close(vapor[i].to_f64(), y[i].to_f64(), eps, 1024.0);
                if x[i] == 0.0 {
                    assert_eq!(y[i].to_f64(), 0.0);
                    assert_eq!(liquid[i].to_f64(), 0.0);
                }
            }
            for phase in [&y, &liquid] {
                assert!(phase.iter().all(|v| v.to_f64() >= 0.0));
                close(phase.iter().map(|v| v.to_f64()).sum(), 1.0, eps, 16.0);
            }
            let mut lg = amounts.clone();
            callback(&amounts, &mut lg).unwrap();
            for i in 0..2 {
                close(
                    y[i].to_f64() * p.to_f64(),
                    x[i] * libm::exp(lg[i].to_f64()) * psat[i].to_f64(),
                    eps,
                    16.0,
                );
            }
            if !nonideal {
                ideal_vle_scaling(x, p, &y);
            }
        }
        ideal_dew_start::<T>(x);
    }
}
#[test]
// Given ideal and weakly nonideal mixtures, when solved in both directions, then phase and pressure identities hold.
fn vle_fresh_round_trips_means_and_scaling() {
    vle_properties::<f64>();
    vle_properties::<f32>();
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
            let x = if calls % 2 == 0 {
                [0.25, 0.75]
            } else {
                [0.75, 0.25]
            };
            for i in 0..2 {
                lg[i] = libm::log(0.5 / x[i]);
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
    let mut small = [0.0_f32; 2];
    assert!(matches!(
        bubble_pressure(
            &[f32::MAX; 2],
            &[0.3, 0.7],
            |_, lg| {
                lg.fill(1.0);
                Ok(())
            },
            &mut small
        ),
        Err(Error::NoValue { .. })
    ));
    assert!(
        bubble_pressure(
            &[f64::from(f32::MAX); 2],
            &[0.3, 0.7],
            |_, lg| {
                lg.fill(1.0);
                Ok(())
            },
            &mut out
        )
        .unwrap()
        .is_finite()
    );
}
#[test]
// Given valid/invalid composition boundaries, when models evaluate, then named errors and finite limits result.
fn composition_domains_and_strong_interaction_edges() {
    let cases = common::cases();
    for row in fresh()
        .iter()
        .filter(|r| r.i == 0 && r.key.ends_with("_ln_gamma") && r.x.len() > 1)
    {
        let c = &cases[&row.case];
        let mut bad = row.x.clone();
        for x in [
            Vec::new(),
            vec![0.0; bad.len()],
            {
                bad[0] = -0.1;
                bad.clone()
            },
            {
                bad.fill(f64::MAX);
                bad.clone()
            },
        ] {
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
            ] {
                if a[1] > 0.0 {
                    assert!(matches!(result, Err(Error::NoValue { .. })));
                } else {
                    result.unwrap();
                }
            }
            for result in [
                wilson_gibbs_excess(&interaction, 317.0, &x),
                uniquac_gibbs_excess(&[20.0, 1.0], &[1.3, 0.9], &interaction, 317.0, &x),
            ] {
                if a[1] > 0.0 {
                    assert!(matches!(result, Err(Error::NoValue { .. })));
                } else {
                    assert!(result.unwrap().is_finite());
                }
            }
        }
    }
    let single = Interaction::<f64>::new(1, &[], &[], &[], &[]).unwrap();
    wilson_ln_gamma(&single, 317.0, &[3.0], &mut work, &mut out[..1]).unwrap();
    assert_eq!(out[0], 0.0);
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
        let a = if m == 1 {
            &[][..]
        } else {
            &[0.0, 0.37, -0.21, 0.0][..]
        };
        let b = if m == 1 {
            &[][..]
        } else {
            &[0.0, 31.0, -17.0, 0.0][..]
        };
        let f = if m == 1 {
            &[][..]
        } else {
            &[0.0, 0.0002, -0.0001, 0.0][..]
        };
        let psi = Interaction::new(m, a, b, &[], f).unwrap();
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
// Given exactly promoted f32 inputs near cancellation, when evaluated, then every model rounds the f64 result once.
fn model_f32_rounds_once_near_zero() {
    for id in 0..9 {
        for x in [
            [0.5_f32, 0.5],
            [1.0, f32::from_bits(1)],
            [f32::from_bits(1), 1.0],
        ] {
            let single = model(id, &x, 323.0_f32, false, false, false);
            let double = model(id, &x.map(f64::from), 323.0_f64, false, false, false);
            for (a, b) in single.iter().zip(double) {
                assert_eq!(a.to_bits(), f32::from_f64(b).to_bits(), "model {id}");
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
    invalid!("psat"; bubble_pressure(&[],&[],ideal(),&mut out),dew_pressure(&[],&[],ideal(),&mut [],&mut out));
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
            invalid!("psat"; bubble_pressure(&geometry,&[1.0,2.0],ideal(),&mut out));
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
