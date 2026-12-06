//! Writes the validation report (JSON) to the path of the first argument.

use common::{Case, conv};
use ricemath_activity::{
    Error, Float, Groups, Interaction, NRTL_WORK, UNIQUAC_WORK, WILSON_WORK, bubble_pressure,
    dew_pressure, margules_gibbs_excess, margules_ln_gamma, nrtl_gibbs_excess, nrtl_ln_gamma,
    regular_flory_huggins_gibbs_excess, regular_flory_huggins_ln_gamma, regular_gibbs_excess,
    regular_ln_gamma, unifac_dortmund_gibbs_excess, unifac_dortmund_ln_gamma, unifac_gibbs_excess,
    unifac_ln_gamma, unifac_work_len, uniquac_gibbs_excess, uniquac_ln_gamma,
    van_laar_gibbs_excess, van_laar_ln_gamma, wilson_gibbs_excess, wilson_ln_gamma,
};

type Model<T> = fn(&Case, T, &[T]) -> Result<Vec<T>, Error>;
type LnGamma<T> =
    fn(&Groups<'_, T>, &Interaction<'_, T>, T, &[T], &mut [f64], &mut [T]) -> Result<(), Error>;
type Excess<T> = fn(&Groups<'_, T>, &Interaction<'_, T>, T, &[T], &mut [f64]) -> Result<T, Error>;

fn len_or(c: &Case, name: &str, default: usize) -> usize {
    c.get::<usize>(name).first().copied().unwrap_or(default)
}

fn tables<T: Float>(c: &Case) -> [Vec<T>; 4] {
    ["a", "b", "e", "f"].map(|name| conv::<T>(&c.get(name)))
}

fn zero<T: Float>() -> T {
    T::from_f64(0.0)
}

fn wilson_l<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let n = len_or(c, "n", 0);
    let [a, b, e, f] = tables::<T>(c);
    let lambda = Interaction::new(n, &a, &b, &e, &f)?;
    let mut work = vec![0.0; len_or(c, "work", WILSON_WORK * n)];
    let mut out = vec![zero::<T>(); len_or(c, "out", n)];
    wilson_ln_gamma(&lambda, t, x, &mut work, &mut out)?;
    Ok(out)
}

fn wilson_g<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let [a, b, e, f] = tables::<T>(c);
    let lambda = Interaction::new(len_or(c, "n", 0), &a, &b, &e, &f)?;
    Ok(vec![wilson_gibbs_excess(&lambda, t, x)?])
}

fn nrtl_l<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let n = len_or(c, "n", 0);
    let [a, b, e, f] = tables::<T>(c);
    let tau = Interaction::new(n, &a, &b, &e, &f)?;
    let alpha = conv::<T>(&c.get("alpha"));
    let mut work = vec![0.0; len_or(c, "work", NRTL_WORK * n)];
    let mut out = vec![zero::<T>(); len_or(c, "out", n)];
    nrtl_ln_gamma(&tau, &alpha, t, x, &mut work, &mut out)?;
    Ok(out)
}

fn nrtl_g<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let [a, b, e, f] = tables::<T>(c);
    let tau = Interaction::new(len_or(c, "n", 0), &a, &b, &e, &f)?;
    let alpha = conv::<T>(&c.get("alpha"));
    Ok(vec![nrtl_gibbs_excess(&tau, &alpha, t, x)?])
}

fn uniquac_l<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let n = len_or(c, "n", 0);
    let [a, b, e, f] = tables::<T>(c);
    let (r, q) = (conv::<T>(&c.get("r")), conv::<T>(&c.get("q")));
    let tau = Interaction::new(n, &a, &b, &e, &f)?;
    let mut work = vec![0.0; len_or(c, "work", UNIQUAC_WORK * n)];
    let mut out = vec![zero::<T>(); len_or(c, "out", n)];
    uniquac_ln_gamma(&r, &q, &tau, t, x, &mut work, &mut out)?;
    Ok(out)
}

fn uniquac_g<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let [a, b, e, f] = tables::<T>(c);
    let (r, q) = (conv::<T>(&c.get("r")), conv::<T>(&c.get("q")));
    let tau = Interaction::new(len_or(c, "n", 0), &a, &b, &e, &f)?;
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
    let (n, m) = (len_or(c, "n", 0), len_or(c, "m", 0));
    let (r, q) = (conv::<T>(&c.get("R")), conv::<T>(&c.get("Q")));
    let main = c.get::<usize>("main");
    let nu = conv::<T>(&c.get("nu"));
    let groups = Groups::new(n, m, &r, &q, &main, &nu)?;
    let [a, b, e, f] = tables::<T>(c);
    let psi = Interaction::new(len_or(c, "pm", m), &a, &b, &e, &f)?;
    let mut work = vec![0.0; len_or(c, "work", unifac_work_len(n, r.len()))];
    if gibbs {
        return Ok(vec![models.1(&groups, &psi, t, x, &mut work)?]);
    }
    let mut out = vec![zero::<T>(); len_or(c, "out", n)];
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
    let (v, delta) = (conv::<T>(&c.get("v")), conv::<T>(&c.get("delta")));
    let mut out = vec![zero::<T>(); len_or(c, "out", v.len())];
    regular_ln_gamma(&v, &delta, t, x, &mut out)?;
    Ok(out)
}

fn regular_g<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let (v, delta) = (conv::<T>(&c.get("v")), conv::<T>(&c.get("delta")));
    Ok(vec![regular_gibbs_excess(&v, &delta, t, x)?])
}

fn flory_l<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let (v, delta) = (conv::<T>(&c.get("v")), conv::<T>(&c.get("delta")));
    let mut out = vec![zero::<T>(); len_or(c, "out", v.len())];
    regular_flory_huggins_ln_gamma(&v, &delta, t, x, &mut out)?;
    Ok(out)
}

fn flory_g<T: Float>(c: &Case, t: T, x: &[T]) -> Result<Vec<T>, Error> {
    let (v, delta) = (conv::<T>(&c.get("v")), conv::<T>(&c.get("delta")));
    Ok(vec![regular_flory_huggins_gibbs_excess(&v, &delta, t, x)?])
}

/// The two parameters and the first mole fraction of a binary row.
fn binary_args<T: Float>(c: &Case, x: &[T]) -> Result<(T, T, T), Error> {
    let (a, b) = (conv::<T>(&c.get("a12")), conv::<T>(&c.get("a21")));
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
    let n = len_or(c, "n", 0);
    let [a, b, e, f] = tables::<T>(c);
    let lambda = Interaction::new(n, &a, &b, &e, &f)?;
    let psat = conv::<T>(&c.get("psat"));
    let mut w = vec![0.0; n];
    let gamma = |xx: &[T], lg: &mut [T]| wilson_ln_gamma(&lambda, t, xx, &mut w, lg);
    let mut out = vec![zero::<T>(); len_or(c, "out", n)];
    let p = if dew {
        let mut work = vec![zero::<T>(); len_or(c, "work", n)];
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
fn worst<T: Float>(key: &str, f: Model<T>) -> f64 {
    let eps = T::EPSILON.to_f64();
    let all = common::cases();
    let mut worst = 0.0_f64;
    for r in common::rows::<T>().into_iter().filter(|r| r.key == key) {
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
    worst
}

fn lines<T: Float>(type_name: &str, out: &mut Vec<String>, keys: &[(&str, Model<T>)]) {
    for &(key, f) in keys {
        let report = common::replay::<T, _>(key, f);
        out.push(format!(
            "{{\"key\":\"{key}\",\"type\":\"{type_name}\",\"rows\":{},\"error_rows\":{},\"worst\":{:.3e}}}",
            report.rows,
            report.error_rows,
            worst::<T>(key, f)
        ));
    }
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

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .ok_or("usage: validation_report <output path>")?;
    let mut all = Vec::new();
    let k64: [(&str, Model<f64>); 20] = keys!(f64);
    lines::<f64>("f64", &mut all, &k64);
    let k32: [(&str, Model<f32>); 20] = keys!(f32);
    lines::<f32>("f32", &mut all, &k32);
    std::fs::write(path, format!("[\n{}\n]\n", all.join(",\n")))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn given_malformed_fixture_when_parsed_then_error_is_returned() {
        assert!(super::common::parse_row("missing columns").is_err());
        assert!(super::common::parse_row("key\tbad\t-\t-\t-\tNoValue\t-\t-\t-").is_err());
        assert!(super::common::parse_case("bad\tn\t2").is_err());
    }
}
