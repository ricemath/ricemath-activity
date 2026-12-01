//! Tests of the regular solution model: the replay of every fixture row with route O, and
//! the route P properties of `spec/regular.yaml`.

mod common;

use common::{Case, conv};
use ricemath_activity::regular::{
    regular_flory_huggins_gibbs_excess, regular_flory_huggins_ln_gamma, regular_gibbs_excess,
    regular_ln_gamma,
};
use ricemath_activity::{Error, Float};

/// The length of the slice `name` of an error row, else `default`.
fn len_or(c: &Case, name: &str, default: usize) -> usize {
    c.get::<usize>(name).first().copied().unwrap_or(default)
}

fn ln_gamma<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let (v, delta) = (conv::<T>(&c.get("v")), conv::<T>(&c.get("delta")));
    let mut out = vec![T::from_f64(0.0); len_or(c, "out", v.len())];
    regular_ln_gamma(&v, &delta, t, x, &mut out)?;
    Ok(out)
}

fn flory_ln_gamma<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let (v, delta) = (conv::<T>(&c.get("v")), conv::<T>(&c.get("delta")));
    let mut out = vec![T::from_f64(0.0); len_or(c, "out", v.len())];
    regular_flory_huggins_ln_gamma(&v, &delta, t, x, &mut out)?;
    Ok(out)
}

fn gibbs<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let (v, delta) = (conv::<T>(&c.get("v")), conv::<T>(&c.get("delta")));
    Ok(vec![regular_gibbs_excess(&v, &delta, t, x)?])
}

fn flory_gibbs<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let (v, delta) = (conv::<T>(&c.get("v")), conv::<T>(&c.get("delta")));
    Ok(vec![regular_flory_huggins_gibbs_excess(&v, &delta, t, x)?])
}

#[test]
fn replay_ln_gamma() {
    let f64_counts = common::replay::<f64, _>("regular_ln_gamma", ln_gamma).counts();
    let f32_counts = common::replay::<f32, _>("regular_ln_gamma", ln_gamma).counts();
    assert_eq!((f64_counts, f32_counts), ((152, 14), (152, 14)));
}

#[test]
fn replay_gibbs_excess() {
    let f64_counts = common::replay::<f64, _>("regular_gibbs_excess", gibbs).counts();
    let f32_counts = common::replay::<f32, _>("regular_gibbs_excess", gibbs).counts();
    assert_eq!((f64_counts, f32_counts), ((74, 13), (74, 13)));
}

#[test]
fn replay_flory_huggins_ln_gamma() {
    let f64_counts =
        common::replay::<f64, _>("regular_flory_huggins_ln_gamma", flory_ln_gamma).counts();
    let f32_counts =
        common::replay::<f32, _>("regular_flory_huggins_ln_gamma", flory_ln_gamma).counts();
    assert_eq!((f64_counts, f32_counts), ((152, 14), (152, 14)));
}

#[test]
fn replay_flory_huggins_gibbs_excess() {
    let f64_counts =
        common::replay::<f64, _>("regular_flory_huggins_gibbs_excess", flory_gibbs).counts();
    let f32_counts =
        common::replay::<f32, _>("regular_flory_huggins_gibbs_excess", flory_gibbs).counts();
    assert_eq!((f64_counts, f32_counts), ((74, 13), (74, 13)));
}

const V: [f64; 3] = [8.0e-5, 1.1e-4, 5.0e-5];
const DELTA: [f64; 3] = [18_000.0, 15_000.0, 22_000.0];
const TEMPERATURE: f64 = 330.0;

/// `ln gamma` and `gE / (R t)` of one form (`flory` selects the combinatorial term).
fn eval(v: &[f64], delta: &[f64], t: f64, x: &[f64], flory: bool) -> (Vec<f64>, f64) {
    let mut out = vec![0.0; x.len()];
    let g = if flory {
        regular_flory_huggins_ln_gamma(v, delta, t, x, &mut out).unwrap();
        regular_flory_huggins_gibbs_excess(v, delta, t, x).unwrap()
    } else {
        regular_ln_gamma(v, delta, t, x, &mut out).unwrap();
        regular_gibbs_excess(v, delta, t, x).unwrap()
    };
    (out, g)
}

/// Route P: `sum_i x_i ln gamma_i = gE / (R t)` for both forms (mole fractions).
#[test]
fn gibbs_is_the_mean_of_ln_gamma() {
    for flory in [false, true] {
        for x in [
            [0.5, 0.5, 0.0],
            [0.25, 0.25, 0.5],
            [0.0, 0.0, 1.0],
            [0.2, 0.3, 0.5],
        ] {
            let (lg, g) = eval(&V, &DELTA, TEMPERATURE, &x, flory);
            let mean: f64 = x.iter().zip(&lg).map(|(amount, ln_g)| amount * ln_g).sum();
            assert!((mean - g).abs() <= 1e-14, "flory {flory} {x:?}: {mean} {g}");
        }
    }
}

/// Route P: `sum_i x_i d ln gamma_i = 0` by central differences, step `1e-6`.
#[test]
fn gibbs_duhem() {
    let h = 1e-6;
    for flory in [false, true] {
        for x0 in [0.2, 0.5, 0.8] {
            let x1 = 1.0 - x0;
            let (up, _) = eval(&V[..2], &DELTA[..2], TEMPERATURE, &[x0 + h, x1 - h], flory);
            let (down, _) = eval(&V[..2], &DELTA[..2], TEMPERATURE, &[x0 - h, x1 + h], flory);
            let sum = x0 * (up[0] - down[0]) / (2.0 * h) + x1 * (up[1] - down[1]) / (2.0 * h);
            assert!(sum.abs() < 1e-8, "binary flory {flory} {x0}: {sum:e}");
        }
        for x0 in [0.1, 0.4, 0.7] {
            let x = [x0, 0.6 - x0 / 2.0, 0.4 - x0 / 2.0];
            let (up, _) = eval(
                &V,
                &DELTA,
                TEMPERATURE,
                &[x[0] + h, x[1] - h / 2.0, x[2] - h / 2.0],
                flory,
            );
            let (down, _) = eval(
                &V,
                &DELTA,
                TEMPERATURE,
                &[x[0] - h, x[1] + h / 2.0, x[2] + h / 2.0],
                flory,
            );
            let sum: f64 = (0..3).map(|i| x[i] * (up[i] - down[i]) / (2.0 * h)).sum();
            assert!(sum.abs() < 1e-8, "ternary flory {flory} {x:?}: {sum:e}");
        }
    }
}

/// Route P: equal `delta` gives 0 for the regular form, and the pure Flory-Huggins term.
#[test]
fn equal_delta_is_zero_for_the_regular_form() {
    let delta = [17_000.0, 17_000.0, 17_000.0];
    let x = [0.2, 0.5, 0.3];
    let (lg, g) = eval(&V, &delta, TEMPERATURE, &x, false);
    assert!(lg.iter().all(|v| v.abs() < 1e-14), "{lg:?}");
    assert!(g.abs() < 1e-14, "{g}");
    let (fh, fg) = eval(&V, &delta, TEMPERATURE, &x, true);
    let mut vbar = 0.0;
    for (&volume, amount) in V.iter().zip(x) {
        vbar += amount * volume;
    }
    for (i, (&volume, &got)) in V.iter().zip(&fh).enumerate() {
        let ratio = volume / vbar;
        let expect = (libm::log(ratio) + 1.0) - ratio;
        assert!((got - expect).abs() < 1e-12, "{i}: {got} {expect}");
    }
    let mut extra = 0.0;
    for (&volume, amount) in V.iter().zip(x) {
        extra += amount * libm::log(volume / vbar);
    }
    assert!((fg - extra).abs() < 1e-12, "{fg} {extra}");
}

/// Equal volumes make the combinatorial term 0, so the two forms agree.
#[test]
fn equal_volumes_drop_the_flory_term() {
    let v = [1.0e-4, 1.0e-4, 1.0e-4];
    let x = [0.2, 0.3, 0.5];
    let (regular, g_regular) = eval(&v, &DELTA, TEMPERATURE, &x, false);
    let (flory, g_flory) = eval(&v, &DELTA, TEMPERATURE, &x, true);
    for (i, (a, b)) in regular.iter().zip(&flory).enumerate() {
        assert!((a - b).abs() < 1e-12, "{i}");
    }
    assert!((g_regular - g_flory).abs() < 1e-12);
}

/// One component is ideal for both forms: `ln gamma = 0` and `gE / (R t) = 0`.
#[test]
fn one_component_is_zero() {
    let x = [1.0, 0.0, 0.0];
    for flory in [false, true] {
        let (lg, g) = eval(&V, &DELTA, TEMPERATURE, &x, flory);
        assert!(lg[0].abs() < 1e-14, "flory {flory} {lg:?}");
        assert!(g.abs() < 1e-14, "flory {flory} {g}");
    }
}

/// Amounts `x` and `2 x` give the same bits (design point G4).
#[test]
fn scale_keeps_the_bits() {
    for flory in [false, true] {
        let (a, ga) = eval(&V, &DELTA, TEMPERATURE, &[0.25, 0.25, 0.5], flory);
        let (b, gb) = eval(&V, &DELTA, TEMPERATURE, &[0.5, 0.5, 1.0], flory);
        for (left, right) in a.iter().zip(&b) {
            assert_eq!(left.to_bits(), right.to_bits());
        }
        assert_eq!(ga.to_bits(), gb.to_bits());
    }
}

/// Route P: the f32 result is the f64 result rounded (design point G2).
#[test]
fn f32_is_the_rounded_f64() {
    let x_src = [0.25_f64, 0.25, 0.5];
    let v32 = V.map(<f32 as Float>::from_f64);
    let d32 = DELTA.map(<f32 as Float>::from_f64);
    let x32 = x_src.map(<f32 as Float>::from_f64);
    let v64 = v32.map(f64::from);
    let d64 = d32.map(f64::from);
    let x64 = x32.map(f64::from);
    let t32 = <f32 as Float>::from_f64(TEMPERATURE);
    let t64 = f64::from(t32);
    for flory in [false, true] {
        let (mut o32, mut o64) = ([0.0_f32; 3], [0.0_f64; 3]);
        let (g32, g64) = if flory {
            regular_flory_huggins_ln_gamma(&v32, &d32, t32, &x32, &mut o32).unwrap();
            regular_flory_huggins_ln_gamma(&v64, &d64, t64, &x64, &mut o64).unwrap();
            (
                regular_flory_huggins_gibbs_excess(&v32, &d32, t32, &x32).unwrap(),
                regular_flory_huggins_gibbs_excess(&v64, &d64, t64, &x64).unwrap(),
            )
        } else {
            regular_ln_gamma(&v32, &d32, t32, &x32, &mut o32).unwrap();
            regular_ln_gamma(&v64, &d64, t64, &x64, &mut o64).unwrap();
            (
                regular_gibbs_excess(&v32, &d32, t32, &x32).unwrap(),
                regular_gibbs_excess(&v64, &d64, t64, &x64).unwrap(),
            )
        };
        for (&got, full) in o32.iter().zip(o64) {
            assert_eq!(got.to_bits(), <f32 as Float>::from_f64(full).to_bits());
        }
        assert_eq!(g32.to_bits(), <f32 as Float>::from_f64(g64).to_bits());
    }
}

fn input_name<T>(result: &Result<T, Error>) -> &'static str {
    match result {
        Ok(_) => "ok",
        Err(Error::InvalidInput { name, .. }) => name,
        Err(_) => "other",
    }
}

/// The input checks of `regular_ln_gamma` for `v` and `delta`, first in the module-doc order.
#[test]
fn input_checks_v_and_delta() {
    let v = [1.0e-4_f64, 2.0e-4];
    let delta = [10_000.0, 20_000.0];
    let mut out = [0.0; 2];
    assert_eq!(
        input_name(&regular_ln_gamma(&v, &delta, 300.0, &[1.0, 1.0], &mut out)),
        "ok"
    );
    assert_eq!(
        input_name(&regular_ln_gamma(&[], &[], 300.0, &[], &mut [])),
        "v"
    );
    assert_eq!(
        input_name(&regular_ln_gamma(
            &[1.0e-4, 0.0],
            &[1.0, -1.0],
            0.0,
            &[-1.0, 1.0],
            &mut out
        )),
        "v"
    );
    assert_eq!(
        input_name(&regular_ln_gamma(&v, &[10_000.0], 0.0, &[-1.0], &mut [0.0])),
        "delta"
    );
    assert_eq!(
        input_name(&regular_ln_gamma(
            &v,
            &[10_000.0, -20_000.0],
            0.0,
            &[-1.0, 1.0],
            &mut out
        )),
        "delta"
    );
    assert_eq!(
        input_name(&regular_ln_gamma(
            &v,
            &[10_000.0, f64::NAN],
            300.0,
            &[1.0, 1.0],
            &mut out
        )),
        "delta"
    );
}

/// The input checks of `regular_ln_gamma` for `t`, `x` and `out`.
#[test]
fn input_checks_t_x_and_out() {
    let v = [1.0e-4_f64, 2.0e-4];
    let delta = [10_000.0, 20_000.0];
    let mut out = [0.0; 2];
    assert_eq!(
        input_name(&regular_ln_gamma(&v, &delta, 0.0, &[-1.0, 1.0], &mut [])),
        "t"
    );
    assert_eq!(
        input_name(&regular_ln_gamma(
            &v,
            &delta,
            f64::NAN,
            &[1.0, 1.0],
            &mut out
        )),
        "t"
    );
    assert_eq!(
        input_name(&regular_ln_gamma(&v, &delta, 300.0, &[-1.0, 1.0], &mut [])),
        "x"
    );
    assert_eq!(
        input_name(&regular_ln_gamma(&v, &delta, 300.0, &[0.0, 0.0], &mut out)),
        "x"
    );
    assert_eq!(
        input_name(&regular_ln_gamma(&v, &delta, 300.0, &[1.0], &mut out)),
        "x"
    );
    assert_eq!(
        input_name(&regular_ln_gamma(
            &v,
            &delta,
            300.0,
            &[1.0, f64::INFINITY],
            &mut out
        )),
        "x"
    );
    assert_eq!(
        input_name(&regular_ln_gamma(
            &v,
            &delta,
            300.0,
            &[1.0, 1.0],
            &mut [0.0]
        )),
        "out"
    );
}

/// The input checks of the Gibbs excess and Flory-Huggins functions.
#[test]
fn input_checks_gibbs_and_flory() {
    let v = [1.0e-4_f64, 2.0e-4];
    let delta = [10_000.0, 20_000.0];
    let mut out = [0.0; 2];
    assert_eq!(input_name(&regular_gibbs_excess(&[], &[], 300.0, &[])), "v");
    assert_eq!(
        input_name(&regular_gibbs_excess(
            &v,
            &[10_000.0, -1.0],
            300.0,
            &[1.0, 1.0]
        )),
        "delta"
    );
    assert_eq!(
        input_name(&regular_gibbs_excess(
            &v,
            &delta,
            f64::INFINITY,
            &[1.0, 1.0]
        )),
        "t"
    );
    assert_eq!(
        input_name(&regular_flory_huggins_ln_gamma(
            &v,
            &delta,
            -5.0,
            &[1.0, 1.0],
            &mut out
        )),
        "t"
    );
    assert_eq!(
        input_name(&regular_flory_huggins_ln_gamma(
            &v,
            &delta,
            300.0,
            &[1.0, 1.0, 1.0],
            &mut out
        )),
        "x"
    );
    assert_eq!(
        input_name(&regular_flory_huggins_gibbs_excess(
            &[0.0],
            &[1.0],
            300.0,
            &[1.0]
        )),
        "v"
    );
    assert_eq!(
        input_name(&regular_flory_huggins_gibbs_excess(
            &v,
            &delta,
            300.0,
            &[1.0, 1.0]
        )),
        "ok"
    );
}
