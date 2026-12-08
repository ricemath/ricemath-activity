//! The fixture reader and the replay helper, shared by every test file (`mod common;`).
//!
//! [`replay`] runs one function over all its rows of `tests/fixtures/values.tsv` (f64) or
//! `values_f32.tsv` (f32). The rules of the routes are written in the header of each fixture
//! file and in the doc of [`replay`]. The helper collects every failed check and panics at the
//! end with the text `failed rows` and the list. `tests/replay_guard.rs` proves that the helper
//! rejects wrong results.
//!
//! A function under test is given as a closure `|c, t, x|` of the case `c` (a [`Case`] of
//! `tests/fixtures/cases.tsv`: the parameters), the temperature `t` (NaN when the row has none)
//! and the composition `x` of the row, in the type `T`. It returns the outputs of the function
//! as a vector: the `ln gamma_i` of a `ln_gamma` function, `[gE / (R t)]` of a
//! `gibbs_excess` function, `[p, y_1, ..]` of `bubble_pressure`, `[p, x_1, ..]` of
//! `dew_pressure`. The column `i` of a row picks the output. A case field is read with
//! [`Case::get`] (`c.get::<usize>("n")`, `c.get::<f64>("a")`) and converted to the type with
//! [`conv`]. Example:
//!
//! ```text
//! |c, t, x| {
//!     let (a, b) = (conv::<T>(&c.get("a")), conv::<T>(&c.get("b")));
//!     let lambda = Interaction::new(c.get::<usize>("n")[0], &a, &b, &[], &[])?;
//!     Ok(vec![wilson_gibbs_excess(&lambda, t, x)?])
//! }
//! ```
//!
//! Every item here is reachable from [`replay`], so a test file that calls it uses them all
//! (no dead code in any test crate).

use core::str::FromStr;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;

use ricemath_activity::{Error, Float};

/// One data row of a fixture file.
#[derive(Clone, Debug)]
pub(crate) struct Row {
    /// The function name.
    pub(crate) key: String,
    /// The case id (a row of `tests/fixtures/cases.tsv`).
    pub(crate) case: usize,
    /// The temperature in K, NaN when the row has none.
    pub(crate) t: f64,
    /// The composition (bubble: x, dew: y, binary models: x1), exact values of the type.
    pub(crate) x: Vec<f64>,
    /// The output index (`None` on an error row).
    pub(crate) i: Option<usize>,
    /// `None`, or the expected error: `NoValue` or `InvalidInput:<name>`.
    pub(crate) error: Option<String>,
    /// Route O: the oracle value (rounded to `f64`).
    pub(crate) o: f64,
    /// The scale of the bound.
    pub(crate) scale: f64,
    /// The tolerance factor of the bound.
    pub(crate) k: f64,
}

fn parse<V: FromStr>(field: &str) -> V
where
    V::Err: core::fmt::Debug,
{
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad value {field:?}: {e:?}"))
}

fn list<V: FromStr>(field: &str) -> Vec<V>
where
    V::Err: core::fmt::Debug,
{
    if field == "-" {
        Vec::new()
    } else {
        field.split(',').map(parse).collect()
    }
}

fn fixture_text(name: &str) -> String {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
        .iter()
        .collect();
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The name of the fixture file of the type `T`.
pub(crate) fn file_of<T: Float>() -> &'static str {
    if T::MANTISSA_DIGITS == 53 {
        "values.tsv"
    } else {
        "values_f32.tsv"
    }
}

/// Every data row of the fixture file of the type `T`.
pub(crate) fn rows<T: Float>() -> Vec<Row> {
    cached_rows::<T>().to_vec()
}

/// The rows of [`rows`], parsed once per test process: a parse in every [`replay`] call made
/// the sweeps of `tests/replay_guard.rs` too slow for their 5 s limit on an emulated target.
pub(crate) fn cached_rows<T: Float>() -> &'static [Row] {
    static F64: OnceLock<Vec<Row>> = OnceLock::new();
    static F32: OnceLock<Vec<Row>> = OnceLock::new();
    let cache = if T::MANTISSA_DIGITS == 53 { &F64 } else { &F32 };
    cache.get_or_init(read_rows::<T>)
}

/// Reads every data row of the fixture file of the type `T` (the `#` lines are the header).
fn read_rows<T: Float>() -> Vec<Row> {
    let name = file_of::<T>();
    let text = fixture_text(name);
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns = "function\tcase\tt\tx\ti\terror\to\tscale\tk";
    assert_eq!(lines.next(), Some(columns), "{name}: column line");
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 9, "{name}: bad row {l:?}");
            let value = f[5] == "-";
            let num = |s: &str| if value { parse::<f64>(s) } else { f64::NAN };
            Row {
                key: f[0].to_string(),
                case: parse(f[1]),
                t: if f[2] == "-" { f64::NAN } else { parse(f[2]) },
                x: list(f[3]),
                i: (f[4] != "-").then(|| parse(f[4])),
                error: (!value).then(|| f[5].to_string()),
                o: num(f[6]),
                scale: num(f[7]),
                k: num(f[8]),
            }
        })
        .collect()
}

/// One case of `tests/fixtures/cases.tsv`: named lists of values (the parameters).
#[derive(Clone, Debug)]
pub(crate) struct Case {
    id: usize,
    fields: HashMap<String, String>,
}

impl Case {
    /// The case id.
    pub(crate) fn id(&self) -> usize {
        self.id
    }

    /// The values of the field `name` (empty when the case has no such field).
    pub(crate) fn get<V: FromStr>(&self, name: &str) -> Vec<V>
    where
        V::Err: core::fmt::Debug,
    {
        self.fields.get(name).map_or_else(Vec::new, |v| list(v))
    }
}

/// Every case of `tests/fixtures/cases.tsv`.
pub(crate) fn cases() -> HashMap<usize, Case> {
    cached_cases().clone()
}

/// The cases of [`cases`], parsed once per test process.
pub(crate) fn cached_cases() -> &'static HashMap<usize, Case> {
    static CASES: OnceLock<HashMap<usize, Case>> = OnceLock::new();
    CASES.get_or_init(read_cases)
}

/// Reads every case of `tests/fixtures/cases.tsv`.
fn read_cases() -> HashMap<usize, Case> {
    let text = fixture_text("cases.tsv");
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(
        lines.next(),
        Some("case\tfield\tvalues"),
        "cases.tsv: column line"
    );
    let mut out: HashMap<usize, Case> = HashMap::new();
    for l in lines {
        let f: Vec<&str> = l.split('\t').collect();
        assert_eq!(f.len(), 3, "cases.tsv: bad row {l:?}");
        let id = parse(f[0]);
        out.entry(id)
            .or_insert_with(|| Case {
                id,
                fields: HashMap::new(),
            })
            .fields
            .insert(f[1].to_string(), f[2].to_string());
    }
    out
}

/// The values `v` in the type `T` (exact for the values of the fixtures).
pub(crate) fn conv<T: Float>(v: &[f64]) -> Vec<T> {
    v.iter().map(|&x| T::from_f64(x)).collect()
}

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Report {
    /// The rows of the function.
    pub(crate) rows: usize,
    /// The rows that must give an error.
    pub(crate) error_rows: usize,
}

impl Report {
    /// `(rows, error_rows)`: the counts that a test compares with the fixture.
    pub(crate) fn counts(self) -> (usize, usize) {
        (self.rows, self.error_rows)
    }
}

/// `err <= bound`, false for NaN: the form of every bound check of the helper.
fn within(err: f64, bound: f64) -> bool {
    err <= bound
}

fn error_matches<V>(want: &str, got: &Result<V, Error>) -> bool {
    if let Some(name) = want.strip_prefix("InvalidInput:") {
        matches!(got, Err(Error::InvalidInput { name: n, .. }) if *n == name)
    } else {
        matches!(got, Err(Error::NoValue { .. }))
    }
}

/// The output `i` of a result as `f64`, NaN when it is missing.
fn output<T: Float>(v: &[T], i: usize) -> f64 {
    v.get(i).map_or(f64::NAN, |y| y.to_f64())
}

/// Replays every row of `function` through `f(case, t, x)` in the type `T`.
///
/// - Column `error`: the result must be that error (`InvalidInput` with the argument name, or
///   `NoValue`).
/// - Route O, other rows: `|y - o| <= k * eps * scale`, `y` the output `i` (a row with scale
///   0 must give exactly `o`). Route S agreed with route O in the generator.
/// - A value row of a case with the field `n` has a composition of `n` entries.
pub(crate) fn replay<T, F>(function: &str, f: F) -> Report
where
    T: Float,
    F: Fn(&Case, T, &[T]) -> Result<Vec<T>, Error>,
{
    let file = file_of::<T>();
    let eps = T::EPSILON.to_f64();
    let all = cached_cases();
    let mut report = Report::default();
    let mut failures = Vec::new();
    for r in cached_rows::<T>().iter().filter(|r| r.key == function) {
        report.rows += 1;
        let at = format!(
            "{file} {} case {} t {} x {:?} i {:?}",
            r.key, r.case, r.t, r.x, r.i
        );
        let c = all
            .get(&r.case)
            .unwrap_or_else(|| panic!("{at}: no case {}", r.case));
        assert_eq!(c.id(), r.case, "{at}: case id");
        if let (Some(&n), None) = (c.get::<usize>("n").first(), &r.error) {
            assert_eq!(r.x.len(), n, "{at}: the composition needs n entries");
        }
        let got = f(c, T::from_f64(r.t), &conv::<T>(&r.x));
        if let Some(want) = &r.error {
            report.error_rows += 1;
            if !error_matches(want, &got) {
                failures.push(format!("{at}: expected {want}, got {got:?}"));
            }
            continue;
        }
        let i = r.i.unwrap_or(usize::MAX);
        let y = match got {
            Ok(v) => output(&v, i),
            Err(err) => {
                failures.push(format!("{at}: expected {:e}, got the error {err:?}", r.o));
                continue;
            }
        };
        let bound = r.k * eps * r.scale;
        if !within((y - r.o).abs(), bound) {
            failures.push(format!(
                "{at}: route O: got {y:e}, oracle {:e}, error {:e}, bound {bound:e}",
                r.o,
                (y - r.o).abs()
            ));
        }
    }
    assert!(report.rows > 0, "{file}: no rows of {function}");
    assert!(
        failures.is_empty(),
        "{file} {function}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
    report
}
