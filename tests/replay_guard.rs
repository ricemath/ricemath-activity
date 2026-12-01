//! The replay helper accepts the oracle and rejects wrong results: each `should_panic` test
//! gives the helper a broken result and expects the panic with the list of failed rows. The
//! accept tests feed the helper the fixture values themselves (no function of the crate), so
//! they prove that the bounds of the fixtures hold for exact data, for every function of the
//! plan.

mod common;

use std::collections::HashMap;

use common::{Case, conv};
use ricemath_activity::wilson::{wilson_gibbs_excess, wilson_ln_gamma};
use ricemath_activity::{Error, Float, Interaction};

fn lambda_call<T: Float>(c: &Case, t: T, x: &[T], scale: f64) -> Result<Vec<T>, Error> {
    let n = c.get::<usize>("n")[0];
    let [a, b, e, f] = ["a", "b", "e", "f"].map(|name| conv::<T>(&c.get(name)));
    let lambda = Interaction::new(n, &a, &b, &e, &f)?;
    let mut work = vec![0.0; c.get::<usize>("work").first().copied().unwrap_or(n)];
    let mut out = vec![T::from_f64(0.0); c.get::<usize>("out").first().copied().unwrap_or(n)];
    wilson_ln_gamma(&lambda, t, x, &mut work, &mut out)?;
    Ok(out
        .into_iter()
        .map(|v| T::from_f64(v.to_f64() * scale))
        .collect())
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_off_by_a_small_factor() {
    common::replay::<f64, _>("wilson_ln_gamma", |c, t, x| {
        lambda_call(c, t, x, 1.0 + 1e-12)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_f32_value_off_by_a_small_factor() {
    common::replay::<f32, _>("wilson_ln_gamma", |c, t, x| {
        lambda_call(c, t, x, 1.0 + 1e-5)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_swapped_outputs() {
    common::replay::<f64, _>("wilson_ln_gamma", |c, t, x| {
        lambda_call(c, t, x, 1.0).map(|mut v| {
            v.reverse();
            v
        })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_name() {
    common::replay::<f64, _>("wilson_ln_gamma", |c, t, x| {
        lambda_call(c, t, x, 1.0).map_err(|e| match e {
            Error::InvalidInput { .. } => Error::InvalidInput {
                name: "other",
                reason: "test",
            },
            other => other,
        })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_where_an_error_is_due() {
    common::replay::<f64, _>("wilson_gibbs_excess", |c, _t, x| {
        let n = c.get::<usize>("n")[0];
        let lambda = Interaction::<f64>::new(n.max(1), &[], &[], &[], &[])?;
        Ok(vec![wilson_gibbs_excess(&lambda, 300.0, x).unwrap_or(0.0)])
    });
}

/// The oracle of one fixture file: the outputs or the error of each row, by the key, the case
/// and the bits of `t` and `x`.
struct Oracle {
    map: HashMap<RowKey, Result<Vec<f64>, String>>,
}

/// The key of a call: the function, the case, the bits of `t` and of `x`.
type RowKey = (String, usize, u64, Vec<u64>);

fn bits(a: &[f64]) -> Vec<u64> {
    a.iter().map(|v| v.to_bits()).collect()
}

impl Oracle {
    fn new<T: Float>() -> Self {
        let mut map: HashMap<_, Result<Vec<f64>, String>> = HashMap::new();
        for r in common::rows::<T>() {
            let key = (r.key.clone(), r.case, r.t.to_bits(), bits(&r.x));
            match (&r.error, r.i) {
                (Some(e), _) => {
                    map.insert(key, Err(e.clone()));
                }
                (None, Some(i)) => {
                    let entry = map.entry(key).or_insert_with(|| Ok(Vec::new()));
                    if let Ok(v) = entry {
                        if v.len() <= i {
                            v.resize(i + 1, f64::NAN);
                        }
                        v[i] = r.o;
                    }
                }
                (None, None) => panic!("{r:?}"),
            }
        }
        Self { map }
    }

    fn get<T: Float>(&self, key: &str, c: usize, t: T, x: &[T]) -> Result<Vec<T>, Error> {
        let xs: Vec<f64> = x.iter().map(|v| v.to_f64()).collect();
        let k = (key.to_string(), c, t.to_f64().to_bits(), bits(&xs));
        match self.map.get(&k) {
            Some(Ok(v)) => Ok(conv::<T>(v)),
            Some(Err(e)) => match e.strip_prefix("InvalidInput:") {
                Some(n) => Err(Error::InvalidInput {
                    name: NAMES.iter().find(|m| **m == n).copied().unwrap_or("?"),
                    reason: "fixture",
                }),
                None => Err(Error::NoValue { reason: "fixture" }),
            },
            None => panic!("{key}: no row for case {c} t {t:?} x {xs:?}"),
        }
    }
}

/// The argument names of the error rows.
const NAMES: [&str; 23] = [
    "a", "a12", "a21", "alpha", "b", "delta", "e", "f", "m", "main", "n", "nu", "out", "psat",
    "psi", "q", "r", "t", "v", "work", "x", "x1", "y",
];

fn helper_accepts_the_oracle<T: Float>() -> (usize, usize) {
    let oracle = Oracle::new::<T>();
    let mut keys: Vec<String> = common::rows::<T>().into_iter().map(|r| r.key).collect();
    keys.sort();
    keys.dedup();
    let mut total = (0, 0);
    for key in &keys {
        let (rows, errors) =
            common::replay::<T, _>(key, |c, t, x| oracle.get::<T>(key, c.id(), t, x)).counts();
        total = (total.0 + rows, total.1 + errors);
    }
    assert_eq!(keys.len(), 20);
    total
}

#[test]
fn helper_accepts_the_f64_oracle() {
    assert_eq!(helper_accepts_the_oracle::<f64>(), TOTAL_F64);
}

#[test]
fn helper_accepts_the_f32_oracle() {
    assert_eq!(helper_accepts_the_oracle::<f32>(), TOTAL_F32);
}

const TOTAL_F64: (usize, usize) = (2651, 292);
const TOTAL_F32: (usize, usize) = (2643, 296);
