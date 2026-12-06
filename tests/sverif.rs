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

fn groups_of<T: Float>(c: &Case) -> Result<(Vec<T>, Vec<T>, Vec<usize>, Vec<T>), Error> {
    Ok((
        conv(&c.get("R")),
        conv(&c.get("Q")),
        c.get("main"),
        conv(&c.get("nu")),
    ))
}

/// Evaluate the function `key` for the case `c`: the outputs as a vector.
fn eval<T: Float>(key: &str, c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let zero = T::from_f64(0.0);
    let gibbs = key.ends_with("gibbs_excess");
    let ab = |c: &Case| (conv::<T>(&c.get("a12"))[0], conv::<T>(&c.get("a21"))[0]);
    let vd = |c: &Case| (conv::<T>(&c.get("v")), conv::<T>(&c.get("delta")));
    if key.starts_with("margules") || key.starts_with("van_laar") {
        let (a, b) = ab(c);
        return Ok(match key {
            "margules_ln_gamma" => margules_ln_gamma(a, b, x[0])?.to_vec(),
            "margules_gibbs_excess" => vec![margules_gibbs_excess(a, b, x[0])?],
            "van_laar_ln_gamma" => van_laar_ln_gamma(a, b, x[0])?.to_vec(),
            _ => vec![van_laar_gibbs_excess(a, b, x[0])?],
        });
    }
    if key.starts_with("regular") {
        let (v, d) = vd(c);
        let mut out = vec![zero; len_of(c, "out").unwrap_or(v.len())];
        let fh = key.contains("flory");
        return Ok(match (fh, gibbs) {
            (false, true) => vec![regular_gibbs_excess(&v, &d, t, x)?],
            (true, true) => vec![regular_flory_huggins_gibbs_excess(&v, &d, t, x)?],
            (false, false) => {
                regular_ln_gamma(&v, &d, t, x, &mut out)?;
                out
            }
            (true, false) => {
                regular_flory_huggins_ln_gamma(&v, &d, t, x, &mut out)?;
                out
            }
        });
    }
    if key.ends_with("_pressure") {
        let n = c.get::<usize>("n")[0];
        let [a, b, e, f] = tables::<T>(c);
        let lambda = Interaction::new(n, &a, &b, &e, &f)?;
        let psat = conv::<T>(&c.get("psat"));
        let mut w = vec![0.0; n];
        let gamma = |xx: &[T], lg: &mut [T]| wilson_ln_gamma(&lambda, t, xx, &mut w, lg);
        let mut out = vec![zero; len_of(c, "out").unwrap_or(n)];
        let p = if key == "dew_pressure" {
            let mut work = vec![zero; len_of(c, "work").unwrap_or(n)];
            dew_pressure(&psat, x, gamma, &mut work, &mut out)?
        } else {
            bubble_pressure(&psat, x, gamma, &mut out)?
        };
        out.insert(0, p);
        return Ok(out);
    }
    let n = c.get::<usize>("n")[0];
    if key.starts_with("unifac") {
        let m = c.get::<usize>("m")[0];
        let (r, q, main, nu) = groups_of::<T>(c)?;
        let groups = Groups::new(n, m, &r, &q, &main, &nu)?;
        let [a, b, e, f] = tables::<T>(c);
        let psi = Interaction::new(len_of(c, "pm").unwrap_or(m), &a, &b, &e, &f)?;
        let mut work = vec![0.0; len_of(c, "work").unwrap_or(unifac_work_len(n, r.len()))];
        let mut out = vec![zero; len_of(c, "out").unwrap_or(n)];
        let dortmund = key.starts_with("unifac_dortmund");
        return Ok(match (dortmund, gibbs) {
            (false, true) => vec![unifac_gibbs_excess(&groups, &psi, t, x, &mut work)?],
            (true, true) => vec![unifac_dortmund_gibbs_excess(
                &groups, &psi, t, x, &mut work,
            )?],
            (false, false) => {
                unifac_ln_gamma(&groups, &psi, t, x, &mut work, &mut out)?;
                out
            }
            (true, false) => {
                unifac_dortmund_ln_gamma(&groups, &psi, t, x, &mut work, &mut out)?;
                out
            }
        });
    }
    let [a, b, e, f] = tables::<T>(c);
    let tau = Interaction::new(n, &a, &b, &e, &f)?;
    let mut out = vec![zero; len_of(c, "out").unwrap_or(n)];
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
            let same_t = (fixture.t as f32).to_bits() == (r.t as f32).to_bits();
            let same_x = fixture.x.len() == r.x.len()
                && fixture
                    .x
                    .iter()
                    .zip(&r.x)
                    .all(|(a, b)| (*a as f32) == (*b as f32));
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
    let x = vec![1.0 / n as f64; n];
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
