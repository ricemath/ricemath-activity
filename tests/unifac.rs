//! Original UNIFAC fixture replay (routes O and S) and route P properties.
mod common;
use common::{Case, conv};
use ricemath_activity::unifac::{unifac_gibbs_excess, unifac_ln_gamma, unifac_work_len};
use ricemath_activity::{Error, Float, Groups, Interaction};

fn replay_case<T: Float>(c: &Case, t: T, x: &[T], gibbs: bool) -> Result<Vec<T>, Error> {
    let n = c.get::<usize>("n")[0];
    let m = c.get::<usize>("m")[0];
    let r = conv::<T>(&c.get("R"));
    let q = conv::<T>(&c.get("Q"));
    let main = c.get::<usize>("main");
    let nu = conv::<T>(&c.get("nu"));
    let groups = Groups::new(n, m, &r, &q, &main, &nu)?;
    let [a, b, e, f] = ["a", "b", "e", "f"].map(|key| conv::<T>(&c.get(key)));
    let pm = c.get::<usize>("pm").first().copied().unwrap_or(m);
    let psi = Interaction::new(pm, &a, &b, &e, &f)?;
    let mut work = vec![0.0; c.get::<usize>("work").first().copied().unwrap_or(unifac_work_len(n, r.len()))];
    if gibbs { return Ok(vec![unifac_gibbs_excess(&groups, &psi, t, x, &mut work)?]); }
    let mut out = vec![T::from_f64(0.0); c.get::<usize>("out").first().copied().unwrap_or(n)];
    unifac_ln_gamma(&groups, &psi, t, x, &mut work, &mut out)?;
    Ok(out)
}

#[test]
fn replay_ln_gamma() {
    let a = common::replay::<f64, _>("unifac_ln_gamma", |c, t, x| replay_case(c, t, x, false)).counts();
    let b = common::replay::<f32, _>("unifac_ln_gamma", |c, t, x| replay_case(c, t, x, false)).counts();
    assert_eq!((a, b), ((180, 20), (180, 20)));
}
#[test]
fn replay_gibbs_excess() {
    let a = common::replay::<f64, _>("unifac_gibbs_excess", |c, t, x| replay_case(c, t, x, true)).counts();
    let b = common::replay::<f32, _>("unifac_gibbs_excess", |c, t, x| replay_case(c, t, x, true)).counts();
    assert_eq!((a, b), ((83, 18), (83, 18)));
}
