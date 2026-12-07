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
    /// The bound `k * eps * scale` of each output of a value row, unchanged from the fixture.
    bounds: HashMap<RowKey, Vec<f64>>,
}

/// The key of a call: the function, the case, the bits of `t` and of `x`.
type RowKey = (String, usize, u64, Vec<u64>);

fn bits(a: &[f64]) -> Vec<u64> {
    a.iter().map(|v| v.to_bits()).collect()
}

fn key_of(r: &common::Row) -> RowKey {
    (r.key.clone(), r.case, r.t.to_bits(), bits(&r.x))
}

impl Oracle {
    fn new<T: Float>() -> Self {
        let mut map: HashMap<_, Result<Vec<f64>, String>> = HashMap::new();
        let mut bounds: HashMap<RowKey, Vec<f64>> = HashMap::new();
        let eps = T::EPSILON.to_f64();
        for r in common::rows::<T>() {
            let key = key_of(&r);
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
                    let b = bounds.entry(key_of(&r)).or_default();
                    if b.len() <= i {
                        b.resize(i + 1, 0.0);
                    }
                    b[i] = r.k * eps * r.scale;
                }
                (None, None) => panic!("{r:?}"),
            }
        }
        Self { map, bounds }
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

/// A wrong behavior of the oracle (a mutant) for the sweeps below.
#[derive(Clone, Copy)]
enum Mutant {
    /// Move each output by `factor` times its own bound (scale 0: unchanged below 1, else `factor` ulp of 1).
    Shift { factor: f64, zero_only: bool },
    /// Reverse the outputs.
    Swap,
    /// Turn `InvalidInput` into `NoValue` and `NoValue` into `InvalidInput`.
    WrongError,
    /// Give a value where an error is due.
    ValueForError,
}

impl Oracle {
    fn mutant<T: Float>(
        &self,
        m: Mutant,
        key: &str,
        c: usize,
        t: T,
        x: &[T],
    ) -> Result<Vec<T>, Error> {
        let xs: Vec<f64> = x.iter().map(|v| v.to_f64()).collect();
        let k = (key.to_string(), c, t.to_f64().to_bits(), bits(&xs));
        let exact = self.get(key, c, t, x);
        match (m, exact) {
            (Mutant::Shift { factor, zero_only }, Ok(v)) => {
                if zero_only && !xs.contains(&0.0) {
                    return Ok(v);
                }
                let o = match self.map.get(&k) {
                    Some(Ok(o)) => o,
                    _ => panic!("{key}: no value row"),
                };
                let unit = T::EPSILON.to_f64();
                Ok(o.iter()
                    .zip(&self.bounds[&k])
                    .map(|(o, b)| {
                        // A scale-0 row (an exact zero fraction) has bound 0: inside keeps it
                        // exact, outside moves it by `factor` ulp of 1.
                        let step = if *b > 0.0 {
                            *b
                        } else if factor >= 1.0 {
                            unit * o.abs().max(1.0)
                        } else {
                            0.0
                        };
                        T::from_f64(o + factor * step)
                    })
                    .collect())
            }
            (Mutant::Swap, Ok(mut v)) => {
                v.reverse();
                Ok(v)
            }
            (Mutant::WrongError, Err(Error::InvalidInput { .. })) => {
                Err(Error::NoValue { reason: "mutant" })
            }
            (Mutant::WrongError, Err(_)) => Err(Error::InvalidInput {
                name: "x",
                reason: "mutant",
            }),
            (Mutant::ValueForError, Err(_)) => Ok(vec![T::from_f64(0.0); 8]),
            (_, exact) => exact,
        }
    }
}

/// True when the replay helper rejects the mutant for `key` with its `failed rows` list.
fn rejected<T: Float>(oracle: &Oracle, m: Mutant, key: &str) -> bool {
    let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        common::replay::<T, _>(key, |c, t, x| oracle.mutant::<T>(m, key, c.id(), t, x));
    }));
    run.is_err_and(|p| {
        p.downcast_ref::<String>()
            .is_some_and(|s| s.contains("failed rows"))
    })
}

/// The keys with at least one row that `pick` selects, sorted.
fn keys_with<T: Float>(pick: impl Fn(&common::Row) -> bool) -> Vec<String> {
    let mut keys: Vec<String> = common::rows::<T>()
        .into_iter()
        .filter(pick)
        .map(|r| r.key)
        .collect();
    keys.sort();
    keys.dedup();
    keys
}

/// Runs mutant `m` over every key that `pick` selects; returns the keys whose replay passed
/// (`want_reject`: the keys it did not reject).
fn sweep<T: Float>(
    m: Mutant,
    pick: impl Fn(&common::Row) -> bool,
    want_reject: bool,
) -> (usize, Vec<String>) {
    let start = std::time::Instant::now();
    let oracle = Oracle::new::<T>();
    let keys = keys_with::<T>(pick);
    let wrong = keys
        .iter()
        .filter(|k| rejected::<T>(&oracle, m, k) != want_reject)
        .cloned()
        .collect();
    assert!(
        start.elapsed().as_secs_f64() < 5.0,
        "sweep over five seconds"
    );
    (keys.len(), wrong)
}

fn zero_fraction(r: &common::Row) -> bool {
    r.error.is_none() && r.x.contains(&0.0)
}

fn bounds_are_tight<T: Float>() {
    // Half a bound inside is accepted for every key; two bounds outside fails for every key.
    let inside = sweep::<T>(
        Mutant::Shift {
            factor: 0.5,
            zero_only: false,
        },
        |r| r.error.is_none(),
        false,
    );
    assert_eq!(inside, (20, vec![]));
    let outside = sweep::<T>(
        Mutant::Shift {
            factor: 2.0,
            zero_only: false,
        },
        |r| r.error.is_none(),
        true,
    );
    assert_eq!(outside, (20, vec![]));
    // Only the exact-zero fraction rows move, by two bounds: still rejected.
    let (n, missed) = sweep::<T>(
        Mutant::Shift {
            factor: 2.0,
            zero_only: true,
        },
        zero_fraction,
        true,
    );
    assert!(n >= 10, "exact-zero fraction rows cover {n} keys");
    assert_eq!(missed, Vec::<String>::new());
}

#[test]
// Given declared bounds, when each output moves by 0.5 or 2 bounds, then the helper accepts or rejects it (f64).
fn every_key_bound_is_tight_and_zero_fractions_are_checked_f64() {
    bounds_are_tight::<f64>();
}

#[test]
// Given declared bounds, when each output moves by 0.5 or 2 bounds, then the helper accepts or rejects it (f32).
fn every_key_bound_is_tight_and_zero_fractions_are_checked_f32() {
    bounds_are_tight::<f32>();
}

fn wrong_errors_and_swaps<T: Float>() {
    let (n, missed) = sweep::<T>(Mutant::WrongError, |r| r.error.is_some(), true);
    assert!(n >= 18 && missed.is_empty(), "{n} {missed:?}");
    let (n, missed) = sweep::<T>(Mutant::ValueForError, |r| r.error.is_some(), true);
    assert!(n >= 18 && missed.is_empty(), "{n} {missed:?}");
    let (n, missed) = sweep::<T>(
        Mutant::Swap,
        |r| r.error.is_none() && r.i.is_some_and(|i| i > 0),
        true,
    );
    assert!(n >= 10 && missed.is_empty(), "{n} {missed:?}");
}

#[test]
// Given error and multi-output rows, when errors are swapped or outputs reversed, then every key fails (f64).
fn every_key_rejects_wrong_errors_and_swapped_outputs_f64() {
    wrong_errors_and_swaps::<f64>();
}

#[test]
// Given error and multi-output rows, when errors are swapped or outputs reversed, then every key fails (f32).
fn every_key_rejects_wrong_errors_and_swapped_outputs_f32() {
    wrong_errors_and_swaps::<f32>();
}
