//! Bitwise C fixture replay and concurrent calls with independent caller buffers.
#![cfg(test)]
use core::{ptr, str::FromStr};
use ricemath_activity::{self as core_api, Error, Float, Groups, Interaction};
use ricemath_activity_capi::*;
use std::collections::HashMap;

type Case = HashMap<&'static str, &'static str>;
fn parse<T: FromStr>(s: &str) -> T
where
    T::Err: core::fmt::Debug,
{
    s.parse()
        .unwrap_or_else(|e| panic!("bad fixture value {s:?}: {e:?}"))
}
fn list<T: FromStr>(s: &str) -> Vec<T>
where
    T::Err: core::fmt::Debug,
{
    if s == "-" {
        vec![]
    } else {
        s.split(',').map(parse).collect()
    }
}
fn lines(text: &'static str, header: &str) -> impl Iterator<Item = (usize, &'static str)> {
    let mut lines = text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.starts_with('#'));
    assert_eq!(lines.next().map(|(_, l)| l), Some(header));
    lines.map(|(n, l)| (n + 1, l))
}
fn cases() -> HashMap<usize, Case> {
    let mut cases = HashMap::<usize, Case>::new();
    for (_, line) in lines(
        include_str!("../../tests/fixtures/cases.tsv"),
        "case\tfield\tvalues",
    ) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 3);
        assert!(
            cases
                .entry(parse(f[0]))
                .or_default()
                .insert(f[1], f[2])
                .is_none()
        );
    }
    cases
}
#[derive(Debug)]
struct Row {
    line: usize,
    key: &'static str,
    case: usize,
    t: f64,
    x: Vec<f64>,
}
fn rows(text: &'static str) -> Vec<Row> {
    lines(text, "function\tcase\tt\tx\ti\terror\to\tscale\tk")
        .map(|(line, s)| {
            let f: Vec<_> = s.split('\t').collect();
            assert_eq!(f.len(), 9);
            Row {
                line,
                key: f[0],
                case: parse(f[1]),
                t: if f[2] == "-" { f64::NAN } else { parse(f[2]) },
                x: list(f[3]),
            }
        })
        .collect()
}
struct Params<T> {
    floats: HashMap<&'static str, Vec<T>>,
    integers: HashMap<&'static str, Vec<usize>>,
}
impl<T: Float> Params<T> {
    fn new(case: &Case) -> Self {
        let (mut floats, mut integers) = (HashMap::new(), HashMap::new());
        for (&k, &v) in case {
            if ["n", "m", "pm", "main", "work", "out"].contains(&k) {
                integers.insert(k, list(v));
            } else {
                floats.insert(k, list::<f64>(v).into_iter().map(T::from_f64).collect());
            }
        }
        Self { floats, integers }
    }
    fn v(&self, k: &str) -> &[T] {
        self.floats.get(k).map_or(&[], Vec::as_slice)
    }
    fn n(&self, k: &str, default: usize) -> usize {
        self.integers
            .get(k)
            .and_then(|v| v.first())
            .copied()
            .unwrap_or(default)
    }
    fn main(&self) -> &[usize] {
        self.integers.get("main").map_or(&[], Vec::as_slice)
    }
    fn p(&self, k: &str) -> *const T {
        self.floats.get(k).map_or(ptr::null(), |v| v.as_ptr())
    }
    fn interaction(&self) -> Result<Interaction<'_, T>, Error> {
        Interaction::new(
            self.n("pm", self.n("m", self.n("n", 0))),
            self.v("a"),
            self.v("b"),
            self.v("e"),
            self.v("f"),
        )
    }
    fn wilson(&self) -> RmActivityInteraction<T> {
        RmActivityInteraction {
            n: self.n("pm", self.n("m", self.n("n", 0))),
            a: self.p("a"),
            a_len: self.v("a").len(),
            b: self.p("b"),
            b_len: self.v("b").len(),
            e: self.p("e"),
            e_len: self.v("e").len(),
            f: self.p("f"),
            f_len: self.v("f").len(),
        }
    }
    fn nrtl(&self) -> RmActivityNrtl<T> {
        RmActivityNrtl {
            tau: self.wilson(),
            alpha: self.p("alpha"),
            alpha_len: self.v("alpha").len(),
        }
    }
    fn uniquac(&self) -> RmActivityUniquac<T> {
        RmActivityUniquac {
            tau: self.wilson(),
            r: self.p("r"),
            r_len: self.v("r").len(),
            q: self.p("q"),
            q_len: self.v("q").len(),
        }
    }
    fn regular(&self) -> RmActivityRegular<T> {
        RmActivityRegular {
            v: self.p("v"),
            v_len: self.v("v").len(),
            delta: self.p("delta"),
            delta_len: self.v("delta").len(),
        }
    }
    fn groups(&self) -> Result<Groups<'_, T>, Error> {
        Groups::new(
            self.n("n", 0),
            self.n("m", 0),
            self.v("R"),
            self.v("Q"),
            self.main(),
            self.v("nu"),
        )
    }
    fn unifac(&self) -> RmActivityUnifac<T> {
        RmActivityUnifac {
            groups: RmActivityGroups {
                n: self.n("n", 0),
                m: self.n("m", 0),
                r: self.p("R"),
                r_len: self.v("R").len(),
                q: self.p("Q"),
                q_len: self.v("Q").len(),
                main: self
                    .integers
                    .get("main")
                    .map_or(ptr::null(), |v| v.as_ptr()),
                main_len: self.main().len(),
                nu: self.p("nu"),
                nu_len: self.v("nu").len(),
            },
            psi: self.wilson(),
        }
    }
}
// Explicit C parameter positions, independent of the binding's error encoder.
fn expected(error: &Error, family: &str, mode: &str) -> i32 {
    let name = match error {
        Error::InvalidInput { name, .. } => *name,
        Error::NoValue { .. } => return 2,
        Error::NotConverged { .. } => return 3,
        other => panic!("unmapped core error {other:?}"),
    };
    let fields: &[(&str, i32)] = match family {
        "binary" => &[("a12", 0), ("a21", 1), ("x1", 2)],
        "wilson" => &[
            ("lambda", 0),
            ("n", 0),
            ("a", 0),
            ("b", 0),
            ("e", 0),
            ("f", 0),
        ],
        "nrtl" => &[
            ("model", 0),
            ("n", 0),
            ("a", 0),
            ("b", 0),
            ("e", 0),
            ("f", 0),
            ("alpha", 0),
        ],
        "uniquac" => &[
            ("model", 0),
            ("n", 0),
            ("a", 0),
            ("b", 0),
            ("e", 0),
            ("f", 0),
            ("r", 0),
            ("q", 0),
        ],
        "regular" => &[("model", 0), ("v", 0), ("delta", 0)],
        "unifac" => &[
            ("model", 0),
            ("n", 0),
            ("m", 0),
            ("r", 0),
            ("q", 0),
            ("main", 0),
            ("nu", 0),
            ("psi", 0),
            ("a", 0),
            ("b", 0),
            ("e", 0),
            ("f", 0),
        ],
        _ => panic!("unknown family {family}"),
    };
    let pos = fields
        .iter()
        .find_map(|&(s, p)| (s == name).then_some(p))
        .or_else(|| match (family, mode, name) {
            ("binary", _, _) => None,
            (_, _, "t") => Some(1),
            (_, _, "x") => Some(2),
            (_, "vector" | "scalar_work", "work") => Some(4),
            ("regular", "regular_vector", "out") => Some(4),
            (_, "vector", "out") => Some(6),
            _ => None,
        })
        .unwrap_or_else(|| panic!("unmapped {family}/{mode} error {name}"));
    1 + 256 * (pos + 1)
}
#[rustfmt::skip]
macro_rules! core_call {
    (binary, $f:path, $p:ident; $t:expr, $x:expr $(, $tail:expr)*) => { $f($p.v("a12")[0], $p.v("a21")[0], $x[0]) };
    (wilson, $f:path, $p:ident; $($tail:expr),*) => { $f(&$p.interaction()?, $($tail),*) };
    (nrtl, $f:path, $p:ident; $($tail:expr),*) => { $f(&$p.interaction()?, $p.v("alpha"), $($tail),*) };
    (uniquac, $f:path, $p:ident; $($tail:expr),*) => { $f($p.v("r"), $p.v("q"), &$p.interaction()?, $($tail),*) };
    (regular, $f:path, $p:ident; $($tail:expr),*) => { $f($p.v("v"), $p.v("delta"), $($tail),*) };
    (unifac, $f:path, $p:ident; $($tail:expr),*) => {{
        let groups = $p.groups()?;
        let psi = $p.interaction()?;
        $f(&groups, &psi, $($tail),*)
    }};
}
// Each mode supplies only the trailing arguments that differ across C signatures.
#[rustfmt::skip]
macro_rules! invoke {
    ($family:ident, vector, $f:path, $c:ident, $p:ident, $t:ident, $x:ident, $cw:ident, $co:ident, $w:ident, $o:ident, $d:ident) => {{
        let result = (|| { core_call!($family, $f, $p; $t, &$x, &mut $cw, &mut $co)?; Ok($co) })();
        // SAFETY: model and inputs live through the call; writable buffers are disjoint and sized as stated.
        let code = unsafe { $c(&$p.$family(), $t, $x.as_ptr(), $x.len(), $w.as_mut_ptr(), $w.len(), $o.as_mut_ptr(), $o.len(), $d) };
        (result, code)
    }};
    ($family:ident, regular_vector, $f:path, $c:ident, $p:ident, $t:ident, $x:ident, $cw:ident, $co:ident, $w:ident, $o:ident, $d:ident) => {{
        let result = (|| { core_call!($family, $f, $p; $t, &$x, &mut $co)?; Ok($co) })();
        // SAFETY: model and inputs are readable; output is exclusive with the stated length.
        let code = unsafe { $c(&$p.$family(), $t, $x.as_ptr(), $x.len(), $o.as_mut_ptr(), $o.len(), $d) };
        (result, code)
    }};
    ($family:ident, scalar_work, $f:path, $c:ident, $p:ident, $t:ident, $x:ident, $cw:ident, $co:ident, $w:ident, $o:ident, $d:ident) => {{
        let result = (|| Ok(vec![core_call!($family, $f, $p; $t, &$x, &mut $cw)?]))();
        // SAFETY: inputs are readable; scratch and the single output are exclusive and disjoint.
        let code = unsafe { $c(&$p.$family(), $t, $x.as_ptr(), $x.len(), $w.as_mut_ptr(), $w.len(), $o.as_mut_ptr(), $d) };
        (result, code)
    }};
    (binary, $mode:ident, $f:path, $c:ident, $p:ident, $t:ident, $x:ident, $cw:ident, $co:ident, $w:ident, $o:ident, $d:ident) => {{
        let result = core_call!(binary, $f, $p; $t, &$x).map(|v| invoke!(@values $mode, v));
        // SAFETY: output has two slots for a pair and one for a scalar, exclusively owned here.
        let code = unsafe { $c($p.v("a12")[0], $p.v("a21")[0], $x[0], $o.as_mut_ptr(), $d) };
        (result, code)
    }};
    ($family:ident, scalar, $f:path, $c:ident, $p:ident, $t:ident, $x:ident, $cw:ident, $co:ident, $w:ident, $o:ident, $d:ident) => {{
        let result = (|| Ok(vec![core_call!($family, $f, $p; $t, &$x)?]))();
        // SAFETY: model and inputs are readable, and output owns one disjoint writable slot.
        let code = unsafe { $c(&$p.$family(), $t, $x.as_ptr(), $x.len(), $o.as_mut_ptr(), $d) };
        (result, code)
    }};
    (@values pair, $v:ident) => { $v.to_vec() };
    (@values scalar, $v:ident) => { vec![$v] };
}
#[rustfmt::skip]
macro_rules! table {
    ($emit:ident) => { $emit! {
        (binary, pair, binary, margules_ln_gamma, rm_activity_margules_ln_gamma, rm_activity_margules_ln_gamma_f32),
        (binary, scalar, binary, margules_gibbs_excess, rm_activity_margules_gibbs_excess, rm_activity_margules_gibbs_excess_f32),
        (binary, pair, binary, van_laar_ln_gamma, rm_activity_van_laar_ln_gamma, rm_activity_van_laar_ln_gamma_f32),
        (binary, scalar, binary, van_laar_gibbs_excess, rm_activity_van_laar_gibbs_excess, rm_activity_van_laar_gibbs_excess_f32),
        (wilson, vector, wilson, wilson_ln_gamma, rm_activity_wilson_ln_gamma, rm_activity_wilson_ln_gamma_f32),
        (wilson, scalar, wilson, wilson_gibbs_excess, rm_activity_wilson_gibbs_excess, rm_activity_wilson_gibbs_excess_f32),
        (nrtl, vector, nrtl, nrtl_ln_gamma, rm_activity_nrtl_ln_gamma, rm_activity_nrtl_ln_gamma_f32),
        (nrtl, scalar, nrtl, nrtl_gibbs_excess, rm_activity_nrtl_gibbs_excess, rm_activity_nrtl_gibbs_excess_f32),
        (uniquac, vector, uniquac, uniquac_ln_gamma, rm_activity_uniquac_ln_gamma, rm_activity_uniquac_ln_gamma_f32),
        (uniquac, scalar, uniquac, uniquac_gibbs_excess, rm_activity_uniquac_gibbs_excess, rm_activity_uniquac_gibbs_excess_f32),
        (regular, regular_vector, regular, regular_ln_gamma, rm_activity_regular_ln_gamma, rm_activity_regular_ln_gamma_f32),
        (regular, scalar, regular, regular_gibbs_excess, rm_activity_regular_gibbs_excess, rm_activity_regular_gibbs_excess_f32),
        (regular, regular_vector, regular, regular_flory_huggins_ln_gamma, rm_activity_regular_flory_huggins_ln_gamma, rm_activity_regular_flory_huggins_ln_gamma_f32),
        (regular, scalar, regular, regular_flory_huggins_gibbs_excess, rm_activity_regular_flory_huggins_gibbs_excess, rm_activity_regular_flory_huggins_gibbs_excess_f32),
        (unifac, vector, unifac, unifac_ln_gamma, rm_activity_unifac_ln_gamma, rm_activity_unifac_ln_gamma_f32),
        (unifac, scalar_work, unifac, unifac_gibbs_excess, rm_activity_unifac_gibbs_excess, rm_activity_unifac_gibbs_excess_f32),
        (unifac, vector, unifac_dortmund, unifac_dortmund_ln_gamma, rm_activity_unifac_dortmund_ln_gamma, rm_activity_unifac_dortmund_ln_gamma_f32),
        (unifac, scalar_work, unifac_dortmund, unifac_dortmund_gibbs_excess, rm_activity_unifac_dortmund_gibbs_excess, rm_activity_unifac_dortmund_gibbs_excess_f32)
    } };
}
trait Api: Float {
    fn bits(self) -> u64;
    fn call(
        row: &Row,
        case: &Case,
    ) -> Option<(
        Result<Vec<Self>, Error>,
        i32,
        Vec<Self>,
        &'static str,
        &'static str,
    )>;
}
#[rustfmt::skip]
macro_rules! select { (wide, $wide:ident, $narrow:ident) => { $wide }; (narrow, $wide:ident, $narrow:ident) => { $narrow }; }
#[rustfmt::skip]
macro_rules! dispatch {
    ($($entry:tt),*) => { dispatch!(@names $($entry),*); dispatch!(@one f64, wide; $($entry),*); dispatch!(@one f32, narrow; $($entry),*); };
    (@bits wide, $v:ident) => { $v.to_bits() };
    (@bits narrow, $v:ident) => { u64::from($v.to_bits()) };
    (@names $(($family:ident, $mode:ident, $module:ident, $name:ident, $wide:ident, $narrow:ident)),*) => { const NAMES: &[&str] = &[$(stringify!($name)),*]; };
    (@one $ty:ty, $which:ident; $(($family:ident, $mode:ident, $module:ident, $name:ident, $wide:ident, $narrow:ident)),*) => {
        impl Api for $ty {
            fn bits(self) -> u64 { dispatch!(@bits $which, self) }
            fn call(row: &Row, case: &Case) -> Option<(Result<Vec<Self>, Error>, i32, Vec<Self>, &'static str, &'static str)> {
                match row.key { $(stringify!($name) => {
                    let p = Params::<Self>::new(case);
                    let (t, x) = (Self::from_f64(row.t), row.x.iter().copied().map(Self::from_f64).collect::<Vec<_>>());
                    let family = stringify!($family);
                    let mode = stringify!($mode);
                    let n = p.n("n", p.v("v").len());
                    let minimum = match family { "wilson" => core_api::WILSON_WORK * n, "nrtl" => core_api::NRTL_WORK * n,
                        "uniquac" => core_api::UNIQUAC_WORK * n, "unifac" => core_api::unifac::unifac_work_len(n, p.v("R").len()), _ => 0 };
                    let mut w = vec![0.0; p.n("work", minimum)];
                    let mut cw = w.clone();
                    let len = match mode { "pair" => 2, "vector" | "regular_vector" => p.n("out", n), _ => 1 };
                    let mut o = vec![Self::from_f64(-12345.0); len];
                    let mut co = o.clone();
                    let _ = (t, &mut cw, &mut co, &mut w);
                    let detail = ptr::null_mut();
                    let c = select!($which, $wide, $narrow);
                    let (result, code) = invoke!($family, $mode, core_api::$module::$name, c, p, t, x, cw, co, w, o, detail);
                    Some((result, code, o, family, mode))
                },)* _ => None }
            }
        }
    };
}
table!(dispatch);

#[derive(Debug, PartialEq, Eq)]
struct Outcome {
    code: i32,
    bits: Vec<u64>,
}
fn check<T: Api>(row: &Row, case: &Case) -> Option<(Outcome, i32, bool)> {
    let (result, code, out, family, mode) = T::call(row, case)?;
    let bits: Vec<_> = out.iter().copied().map(T::bits).collect();
    let (want, equal) = match result {
        Ok(values) => (
            0,
            values.into_iter().map(T::bits).collect::<Vec<_>>() == bits,
        ),
        Err(error) => {
            let keep = matches!(mode, "scalar" | "scalar_work" | "pair");
            (
                expected(&error, family, mode),
                !keep || out.iter().all(|v| v.bits() == T::from_f64(-12345.0).bits()),
            )
        }
    };
    // Error arrays have no output contract, so neither replay nor threads compare their bits.
    let bits = if code != 0 && matches!(mode, "vector" | "regular_vector") {
        vec![]
    } else {
        bits
    };
    Some((Outcome { code, bits }, want, equal))
}
fn replay<T: Api>(file: &str, text: &'static str) {
    let cases = cases();
    let (mut total, mut invalid, mut no_value, mut skipped) = (0, 0, 0, 0);
    let mut seen = HashMap::new();
    let mut failures = Vec::new();
    for row in rows(text) {
        let Some((got, want, equal)) = check::<T>(&row, &cases[&row.case]) else {
            skipped += 1;
            continue;
        };
        total += 1;
        invalid += usize::from(want & 255 == 1);
        no_value += usize::from(want == 2);
        *seen.entry(row.key).or_insert(0) += 1;
        if got.code != want || !equal {
            if failures.len() < 20 {
                failures.push(format!(
                    "{file}:{} {} case {}: C {}, core {want}, bits equal {equal}",
                    row.line, row.key, row.case, got.code
                ));
            }
        }
    }
    println!(
        "{file}: {total} replayed rows ({} errors: {invalid} InvalidInput, {no_value} NoValue); {skipped} skipped",
        invalid + no_value
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert_eq!((total, invalid, no_value), (2424, 267, 10));
    for name in NAMES {
        assert!(seen.contains_key(name), "{file}: no rows of {name}");
    }
}
// Given each named fixture row, calling core and C proves all output bits and explicit error codes.
#[test]
fn fixture_replay() {
    replay::<f64>(
        "values.tsv",
        include_str!("../../tests/fixtures/values.tsv"),
    );
    replay::<f32>(
        "values_f32.tsv",
        include_str!("../../tests/fixtures/values_f32.tsv"),
    );
}
// Given a serial baseline, four threads repeat all selected rows three times from distinct starts.
#[test]
fn concurrent_replay() {
    let cases = cases();
    let selected = [
        "wilson_ln_gamma",
        "nrtl_gibbs_excess",
        "van_laar_ln_gamma",
        "unifac_ln_gamma",
    ];
    let rows: Vec<_> = rows(include_str!("../../tests/fixtures/values.tsv"))
        .into_iter()
        .filter(|r| selected.contains(&r.key))
        .collect();
    let baseline: Vec<_> = rows
        .iter()
        .map(|r| {
            let (out, want, equal) = check::<f64>(r, &cases[&r.case]).unwrap();
            assert_eq!(out.code, want, "{r:?}");
            assert!(equal, "{r:?}");
            out
        })
        .collect();
    assert!(baseline.iter().any(|o| o.code & 255 == 1));
    assert!(baseline.iter().any(|o| o.code == 2));
    for name in selected {
        assert!(rows.iter().any(|r| r.key == name));
    }
    println!(
        "threads: {} rows, {} InvalidInput, {} NoValue; 4 threads, 3 rounds",
        rows.len(),
        baseline.iter().filter(|o| o.code & 255 == 1).count(),
        baseline.iter().filter(|o| o.code == 2).count()
    );
    std::thread::scope(|scope| {
        for start in 0..4 {
            let (rows, cases, baseline) = (&rows, &cases, &baseline);
            scope.spawn(move || {
                for _ in 0..3 {
                    for offset in 0..rows.len() {
                        let i = (offset + start) % rows.len();
                        let row = &rows[i];
                        let (out, want, equal) = check::<f64>(row, &cases[&row.case]).unwrap();
                        assert!(equal && out.code == want, "{row:?}");
                        assert_eq!(out, baseline[i], "{row:?}");
                    }
                }
            });
        }
    });
}
