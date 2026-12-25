//! Native results of every fixture row through the numbered wire call (see docs/wasm.md).
//!
//! Stdout: one `R` line per row (type, function, case, arguments, results as 16 hex digits of
//! `to_bits`, status, detail or `-`), then `END <count>`. Rows the wire cannot state (a mutated
//! argument, or a work or output slice that the module allocates) are counted on stderr.
use core::fmt::Write as _;
use ricemath_activity::Error;
use ricemath_activity_wasm::{FUNCTION_NAMES, Fault, call};
use std::collections::HashMap;
use std::io::Write as _;
use std::process::ExitCode;

type Cases = HashMap<(usize, String), Vec<f64>>;

macro_rules! data {
    ($ty:literal, $p:literal) => {
        ($ty, include_str!(concat!("../../tests/", $p)))
    };
}

/// Fixture files: (type, text). The first two have no mutated arguments.
const FILES: [(&str, &str); 10] = [
    data!("f64", "fixtures/values.tsv"),
    data!("f32", "fixtures/values_f32.tsv"),
    data!("f64", "data/binary_dx.tsv"),
    data!("f32", "data/binary_dx_f32.tsv"),
    data!("f64", "data/nrtl_dn.tsv"),
    data!("f32", "data/nrtl_dn_f32.tsv"),
    data!("f64", "data/regular_dn.tsv"),
    data!("f32", "data/regular_dn_f32.tsv"),
    data!("f64", "data/uniquac_dn.tsv"),
    data!("f32", "data/uniquac_dn_f32.tsv"),
];
const CASES: &str = include_str!("../../tests/fixtures/cases.tsv");
const DERIVATIVES_T: &str = include_str!("../../tests/data/derivatives_t.tsv");
const DERIVATIVES_N: &str = include_str!("../../tests/data/derivatives_n.tsv");
const UNIFAC_DERIVATIVES: &str = include_str!("../../tests/data/unifac_derivatives.tsv");
const ELECTROLYTE: &str = include_str!("../../tests/data/electrolyte.tsv");

fn note(text: &str) {
    let _ = writeln!(std::io::stderr(), "{text}");
}

fn num(s: &str) -> Result<f64, String> {
    s.parse::<f64>()
        .map_err(|e| format!("bad number {s:?}: {e}"))
}

fn list(s: &str) -> Result<Vec<f64>, String> {
    if s == "-" {
        Ok(Vec::new())
    } else {
        s.split(',').map(num).collect()
    }
}

fn rows(text: &str) -> impl Iterator<Item = &str> {
    text.lines().filter(|l| !l.starts_with('#')).skip(1)
}

fn cases() -> Result<Cases, String> {
    let mut out = Cases::new();
    for line in rows(CASES) {
        let f: Vec<&str> = line.split('\t').collect();
        let [id, name, values] = f[..] else {
            return Err(format!("bad case row {line:?}"));
        };
        let id = id.parse().map_err(|e| format!("case {id:?}: {e}"))?;
        out.insert((id, name.to_string()), list(values)?);
    }
    Ok(out)
}

fn slot(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// The arguments of one row, in the wire order of docs/wasm.md.
struct Row<'a> {
    cases: &'a Cases,
    id: usize,
    t: f64,
    x: &'a [f64],
}

impl Row<'_> {
    fn get(&self, name: &str) -> Vec<f64> {
        let key = (self.id, name.to_string());
        self.cases.get(&key).cloned().unwrap_or_default()
    }
    fn one(&self, name: &str) -> f64 {
        self.get(name).first().copied().unwrap_or(f64::NAN)
    }
    fn list(&self, out: &mut Vec<f64>, name: &str) {
        let v = self.get(name);
        out.push(slot(v.len()));
        out.extend(v);
    }
    fn table(&self, out: &mut Vec<f64>, n: f64) {
        out.push(n);
        for name in ["a", "b", "e", "f"] {
            self.list(out, name);
        }
    }
    fn tail(&self, out: &mut Vec<f64>) {
        out.push(self.t);
        out.extend_from_slice(self.x);
    }
    /// Wire arguments of functions 34 to 46 (`alpha_dt` is `alpha / 1024`, as in the Rust test).
    fn derivative_args(&self, function: u32) -> Vec<f64> {
        if matches!(function, 41..=46) {
            return self.args(14).unwrap_or_default();
        }
        let mut o = Vec::new();
        if matches!(function, 38 | 39) {
            self.list(&mut o, "r");
            self.list(&mut o, "q");
        }
        self.table(&mut o, self.one("n"));
        if matches!(function, 36 | 37) {
            let alpha = self.get("alpha");
            self.list(&mut o, "alpha");
            o.push(slot(alpha.len()));
            o.extend(alpha.iter().map(|v| v / 1024.0));
        }
        self.tail(&mut o);
        o
    }
    fn args(&self, function: u32) -> Option<Vec<f64>> {
        let mut o = Vec::new();
        match function {
            0..=3 | 19..=22 => o.extend([self.one("a12"), self.one("a21"), *self.x.first()?]),
            4..=9 | 23 | 26 => {
                if matches!(function, 8 | 9 | 26) {
                    self.list(&mut o, "r");
                    self.list(&mut o, "q");
                }
                self.table(&mut o, self.one("n"));
                if matches!(function, 6 | 7 | 23) {
                    self.list(&mut o, "alpha");
                }
                self.tail(&mut o);
            }
            10..=13 | 24 | 25 => {
                self.list(&mut o, "v");
                self.list(&mut o, "delta");
                self.tail(&mut o);
            }
            14..=17 => {
                o.extend([self.one("n"), self.one("m")]);
                for name in ["R", "Q", "main", "nu"] {
                    self.list(&mut o, name);
                }
                let pm = self.get("pm").first().copied();
                self.table(&mut o, pm.unwrap_or_else(|| self.one("m")));
                self.tail(&mut o);
            }
            27 | 28 => {
                self.list(&mut o, "psat");
                o.push(slot(self.x.len()));
                o.extend_from_slice(self.x);
                o.push(0.0);
            }
            _ => return None,
        }
        Some(o)
    }
}

fn hex(v: &[f64]) -> String {
    let p: Vec<String> = v.iter().map(|x| format!("{:016x}", x.to_bits())).collect();
    if p.is_empty() {
        "-".into()
    } else {
        p.join(",")
    }
}

/// The status (kind of the C error code) and the detail field of a core error.
fn status(e: &Error) -> (u32, String) {
    match e {
        Error::InvalidInput { name, .. } => (1, (*name).to_string()),
        Error::NoValue { .. } => (2, "-".to_string()),
        Error::NotConverged { .. } => (3, "-".to_string()),
        _ => (6, "-".to_string()),
    }
}

/// The status and detail field that the error column of a row states.
fn wanted(error: &str) -> (u32, String) {
    match error {
        "-" => (0, "-".to_string()),
        "NoValue" => (2, "-".to_string()),
        _ => (1, error.trim_start_matches("InvalidInput:").to_string()),
    }
}

fn one_call(ty: &str, function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    if ty == "f32" {
        call::<f32>(function, args, out)
    } else {
        call::<f64>(function, args, out)
    }
}

/// Function 18 has no fixture row: three calls of its own per type.
fn own_rows(text: &mut String) -> Result<(), String> {
    for ty in ["f64", "f32"] {
        for (n, g) in [(1.0, 1.0), (2.0, 2.0), (6.0, 9.0)] {
            let mut out = Vec::new();
            one_call(ty, 18, &[n, g], &mut out).map_err(|e| format!("function 18: {e:?}"))?;
            let _ = writeln!(
                text,
                "R\t{ty}\t18\t0\t{}\t{}\t0\t-",
                hex(&[n, g]),
                hex(&out)
            );
        }
    }
    Ok(())
}

/// Functions 29 to 33: the rows of `electrolyte.tsv` and two invalid inputs each, checked
/// against the mpmath values with the tolerance of `tests/electrolyte.rs`. Returns the row count.
fn electrolyte_rows(text: &mut String) -> Result<usize, String> {
    let mut calls: Vec<(usize, Vec<f64>, Option<f64>)> = Vec::new();
    for line in rows(ELECTROLYTE) {
        let f: Vec<&str> = line.split('\t').collect();
        let [name, args, value] = f[..] else {
            return Err(format!("bad electrolyte row {line:?}"));
        };
        let function = FUNCTION_NAMES.iter().position(|n| n.to_str() == Ok(name));
        let function = function.ok_or_else(|| format!("unknown function in {line:?}"))?;
        let mut args = list(args)?;
        // The table states the fixed Pitzer `b` at position 5; the wire does not.
        if function >= 32 && args.len() > 5 {
            args.remove(5);
        }
        calls.push((function, args, Some(num(value)?)));
    }
    for function in 29..=33 {
        let valid = calls.iter().find(|c| c.0 == function);
        let valid = valid.ok_or_else(|| format!("no row for function {function}"))?;
        let (mut first, mut last) = (valid.1.clone(), valid.1.clone());
        if let Some(v) = first.first_mut() {
            *v = f64::NAN;
        }
        if let Some(v) = last.last_mut() {
            *v = -1.0;
        }
        calls.push((function, first, None));
        calls.push((function, last, None));
    }
    for (function, args, want) in &calls {
        let number = u32::try_from(*function).map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        let (code, detail) = match one_call("f64", number, args, &mut out) {
            Ok(()) => (0, "-".to_string()),
            Err(Fault::Core(e)) => status(&e),
            Err(Fault::BadCall(why)) => return Err(format!("BadCall ({why}): {args:?}")),
        };
        let close = match (want, out.first()) {
            (Some(w), Some(got)) => (got - w).abs() <= 1e-12 * w.abs().max(1.0),
            (None, None) => code == 1,
            _ => false,
        };
        if !close {
            return Err(format!("function {function} differs for {args:?}"));
        }
        let (a, r) = (hex(args), hex(&out));
        let _ = writeln!(text, "R\tf64\t{function}\t0\t{a}\t{r}\t{code}\t{detail}");
    }
    Ok(calls.len())
}

/// Functions 34 to 46: the rows of `derivatives_t.tsv`, `derivatives_n.tsv` and `unifac_derivatives.tsv` through the wire
/// at the tolerance of their Rust tests, and one invalid temperature each. Returns the row count.
fn derivative_rows(text: &mut String) -> Result<usize, String> {
    let all = cases()?;
    let mut count = 0;
    let mut invalid: Vec<(u32, Vec<f64>)> = Vec::new();
    for line in rows(DERIVATIVES_T)
        .chain(rows(DERIVATIVES_N))
        .chain(rows(UNIFAC_DERIVATIVES))
    {
        let f: Vec<&str> = line.split('\t').collect();
        let [name, id, t, x, o, scale, k] = f[..] else {
            return Err(format!("bad derivative row {line:?}"));
        };
        let function = FUNCTION_NAMES.iter().position(|n| n.to_str() == Ok(name));
        let function = function.ok_or_else(|| format!("unknown function in {line:?}"))?;
        let function = u32::try_from(function).map_err(|e| e.to_string())?;
        let (id, t, x) = (
            id.parse::<usize>().map_err(|e| e.to_string())?,
            num(t)?,
            list(x)?,
        );
        let row = Row {
            cases: &all,
            id,
            t,
            x: &x,
        };
        let args = row.derivative_args(function);
        let mut out = Vec::new();
        one_call("f64", function, &args, &mut out).map_err(|e| format!("{line:?}: {e:?}"))?;
        let bound = num(scale)? * num(k)? * f64::EPSILON;
        let want = list(o)?;
        if want.len() != out.len() || want.iter().zip(&out).any(|(w, g)| (w - g).abs() > bound) {
            return Err(format!("function {function} differs for {line:?}"));
        }
        let mut bad = args.clone();
        let at = bad.len() - x.len() - 1;
        if let Some(v) = bad.get_mut(at) {
            *v = -1.0;
        }
        if !invalid.iter().any(|c| c.0 == function) {
            invalid.push((function, bad));
        }
        let _ = writeln!(
            text,
            "R\tf64\t{function}\t{id}\t{}\t{}\t0\t-",
            hex(&args),
            hex(&out)
        );
        count += 1;
    }
    for (function, args) in &invalid {
        let mut out = Vec::new();
        let Err(Fault::Core(e)) = one_call("f64", *function, args, &mut out) else {
            return Err(format!("function {function}: no error for t = -1"));
        };
        let (code, detail) = status(&e);
        let _ = writeln!(
            text,
            "R\tf64\t{function}\t0\t{}\t{}\t{code}\t{detail}",
            hex(args),
            hex(&out)
        );
        count += 1;
    }
    Ok(count)
}

fn run() -> Result<(), String> {
    let all = cases()?;
    let mut text = String::new();
    let (mut count, mut skipped, mut bad) = (0_usize, 0_usize, 0_usize);
    for (k, (ty, file)) in FILES.iter().enumerate() {
        for line in rows(file) {
            let f: Vec<&str> = line.split('\t').collect();
            let [name, id, t, x, change, error, ..] = f[..] else {
                return Err(format!("bad row {line:?}"));
            };
            let function = FUNCTION_NAMES.iter().position(|n| n.to_str() == Ok(name));
            let function = function.ok_or_else(|| format!("unknown function in {line:?}"))?;
            let function = u32::try_from(function).map_err(|e| e.to_string())?;
            let own_slice = error == "InvalidInput:work" || error == "InvalidInput:out";
            if (k >= 2 && change != "-") || own_slice {
                skipped += 1;
                continue;
            }
            let id = id.parse::<usize>().map_err(|e| format!("{line:?}: {e}"))?;
            let x = list(x)?;
            let t = if t == "-" { f64::NAN } else { num(t)? };
            let row = Row {
                cases: &all,
                id,
                t,
                x: &x,
            };
            let args = row
                .args(function)
                .ok_or_else(|| format!("no arguments for {line:?}"))?;
            let mut out = Vec::new();
            let result = one_call(ty, function, &args, &mut out);
            let (code, detail) = match &result {
                Ok(()) => (0, "-".to_string()),
                Err(Fault::Core(e)) => status(e),
                // An error row with a wrong count of values (a composition longer than n)
                // cannot reach the core through the wire: the wire count check comes first.
                Err(Fault::BadCall(_)) if error != "-" => {
                    skipped += 1;
                    continue;
                }
                Err(Fault::BadCall(why)) => return Err(format!("BadCall ({why}): {line:?}")),
            };
            if !matches!(function, 27 | 28) && wanted(error) != (code, detail.clone()) {
                bad += 1;
                note(&format!("wrong status {code} {detail} for {line:?}"));
            }
            let (a, r) = (hex(&args), hex(&out));
            let _ = writeln!(
                text,
                "R\t{ty}\t{function}\t{id}\t{a}\t{r}\t{code}\t{detail}"
            );
            count += 1;
        }
    }
    own_rows(&mut text)?;
    count += 6;
    // Opt-in: the Python, Perl and R replays read this output and do not have these functions.
    if std::env::args().any(|a| a == "electrolyte") {
        count += electrolyte_rows(&mut text)?;
    }
    if std::env::args().any(|a| a == "derivatives") {
        count += derivative_rows(&mut text)?;
    }
    if bad > 0 {
        return Err(format!("{bad} rows with a wrong status"));
    }
    note(&format!(
        "fixture_results: {count} rows, {skipped} rows not stated on the wire"
    ));
    let _ = writeln!(text, "END {count}");
    std::io::stdout()
        .write_all(text.as_bytes())
        .map_err(|e| e.to_string())
}

fn main() -> ExitCode {
    if let Err(why) = run() {
        note(&format!("fixture_results: {why}"));
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
