//! Uncertain forms (`_u` and `_propagate`) of the Margules and van Laar functions.
//!
//! The inputs are `a12`, `a21` and `x1`, in the order of the plain functions. The partial
//! derivatives are exact (forward mode on the formulas of [`crate::binary`]). The value of each
//! result is the plain result, bit for bit.
//!
//! Van Laar at `a12 = a21 = 0`: the slope depends on the direction, so no `+/-` is correct.
//! With an uncertain `a12` or `a21` the outputs are unavailable when the nominal point is within
//! 2 standard deviations of that point; with only `x1` uncertain the result is normal.

use crate::binary::{
    margules_gibbs_excess, margules_ln_gamma, margules_ln_gamma_dx, margules_stability,
    van_laar_gibbs_excess, van_laar_ln_gamma, van_laar_ln_gamma_dx, van_laar_stability,
};
use crate::error::Error;
use crate::float::Float;
use crate::uncertain::{Field, Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning, WarningKind};
use crate::uncertain_core::{Dual, check_std_devs, corr_to_f64, finish_propagate, finish_u, near, split, to_f64s};

const REASONS: [&str; 3] = [
    "no single finite slope with respect to a12",
    "no single finite slope with respect to a21",
    "no single finite slope with respect to x1",
];
const NAMES: [&str; 3] = ["a12", "a21", "x1"];

#[derive(Clone, Copy, PartialEq)]
enum Func {
    Ln,
    Ge,
    Dx,
    Stab,
}

type D = Dual<3>;

fn model_duals(van_laar: bool, f: Func, a12: D, a21: D, x1: D) -> [D; 2] {
    let one = D::c(1.0);
    let two = D::c(2.0);
    let x2 = one - x1;
    if !van_laar {
        let p = two * (a21 - a12);
        let q = two * (a12 - a21);
        let d1 = (-two * x2) * (a12 + p * x1) + (x2 * x2) * p;
        let d2 = (two * x1) * (a21 + q * x2) - (x1 * x1) * q;
        return match f {
            Func::Ln => [
                (x2 * x2) * (a12 + (two * (a21 - a12)) * x1),
                (x1 * x1) * (a21 + (two * (a12 - a21)) * x2),
            ],
            Func::Ge => [(x1 * x2) * (a21 * x1 + a12 * x2), D::c(0.0)],
            Func::Dx => [d1, d2],
            Func::Stab => [one + x1 * d1, D::c(0.0)],
        };
    }
    let d = a12 * x1 + a21 * x2;
    let u = (a21 * x2) / d;
    let w = (a12 * x1) / d;
    let dd = a12 - a21;
    let du = (-a21 - u * dd) / d;
    let dw = (a12 - w * dd) / d;
    let d1 = (two * a12) * (u * du);
    let d2 = (two * a21) * (w * dw);
    match f {
        Func::Ln => [a12 * (u * u), a21 * (w * w)],
        Func::Ge => [((a12 * a21) * (x1 * x2)) / d, D::c(0.0)],
        Func::Dx => [d1, d2],
        Func::Stab => [one + x1 * d1, D::c(0.0)],
    }
}

/// The plain result: the value of each output, with the bits of the plain call.
fn plain<T: Float>(van_laar: bool, f: Func, v: &[T; 3]) -> Result<[T; 2], Error> {
    let [a, b, x] = *v;
    let z = T::from_f64(0.0);
    Ok(match (van_laar, f) {
        (false, Func::Ln) => margules_ln_gamma(a, b, x)?,
        (false, Func::Ge) => [margules_gibbs_excess(a, b, x)?, z],
        (false, Func::Dx) => margules_ln_gamma_dx(a, b, x)?,
        (false, Func::Stab) => [margules_stability(a, b, x)?, z],
        (true, Func::Ln) => van_laar_ln_gamma(a, b, x)?,
        (true, Func::Ge) => [van_laar_gibbs_excess(a, b, x)?, z],
        (true, Func::Dx) => van_laar_ln_gamma_dx(a, b, x)?,
        (true, Func::Stab) => [van_laar_stability(a, b, x)?, z],
    })
}

type Corr = Option<[[f64; 3]; 3]>;

/// Gradients of the outputs, the warning, and the plain values.
struct Eval<T> {
    plain: [T; 2],
    grads: [[f64; 3]; 2],
    warning: Option<Warning>,
}

fn eval<T: Float>(
    van_laar: bool,
    f: Func,
    v: &[T; 3],
    u: &[f64; 3],
) -> Result<Eval<T>, UncertainError> {
    let plain = plain(van_laar, f, v)?;
    let [a12, a21, x1] = to_f64s(v);
    let [s12, s21, s1] = *u;
    let mut warning = near("x1", x1, s1, Some(0.0), Some(1.0), false);
    let nan = f64::NAN;
    let zero = a12 == 0.0 && a21 == 0.0;
    let mut grads = if van_laar && zero {
        // Value and slope in x1 are 0 (stability 1): the slope in a12, a21 depends on the
        // direction.
        [[nan, nan, 0.0]; 2]
    } else {
        let [p, q] = model_duals(
            van_laar,
            f,
            D::var(a12, 0),
            D::var(a21, 1),
            D::var(x1, 2),
        );
        [p.d, q.d]
    };
    if van_laar && !zero {
        let near_a = a12.abs() <= 2.0 * s12;
        let near_b = a21.abs() <= 2.0 * s21;
        if near_a && near_b && (s12 > 0.0 || s21 > 0.0) {
            // within 2 standard deviations of the point where the slope has no single value
            grads = grads.map(|[_, _, gx]| [nan, nan, gx]);
        } else {
            for (name, s, close) in [("a12", s12, near_a), ("a21", s21, near_b)] {
                if warning.is_none() && s > 0.0 && close {
                    warning = Some(Warning {
                        kind: WarningKind::NearLimit,
                        input: name,
                    });
                }
            }
        }
    }
    Ok(Eval {
        plain,
        grads,
        warning,
    })
}

const NO_OUTPUT: Unavailable = Unavailable {
    reason: "no such output",
};

fn run_u<T: Float>(
    van_laar: bool,
    f: Func,
    m: &[Measured<T>; 3],
    outputs: usize,
) -> Result<[Field<T>; 2], UncertainError> {
    let (v, s) = split(m);
    let u = to_f64s(&s);
    let e = eval(van_laar, f, &v, &u)?;
    let [p0, p1] = e.plain;
    let [g0, g1] = e.grads;
    let o0 = finish_u(p0, &g0, &u, None, e.warning, &REASONS);
    let o1 = if outputs > 1 {
        finish_u(p1, &g1, &u, None, e.warning, &REASONS)
    } else {
        Err(NO_OUTPUT)
    };
    Ok([o0, o1])
}

fn run_propagate<T: Float>(
    van_laar: bool,
    f: Func,
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
    outputs: usize,
) -> Result<[Result<Propagated<T, 3>, Unavailable>; 2], UncertainError> {
    let u = check_std_devs(&NAMES, &std_dev)?;
    let r: Corr = corr_to_f64(correlation)?;
    let e = eval(van_laar, f, &value, &u)?;
    let [p0, p1] = e.plain;
    let [g0, g1] = e.grads;
    let o0 = finish_propagate(p0, &g0, &u, r.as_ref(), e.warning, &REASONS);
    let o1 = if outputs > 1 {
        finish_propagate(p1, &g1, &u, r.as_ref(), e.warning, &REASONS)
    } else {
        Err(NO_OUTPUT)
    };
    Ok([o0, o1])
}

fn single<T: Float>(r: [Field<T>; 2]) -> Result<Uncertain<T>, UncertainError> {
    let [first, _] = r;
    first.map_err(UncertainError::Unavailable)
}

fn single_p<T: Float>(
    r: [Result<Propagated<T, 3>, Unavailable>; 2],
) -> Result<Propagated<T, 3>, UncertainError> {
    let [first, _] = r;
    first.map_err(UncertainError::Unavailable)
}

macro_rules! pair_fns {
    ($u:ident, $p:ident, $vl:expr, $f:expr, $doc:expr) => {
        #[doc = $doc]
        ///
        /// # Errors
        ///
        /// [`UncertainError::Plain`] when the plain call gives an error for the values.
        /// Each output can be `Err(Unavailable)` where there is no single finite slope.
        pub fn $u<T: Float>(
            a12: Measured<T>,
            a21: Measured<T>,
            x1: Measured<T>,
        ) -> Result<[Field<T>; 2], UncertainError> {
            run_u($vl, $f, &[a12, a21, x1], 2)
        }

        /// Lower-level form: arrays of value and standard deviation (`a12`, `a21`, `x1`), an
        /// optional correlation matrix, and the full gradient of each output.
        ///
        /// # Errors
        ///
        /// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] or
        /// [`UncertainError::Plain`].
        pub fn $p<T: Float>(
            value: [T; 3],
            std_dev: [T; 3],
            correlation: Option<&[[T; 3]; 3]>,
        ) -> Result<[Result<Propagated<T, 3>, Unavailable>; 2], UncertainError> {
            run_propagate($vl, $f, value, std_dev, correlation, 2)
        }
    };
}

macro_rules! one_fns {
    ($u:ident, $p:ident, $vl:expr, $f:expr, $doc:expr) => {
        #[doc = $doc]
        ///
        /// # Errors
        ///
        /// [`UncertainError::Plain`] when the plain call gives an error for the values;
        /// [`UncertainError::Unavailable`] where there is no single finite slope.
        pub fn $u<T: Float>(
            a12: Measured<T>,
            a21: Measured<T>,
            x1: Measured<T>,
        ) -> Result<Uncertain<T>, UncertainError> {
            single(run_u($vl, $f, &[a12, a21, x1], 1)?)
        }

        /// Lower-level form: arrays of value and standard deviation (`a12`, `a21`, `x1`), an
        /// optional correlation matrix, and the full gradient.
        ///
        /// # Errors
        ///
        /// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`],
        /// [`UncertainError::Unavailable`] or [`UncertainError::Plain`].
        pub fn $p<T: Float>(
            value: [T; 3],
            std_dev: [T; 3],
            correlation: Option<&[[T; 3]; 3]>,
        ) -> Result<Propagated<T, 3>, UncertainError> {
            single_p(run_propagate($vl, $f, value, std_dev, correlation, 1)?)
        }
    };
}

pair_fns!(
    margules_ln_gamma_u,
    margules_ln_gamma_propagate,
    false,
    Func::Ln,
    "Uncertain form of [`margules_ln_gamma`]: `[ln gamma_1, ln gamma_2]` with standard deviations."
);
one_fns!(
    margules_gibbs_excess_u,
    margules_gibbs_excess_propagate,
    false,
    Func::Ge,
    "Uncertain form of [`margules_gibbs_excess`]."
);
pair_fns!(
    margules_ln_gamma_dx_u,
    margules_ln_gamma_dx_propagate,
    false,
    Func::Dx,
    "Uncertain form of [`margules_ln_gamma_dx`]."
);
one_fns!(
    margules_stability_u,
    margules_stability_propagate,
    false,
    Func::Stab,
    "Uncertain form of [`margules_stability`]."
);
pair_fns!(
    van_laar_ln_gamma_u,
    van_laar_ln_gamma_propagate,
    true,
    Func::Ln,
    "Uncertain form of [`van_laar_ln_gamma`]."
);
one_fns!(
    van_laar_gibbs_excess_u,
    van_laar_gibbs_excess_propagate,
    true,
    Func::Ge,
    "Uncertain form of [`van_laar_gibbs_excess`]."
);
pair_fns!(
    van_laar_ln_gamma_dx_u,
    van_laar_ln_gamma_dx_propagate,
    true,
    Func::Dx,
    "Uncertain form of [`van_laar_ln_gamma_dx`]."
);
one_fns!(
    van_laar_stability_u,
    van_laar_stability_propagate,
    true,
    Func::Stab,
    "Uncertain form of [`van_laar_stability`]."
);
