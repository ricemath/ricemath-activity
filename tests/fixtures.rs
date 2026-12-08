//! Checks of the fixture files themselves: both files hold every function of the plan, the
//! value rows have a bound and the error rows have none, every row names a case, and the hard
//! cases of `PLAN.md` have rows.

mod common;

use common::{Case, Row, cases, conv, rows};
use ricemath_activity::wilson::wilson_gibbs_excess;
use ricemath_activity::{Error, Float, Interaction};

const PLAN: [&str; 20] = [
    "bubble_pressure",
    "dew_pressure",
    "margules_gibbs_excess",
    "margules_ln_gamma",
    "nrtl_gibbs_excess",
    "nrtl_ln_gamma",
    "regular_flory_huggins_gibbs_excess",
    "regular_flory_huggins_ln_gamma",
    "regular_gibbs_excess",
    "regular_ln_gamma",
    "unifac_dortmund_gibbs_excess",
    "unifac_dortmund_ln_gamma",
    "unifac_gibbs_excess",
    "unifac_ln_gamma",
    "uniquac_gibbs_excess",
    "uniquac_ln_gamma",
    "van_laar_gibbs_excess",
    "van_laar_ln_gamma",
    "wilson_gibbs_excess",
    "wilson_ln_gamma",
];

fn names<T: Float>() -> Vec<String> {
    let mut v: Vec<String> = rows::<T>().iter().map(|r| r.key.clone()).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn both_files_hold_the_plan() {
    assert_eq!(names::<f64>(), PLAN, "values.tsv");
    assert_eq!(names::<f32>(), PLAN, "values_f32.tsv");
}

fn check_bounds(all: &[Row]) {
    let known = cases();
    for r in all {
        assert!(known.contains_key(&r.case), "{r:?}");
        if r.error.is_none() {
            assert!(r.k >= 16.0 && r.i.is_some(), "{r:?}");
            assert!(r.scale >= r.o.abs(), "{r:?}");
        } else {
            assert!(r.o.is_nan() && r.k.is_nan() && r.i.is_none(), "{r:?}");
            let e = r.error.as_deref().unwrap_or("");
            assert!(e == "NoValue" || e.starts_with("InvalidInput:"), "{r:?}");
        }
    }
}

#[test]
fn value_rows_have_a_bound_and_error_rows_have_none() {
    check_bounds(rows::<f64>());
    check_bounds(rows::<f32>());
}

fn has(all: &[Row], key: &str, test: impl Fn(&Row) -> bool) -> bool {
    all.iter().any(|r| r.key == key && test(r))
}

/// The hard cases of `PLAN.md` have rows: infinite dilution (`x_i = 0`) and a pure
/// component in every model, amounts that do not sum to 1 (also 1e-20 and 1e20), one and six
/// components, an overflow of `exp(E)` (`NoValue`), the f32 overflow of a pressure, and the
/// error rows of the work and output slices.
#[test]
fn the_hard_cases_have_rows() {
    for all in [&rows::<f64>(), &rows::<f32>()] {
        for key in PLAN.iter().filter(|k| k.ends_with("_ln_gamma")) {
            assert!(
                has(all, key, |r| r.error.is_none() && r.x.contains(&0.0)),
                "{key}"
            );
        }
        for key in [
            "wilson_ln_gamma",
            "nrtl_ln_gamma",
            "uniquac_ln_gamma",
            "unifac_ln_gamma",
        ] {
            assert!(has(all, key, |r| r.x.first() >= Some(&1e19)), "{key}");
            assert!(has(all, key, |r| r.x.len() == 1), "{key}");
            assert!(has(all, key, |r| r.error.as_deref()
                == Some("InvalidInput:work")));
        }
        assert!(has(all, "wilson_ln_gamma", |r| r.x.len() == 6));
        assert!(has(all, "wilson_ln_gamma", |r| r.error.as_deref()
            == Some("NoValue")));
        assert!(has(all, "dew_pressure", |r| r.error.is_none()
            && r.x.contains(&0.0)));
    }
    let f32_rows = rows::<f32>();
    assert!(has(f32_rows, "bubble_pressure", |r| r.error.as_deref()
        == Some("NoValue")));
}

/// The rows of the seed function `wilson_gibbs_excess` replay (this also keeps every helper
/// of `tests/common/` in use in this test file).
#[test]
fn the_seed_rows_replay() {
    let f = |c: &Case, t: f64, x: &[f64]| -> Result<Vec<f64>, Error> {
        let n = c.get::<usize>("n")[0];
        let [a, b, e, g] = ["a", "b", "e", "f"].map(|name| conv::<f64>(&c.get(name)));
        let lambda = Interaction::new(n, &a, &b, &e, &g)?;
        Ok(vec![wilson_gibbs_excess(&lambda, t, x)?])
    };
    assert_eq!(
        common::replay::<f64, _>("wilson_gibbs_excess", f)
            .counts()
            .0,
        111
    );
}
