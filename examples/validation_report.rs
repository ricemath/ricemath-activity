//! Writes the validation report (JSON) to the path of the first argument.

// Report parsing returns errors instead of using the test helper's panic paths.
mod common {
    use core::str::FromStr;
    use ricemath_activity::{Error, Float};
    use std::collections::HashMap;

    type Failure = Box<dyn core::error::Error>;

    pub(super) struct Row {
        pub key: String,
        pub case: usize,
        pub t: f64,
        pub x: Vec<f64>,
        pub i: Option<usize>,
        pub error: Option<String>,
        pub o: f64,
        pub scale: f64,
        pub k: f64,
    }

    fn parse<V: FromStr>(field: &str) -> Result<V, Failure> {
        field
            .parse()
            .map_err(|_| format!("bad value {field:?}").into())
    }

    fn list<V: FromStr>(field: &str) -> Result<Vec<V>, Failure> {
        if field == "-" {
            Ok(Vec::new())
        } else {
            field.split(',').map(parse).collect()
        }
    }

    fn fixture_text(name: &str) -> Result<String, Failure> {
        Ok(std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures")
                .join(name),
        )?)
    }

    fn file_of<T: Float>() -> &'static str {
        if T::MANTISSA_DIGITS == 53 {
            "values.tsv"
        } else {
            "values_f32.tsv"
        }
    }

    pub(super) fn parse_row(line: &str) -> Result<Row, Failure> {
        let fields: Vec<_> = line.split('\t').collect();
        let [key, case, t, x, i, error, o, scale, k] = fields.as_slice() else {
            return Err(format!("bad fixture row {line:?}").into());
        };
        let value = *error == "-";
        let num = |s: &str| if value { parse(s) } else { Ok(f64::NAN) };
        Ok(Row {
            key: (*key).into(),
            case: parse(case)?,
            t: if *t == "-" { f64::NAN } else { parse(t)? },
            x: list(x)?,
            i: if *i == "-" { None } else { Some(parse(i)?) },
            error: if value { None } else { Some((*error).into()) },
            o: num(o)?,
            scale: num(scale)?,
            k: num(k)?,
        })
    }

    pub(super) fn rows<T: Float>() -> Result<Vec<Row>, Failure> {
        let text = fixture_text(file_of::<T>())?;
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        if lines.next() != Some("function\tcase\tt\tx\ti\terror\to\tscale\tk") {
            return Err("bad value fixture columns".into());
        }
        lines.map(parse_row).collect()
    }

    pub(super) struct Case {
        fields: HashMap<String, String>,
    }

    impl Case {
        pub(super) fn get<V: FromStr>(&self, name: &str) -> Result<Vec<V>, Error> {
            self.fields
                .get(name)
                .map_or_else(|| Ok(Vec::new()), |v| list(v))
                .map_err(|_| Error::NoValue {
                    reason: "bad case field",
                })
        }
    }

    pub(super) fn parse_case(line: &str) -> Result<(usize, &str, &str), Failure> {
        let fields: Vec<_> = line.split('\t').collect();
        let [id, field, values] = fields.as_slice() else {
            return Err(format!("bad case row {line:?}").into());
        };
        Ok((parse(id)?, field, values))
    }

    pub(super) fn cases() -> Result<HashMap<usize, Case>, Failure> {
        let text = fixture_text("cases.tsv")?;
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        if lines.next() != Some("case\tfield\tvalues") {
            return Err("bad case fixture columns".into());
        }
        let mut out: HashMap<usize, Case> = HashMap::new();
        for line in lines {
            let (id, field, values) = parse_case(line)?;
            out.entry(id)
                .or_insert_with(|| Case {
                    fields: HashMap::new(),
                })
                .fields
                .insert(field.into(), values.into());
        }
        Ok(out)
    }

    pub(super) fn conv<T: Float>(v: &[f64]) -> Vec<T> {
        v.iter().map(|&x| T::from_f64(x)).collect()
    }

    pub(super) struct Report {
        pub rows: usize,
        pub error_rows: usize,
    }

    fn error_matches<V>(want: &str, got: &Result<V, Error>) -> bool {
        if let Some(name) = want.strip_prefix("InvalidInput:") {
            matches!(got, Err(Error::InvalidInput { name: n, .. }) if *n == name)
        } else {
            matches!(got, Err(Error::NoValue { .. }))
        }
    }

    pub(super) fn replay<T: Float>(function: &str, f: super::Model<T>) -> Result<Report, Failure> {
        let eps = T::EPSILON.to_f64();
        let all = cases()?;
        let mut report = Report {
            rows: 0,
            error_rows: 0,
        };
        for r in rows::<T>()?.into_iter().filter(|r| r.key == function) {
            report.rows += 1;
            let c = all.get(&r.case).ok_or("fixture case missing")?;
            if let (Some(&n), None) = (c.get::<usize>("n")?.first(), &r.error) {
                if r.x.len() != n {
                    return Err("the composition needs n entries".into());
                }
            }
            let got = f(c, T::from_f64(r.t), &conv::<T>(&r.x));
            if let Some(want) = &r.error {
                report.error_rows += 1;
                if !error_matches(want, &got) {
                    return Err(
                        format!("{} case {}: expected {want}, got {got:?}", r.key, r.case).into(),
                    );
                }
                continue;
            }
            let y = got?
                .get(r.i.unwrap_or(usize::MAX))
                .map_or(f64::NAN, |y| y.to_f64());
            let bound = r.k * eps * r.scale;
            let within = (y - r.o).abs() <= bound;
            if !within {
                return Err(format!("{} case {}: failed route O", r.key, r.case).into());
            }
        }
        if report.rows == 0 {
            return Err(format!("no rows of {function}").into());
        }
        Ok(report)
    }
}

use common::{Case, conv};
use ricemath_activity::derivatives_n::wilson_ln_gamma_dn;
use ricemath_activity::derivatives_t::{
    nrtl_excess_enthalpy, nrtl_ln_gamma_dt, uniquac_excess_enthalpy, uniquac_ln_gamma_dt,
    wilson_excess_enthalpy, wilson_ln_gamma_dt,
};
use ricemath_activity::{
    Error, Float, Groups, Interaction, NRTL_WORK, UNIQUAC_WORK, WILSON_WORK, bubble_pressure,
    dew_pressure, margules_gibbs_excess, margules_ln_gamma, nrtl_gibbs_excess, nrtl_ln_gamma,
    regular_flory_huggins_gibbs_excess, regular_flory_huggins_ln_gamma, regular_gibbs_excess,
    regular_ln_gamma, unifac_dortmund_gibbs_excess, unifac_dortmund_ln_gamma, unifac_gibbs_excess,
    unifac_ln_gamma, unifac_work_len, uniquac_gibbs_excess, uniquac_ln_gamma,
    van_laar_gibbs_excess, van_laar_ln_gamma, wilson_gibbs_excess, wilson_ln_gamma,
};

type Failure = Box<dyn core::error::Error>;
type Model<T> = fn(&Case, T, &[T]) -> Result<Vec<T>, Error>;
type LnGamma<T> =
    fn(&Groups<'_, T>, &Interaction<'_, T>, T, &[T], &mut [f64], &mut [T]) -> Result<(), Error>;
type Excess<T> = fn(&Groups<'_, T>, &Interaction<'_, T>, T, &[T], &mut [f64]) -> Result<T, Error>;

fn len_or(c: &Case, name: &str, default: usize) -> Result<usize, Error> {
    Ok(c.get::<usize>(name)?.first().copied().unwrap_or(default))
}

fn tables<T: Float>(c: &Case) -> Result<[Vec<T>; 4], Error> {
    Ok([
        conv(&c.get("a")?),
        conv(&c.get("b")?),
        conv(&c.get("e")?),
        conv(&c.get("f")?),
    ])
}

fn zero<T: Float>() -> T {
    T::from_f64(0.0)
}

fn wilson_l<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let n = len_or(c, "n", 0)?;
    let [a, b, e, f] = tables::<T>(c)?;
    let lambda = Interaction::new(n, &a, &b, &e, &f)?;
    let mut work = vec![0.0; len_or(c, "work", WILSON_WORK * n)?];
    let mut out = vec![zero::<T>(); len_or(c, "out", n)?];
    wilson_ln_gamma(&lambda, t, x, &mut work, &mut out)?;
    Ok(out)
}

fn wilson_g<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let [a, b, e, f] = tables::<T>(c)?;
    let lambda = Interaction::new(len_or(c, "n", 0)?, &a, &b, &e, &f)?;
    Ok(vec![wilson_gibbs_excess(&lambda, t, x)?])
}

fn nrtl_l<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let n = len_or(c, "n", 0)?;
    let [a, b, e, f] = tables::<T>(c)?;
    let tau = Interaction::new(n, &a, &b, &e, &f)?;
    let alpha = conv::<T>(&c.get("alpha")?);
    let mut work = vec![0.0; len_or(c, "work", NRTL_WORK * n)?];
    let mut out = vec![zero::<T>(); len_or(c, "out", n)?];
    nrtl_ln_gamma(&tau, &alpha, t, x, &mut work, &mut out)?;
    Ok(out)
}

fn nrtl_g<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let [a, b, e, f] = tables::<T>(c)?;
    let tau = Interaction::new(len_or(c, "n", 0)?, &a, &b, &e, &f)?;
    let alpha = conv::<T>(&c.get("alpha")?);
    Ok(vec![nrtl_gibbs_excess(&tau, &alpha, t, x)?])
}

fn uniquac_l<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let n = len_or(c, "n", 0)?;
    let [a, b, e, f] = tables::<T>(c)?;
    let (r, q) = (conv::<T>(&c.get("r")?), conv::<T>(&c.get("q")?));
    let tau = Interaction::new(n, &a, &b, &e, &f)?;
    let mut work = vec![0.0; len_or(c, "work", UNIQUAC_WORK * n)?];
    let mut out = vec![zero::<T>(); len_or(c, "out", n)?];
    uniquac_ln_gamma(&r, &q, &tau, t, x, &mut work, &mut out)?;
    Ok(out)
}

fn uniquac_g<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let [a, b, e, f] = tables::<T>(c)?;
    let (r, q) = (conv::<T>(&c.get("r")?), conv::<T>(&c.get("q")?));
    let tau = Interaction::new(len_or(c, "n", 0)?, &a, &b, &e, &f)?;
    Ok(vec![uniquac_gibbs_excess(&r, &q, &tau, t, x)?])
}

/// The groups case shared by the two UNIFAC models.
fn group_case<T: Float>(
    c: &Case,
    t: T,
    x: &[T],
    gibbs: bool,
    models: (LnGamma<T>, Excess<T>),
) -> Result<Vec<T>, Error> {
    let (n, m) = (len_or(c, "n", 0)?, len_or(c, "m", 0)?);
    let (r, q) = (conv::<T>(&c.get("R")?), conv::<T>(&c.get("Q")?));
    let main = c.get::<usize>("main")?;
    let nu = conv::<T>(&c.get("nu")?);
    let groups = Groups::new(n, m, &r, &q, &main, &nu)?;
    let [a, b, e, f] = tables::<T>(c)?;
    let psi = Interaction::new(len_or(c, "pm", m)?, &a, &b, &e, &f)?;
    let mut work = vec![0.0; len_or(c, "work", unifac_work_len(n, r.len()))?];
    if gibbs {
        return Ok(vec![models.1(&groups, &psi, t, x, &mut work)?]);
    }
    let mut out = vec![zero::<T>(); len_or(c, "out", n)?];
    models.0(&groups, &psi, t, x, &mut work, &mut out)?;
    Ok(out)
}

fn unifac_l<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    group_case(c, t, x, false, (unifac_ln_gamma, unifac_gibbs_excess))
}

fn unifac_g<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    group_case(c, t, x, true, (unifac_ln_gamma, unifac_gibbs_excess))
}

fn dortmund_l<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let models: (LnGamma<T>, Excess<T>) = (unifac_dortmund_ln_gamma, unifac_dortmund_gibbs_excess);
    group_case(c, t, x, false, models)
}

fn dortmund_g<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let models: (LnGamma<T>, Excess<T>) = (unifac_dortmund_ln_gamma, unifac_dortmund_gibbs_excess);
    group_case(c, t, x, true, models)
}

fn regular_l<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let (v, delta) = (conv::<T>(&c.get("v")?), conv::<T>(&c.get("delta")?));
    let mut out = vec![zero::<T>(); len_or(c, "out", v.len())?];
    regular_ln_gamma(&v, &delta, t, x, &mut out)?;
    Ok(out)
}

fn regular_g<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let (v, delta) = (conv::<T>(&c.get("v")?), conv::<T>(&c.get("delta")?));
    Ok(vec![regular_gibbs_excess(&v, &delta, t, x)?])
}

fn flory_l<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let (v, delta) = (conv::<T>(&c.get("v")?), conv::<T>(&c.get("delta")?));
    let mut out = vec![zero::<T>(); len_or(c, "out", v.len())?];
    regular_flory_huggins_ln_gamma(&v, &delta, t, x, &mut out)?;
    Ok(out)
}

fn flory_g<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let (v, delta) = (conv::<T>(&c.get("v")?), conv::<T>(&c.get("delta")?));
    Ok(vec![regular_flory_huggins_gibbs_excess(&v, &delta, t, x)?])
}

/// The two parameters and the first mole fraction of a binary row.
fn binary_args<T: Float>(c: &Case, x: &[T]) -> Result<(T, T, T), Error> {
    let (a, b) = (conv::<T>(&c.get("a12")?), conv::<T>(&c.get("a21")?));
    match (a.first(), b.first(), x.first()) {
        (Some(&p), Some(&q), Some(&z)) => Ok((p, q, z)),
        _ => Err(Error::NoValue {
            reason: "binary row",
        }),
    }
}

fn margules_l<T: Float>(c: &Case, _: T, x: &[T]) -> Result<Vec<T>, Error> {
    let (a, b, z) = binary_args(c, x)?;
    Ok(margules_ln_gamma(a, b, z)?.to_vec())
}

fn margules_g<T: Float>(c: &Case, _: T, x: &[T]) -> Result<Vec<T>, Error> {
    let (a, b, z) = binary_args(c, x)?;
    Ok(vec![margules_gibbs_excess(a, b, z)?])
}

fn van_laar_l<T: Float>(c: &Case, _: T, x: &[T]) -> Result<Vec<T>, Error> {
    let (a, b, z) = binary_args(c, x)?;
    Ok(van_laar_ln_gamma(a, b, z)?.to_vec())
}

fn van_laar_g<T: Float>(c: &Case, _: T, x: &[T]) -> Result<Vec<T>, Error> {
    let (a, b, z) = binary_args(c, x)?;
    Ok(vec![van_laar_gibbs_excess(a, b, z)?])
}

fn vle<T: Float>(c: &Case, t: T, z: &[T], dew: bool) -> Result<Vec<T>, Error> {
    let n = len_or(c, "n", 0)?;
    let [a, b, e, f] = tables::<T>(c)?;
    let lambda = Interaction::new(n, &a, &b, &e, &f)?;
    let psat = conv::<T>(&c.get("psat")?);
    let mut w = vec![0.0; n];
    let gamma = |xx: &[T], lg: &mut [T]| wilson_ln_gamma(&lambda, t, xx, &mut w, lg);
    let mut out = vec![zero::<T>(); len_or(c, "out", n)?];
    let p = if dew {
        let mut work = vec![zero::<T>(); len_or(c, "work", n)?];
        dew_pressure(&psat, z, gamma, &mut work, &mut out)?
    } else {
        bubble_pressure(&psat, z, gamma, &mut out)?
    };
    out.insert(0, p);
    Ok(out)
}

fn bubble<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    vle(c, t, x, false)
}

fn dew<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    vle(c, t, x, true)
}

/// The largest `|y - o| / (eps * scale)` over the value rows of `key`.
fn worst<T: Float>(key: &str, f: Model<T>) -> Result<f64, Failure> {
    let eps = T::EPSILON.to_f64();
    let all = common::cases()?;
    let mut worst = 0.0_f64;
    for r in common::rows::<T>()?.into_iter().filter(|r| r.key == key) {
        let (Some(i), None, Some(c)) = (r.i, &r.error, all.get(&r.case)) else {
            continue;
        };
        let y = f(c, T::from_f64(r.t), &conv::<T>(&r.x))
            .ok()
            .and_then(|v| v.get(i).map(|y| y.to_f64()))
            .unwrap_or(f64::NAN);
        let d = (y - r.o).abs();
        let w = if r.scale == 0.0 {
            if d == 0.0 { 0.0 } else { f64::INFINITY }
        } else {
            d / (eps * r.scale)
        };
        worst = worst.max(w);
    }
    Ok(worst)
}

fn lines<T: Float>(
    type_name: &str,
    out: &mut Vec<String>,
    keys: &[(&str, Model<T>)],
) -> Result<(), Failure> {
    for &(key, f) in keys {
        let report = common::replay::<T>(key, f)?;
        out.push(format!(
            "{{\"key\":\"{key}\",\"type\":\"{type_name}\",\"rows\":{},\"error_rows\":{},\"worst\":{:.3e}}}",
            report.rows,
            report.error_rows,
            worst::<T>(key, f)?
        ));
    }
    Ok(())
}

macro_rules! keys {
    ($t:ty) => {
        [
            ("wilson_ln_gamma", wilson_l::<$t>),
            ("wilson_gibbs_excess", wilson_g::<$t>),
            ("nrtl_ln_gamma", nrtl_l::<$t>),
            ("nrtl_gibbs_excess", nrtl_g::<$t>),
            ("uniquac_ln_gamma", uniquac_l::<$t>),
            ("uniquac_gibbs_excess", uniquac_g::<$t>),
            ("unifac_ln_gamma", unifac_l::<$t>),
            ("unifac_gibbs_excess", unifac_g::<$t>),
            ("unifac_dortmund_ln_gamma", dortmund_l::<$t>),
            ("unifac_dortmund_gibbs_excess", dortmund_g::<$t>),
            ("regular_ln_gamma", regular_l::<$t>),
            ("regular_gibbs_excess", regular_g::<$t>),
            ("regular_flory_huggins_ln_gamma", flory_l::<$t>),
            ("regular_flory_huggins_gibbs_excess", flory_g::<$t>),
            ("margules_ln_gamma", margules_l::<$t>),
            ("margules_gibbs_excess", margules_g::<$t>),
            ("van_laar_ln_gamma", van_laar_l::<$t>),
            ("van_laar_gibbs_excess", van_laar_g::<$t>),
            ("bubble_pressure", bubble::<$t>),
            ("dew_pressure", dew::<$t>),
        ]
    };
}

/// Evaluates a temperature-derivative function for the interaction tables of a case.
fn eval_dt<T: Float>(c: &Case, name: &str, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let n = x.len();
    let [a, b, e, f] = tables::<T>(c)?;
    let p = Interaction::new(n, &a, &b, &e, &f)?;
    let alpha: Vec<T> = conv(&c.get("alpha")?);
    let da: Vec<T> = alpha
        .iter()
        .map(|v| T::from_f64(v.to_f64() / 1024.0))
        .collect();
    let r: Vec<T> = conv(&c.get("r")?);
    let q: Vec<T> = conv(&c.get("q")?);
    let mut work = vec![0.0; 4 * n];
    let mut out = vec![zero::<T>(); n];
    match name {
        "wilson_ln_gamma_dt" => wilson_ln_gamma_dt(&p, t, x, &mut work, &mut out)?,
        "nrtl_ln_gamma_dt" => nrtl_ln_gamma_dt(&p, &alpha, &da, t, x, &mut work, &mut out)?,
        "uniquac_ln_gamma_dt" => uniquac_ln_gamma_dt(&r, &q, &p, t, x, &mut work, &mut out)?,
        "wilson_excess_enthalpy" => return Ok(vec![wilson_excess_enthalpy(&p, t, x, &mut work)?]),
        "nrtl_excess_enthalpy" => {
            return Ok(vec![nrtl_excess_enthalpy(
                &p, &alpha, &da, t, x, &mut work,
            )?]);
        }
        "uniquac_excess_enthalpy" => {
            return Ok(vec![uniquac_excess_enthalpy(&r, &q, &p, t, x, &mut work)?]);
        }
        _ => {
            return Err(Error::NoValue {
                reason: "unknown function",
            });
        }
    }
    Ok(out)
}

fn wilson_dt<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    eval_dt(c, "wilson_ln_gamma_dt", t, x)
}
fn nrtl_dt<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    eval_dt(c, "nrtl_ln_gamma_dt", t, x)
}
fn uniquac_dt<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    eval_dt(c, "uniquac_ln_gamma_dt", t, x)
}
fn wilson_h<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    eval_dt(c, "wilson_excess_enthalpy", t, x)
}
fn nrtl_h<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    eval_dt(c, "nrtl_excess_enthalpy", t, x)
}
fn uniquac_h<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    eval_dt(c, "uniquac_excess_enthalpy", t, x)
}

fn wilson_dn<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let n = x.len();
    let [a, b, e, f] = tables::<T>(c)?;
    let p = Interaction::new(n, &a, &b, &e, &f)?;
    let mut out = vec![zero::<T>(); n * n];
    wilson_ln_gamma_dn(&p, t, x, &mut vec![0.0; n], &mut out)?;
    Ok(out)
}

/// Reads the derivative reference file of `file` and reports rows and worst error of `key`.
fn derivative_line<T: Float>(
    type_name: &str,
    out: &mut Vec<String>,
    file: &str,
    key: &str,
    f: Model<T>,
) -> Result<(), Failure> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data")
        .join(file);
    let text = std::fs::read_to_string(path)?;
    let all = common::cases()?;
    let eps = T::EPSILON.to_f64();
    let (mut rows, mut worst) = (0_usize, 0.0_f64);
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let r: Vec<_> = line.split('\t').collect();
        let [name, case, t, x, o, scale, k] = r.as_slice() else {
            return Err(format!("bad derivative row {line:?}").into());
        };
        if *name != key {
            continue;
        }
        let c = all
            .get(&case.parse::<usize>()?)
            .ok_or("fixture case missing")?;
        let x: Vec<f64> = x.split(',').map(str::parse).collect::<Result<_, _>>()?;
        let o: Vec<f64> = o.split(',').map(str::parse).collect::<Result<_, _>>()?;
        let got = f(c, T::from_f64(t.parse()?), &conv::<T>(&x))?;
        if got.len() != o.len() {
            return Err(format!("{key} case {case}: wrong result length").into());
        }
        let (scale, k): (f64, f64) = (scale.parse()?, k.parse()?);
        for (y, o) in got.iter().zip(o) {
            let d = (y.to_f64() - o).abs();
            if d.is_nan() || d > k * eps * scale {
                return Err(format!("{key} case {case}: outside tolerance").into());
            }
            worst = worst.max(d / (eps * scale));
        }
        rows += 1;
    }
    if rows == 0 {
        return Err(format!("no rows of {key}").into());
    }
    out.push(format!(
        "{{\"key\":\"{key}\",\"type\":\"{type_name}\",\"rows\":{rows},\"error_rows\":0,\"worst\":{worst:.3e}}}"
    ));
    Ok(())
}

fn derivative_lines<T: Float>(type_name: &str, out: &mut Vec<String>) -> Result<(), Failure> {
    let t: [(&str, Model<T>); 6] = [
        ("wilson_ln_gamma_dt", wilson_dt::<T>),
        ("wilson_excess_enthalpy", wilson_h::<T>),
        ("nrtl_ln_gamma_dt", nrtl_dt::<T>),
        ("nrtl_excess_enthalpy", nrtl_h::<T>),
        ("uniquac_ln_gamma_dt", uniquac_dt::<T>),
        ("uniquac_excess_enthalpy", uniquac_h::<T>),
    ];
    derivative_line::<T>(
        type_name,
        out,
        "derivatives_n.tsv",
        "wilson_ln_gamma_dn",
        wilson_dn::<T>,
    )?;
    for (key, f) in t {
        derivative_line::<T>(type_name, out, "derivatives_t.tsv", key, f)?;
    }
    Ok(())
}

fn report_lines() -> Result<Vec<String>, Failure> {
    let mut all = Vec::new();
    let k64: [(&str, Model<f64>); 20] = keys!(f64);
    lines::<f64>("f64", &mut all, &k64)?;
    derivative_lines::<f64>("f64", &mut all)?;
    let k32: [(&str, Model<f32>); 20] = keys!(f32);
    lines::<f32>("f32", &mut all, &k32)?;
    derivative_lines::<f32>("f32", &mut all)?;
    Ok(all)
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .ok_or("usage: validation_report <output path>")?;
    let all = report_lines()?;
    std::fs::write(path, format!("[\n{}\n]\n", all.join(",\n")))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn given_malformed_fixture_when_parsed_then_error_is_returned() {
        assert!(common::parse_row("missing columns").is_err());
        assert!(common::parse_row("key\tbad\t-\t-\t-\tNoValue\t-\t-\t-").is_err());
        assert!(common::parse_case("bad\tn\t2").is_err());
        assert!(common::parse_case("missing columns").is_err());
        for row in common::rows::<f64>().unwrap() {
            if row.error.is_none() {
                // Mutate a generated row, without inventing fixture values.
                let text = format!(
                    "{}\t{}\t{}\t-\t-\t-\tbad\t{}\t{}",
                    row.key, row.case, row.t, row.scale, row.k
                );
                assert!(common::parse_row(&text).is_err());
                break;
            }
        }
    }

    #[test]
    fn given_wrong_results_when_replayed_then_report_fails() {
        let models: [Model<f64>; 3] = [
            |_, _, _| Ok(Vec::new()),
            |_, _, _| Ok(vec![f64::NAN; 6]),
            |_, _, _| Err(Error::NoValue { reason: "probe" }),
        ];
        for model in models {
            assert!(common::replay("wilson_ln_gamma", model).is_err());
        }
        assert!(common::replay("missing_function", wilson_l::<f64>).is_err());
    }

    #[test]
    fn given_fixtures_when_reported_then_json_is_byte_identical() {
        let all = report_lines().unwrap();
        assert_eq!(
            format!("[\n{}\n]\n", all.join(",\n")),
            include_str!("../docs/validation-report.json")
        );
    }
}
