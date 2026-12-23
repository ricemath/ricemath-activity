//! Numbers with an uncertainty for the WebAssembly module: the same functions as the plain
//! calls, with a value and a standard deviation for each real input.
//!
//! Wire format of the arguments: for each real input in the order of the plain function, the
//! value and then the standard deviation; whole-number inputs (charges, counts) as in the plain
//! call. Result: for each output, `kind` (0 valid, 1 `near_limit`, 2 unavailable), `value`,
//! `std_dev` and the full gradient. The text buffer holds one NUL-ended text for each output
//! (the input of a `near_limit` warning or the reason of an unavailable output); after an error it
//! holds the message. The inputs count as independent.
use super::{Fault, MAX, Reader, address, count, parameters};
use core::cell::RefCell;
use ricemath_activity::uncertain::{Propagated, Unavailable, UncertainError};
use ricemath_activity::{Error, Float, uncertain_binary as ub, uncertain_electrolyte as ue};

/// A `std_dev` that is negative, infinite or NaN.
pub const RM_ACTIVITY_WASM_BAD_STD_DEV: i32 = 101;
/// A correlation matrix the core refuses.
pub const RM_ACTIVITY_WASM_BAD_CORRELATION: i32 = 102;
/// Every output is unavailable.
pub const RM_ACTIVITY_WASM_UNAVAILABLE: i32 = 103;

#[derive(Default)]
struct Store {
    args: Vec<f64>,
    out: Vec<f64>,
    text: Vec<u8>,
}
std::thread_local! { static STORE: RefCell<Store> = RefCell::new(Store::default()); }

type Pairs<T, const N: usize> = ([T; N], [T; N]);
type Outs<T, const N: usize, const M: usize> = [Result<Propagated<T, N>, Unavailable>; M];

fn pairs<T: Float, const N: usize>(r: &mut Reader<'_>) -> Result<Pairs<T, N>, Fault> {
    let mut v = [T::from_f64(0.0); N];
    let mut s = v;
    for (a, b) in v.iter_mut().zip(s.iter_mut()) {
        *a = r.scalar()?;
        *b = r.scalar()?;
    }
    Ok((v, s))
}

fn put(st: &mut Store, text: &str) {
    st.text.extend_from_slice(text.as_bytes());
    st.text.push(0);
}

fn emit<T: Float, const N: usize, const M: usize>(
    outs: Outs<T, N, M>,
    st: &mut Store,
) -> Result<(), UncertainError> {
    if outs.iter().all(Result::is_err) {
        if let Some(Err(u)) = outs.first() {
            return Err(UncertainError::Unavailable(*u));
        }
    }
    for o in outs {
        match o {
            Ok(p) => {
                let name = p.output.warning.map_or("", |w| w.input);
                st.out.push(if name.is_empty() { 0.0 } else { 1.0 });
                st.out.push(p.output.value.to_f64());
                st.out.push(p.output.std_dev.to_f64());
                st.out.extend(p.gradient.iter().map(|g| g.to_f64()));
                put(st, name);
            }
            Err(u) => {
                st.out.push(2.0);
                st.out.extend(core::iter::repeat_n(f64::NAN, N + 2));
                put(st, u.reason);
            }
        }
    }
    Ok(())
}

enum UErr {
    Wire,
    Core(UncertainError),
    Fault(Fault),
}
impl From<Fault> for UErr {
    fn from(f: Fault) -> Self {
        Self::Fault(f)
    }
}
impl From<UncertainError> for UErr {
    fn from(e: UncertainError) -> Self {
        Self::Core(e)
    }
}

type Corr<'a, T, const N: usize> = Option<&'a [[T; N]; N]>;
type PairFn<T> =
    for<'a> fn([T; 3], [T; 3], Corr<'a, T, 3>) -> Result<Outs<T, 3, 2>, UncertainError>;
type OneFn<T> =
    for<'a> fn([T; 3], [T; 3], Corr<'a, T, 3>) -> Result<Propagated<T, 3>, UncertainError>;

fn dispatch<T: Float>(function: u32, r: &mut Reader<'_>, st: &mut Store) -> Result<(), UErr> {
    let pair: Option<PairFn<T>> = match function {
        0 => Some(ub::margules_ln_gamma_propagate),
        2 => Some(ub::van_laar_ln_gamma_propagate),
        19 => Some(ub::margules_ln_gamma_dx_propagate),
        21 => Some(ub::van_laar_ln_gamma_dx_propagate),
        _ => None,
    };
    let one: Option<OneFn<T>> = match function {
        1 => Some(ub::margules_gibbs_excess_propagate),
        3 => Some(ub::van_laar_gibbs_excess_propagate),
        20 => Some(ub::margules_stability_propagate),
        22 => Some(ub::van_laar_stability_propagate),
        _ => None,
    };
    if let Some(f) = pair {
        let (v, s) = pairs::<T, 3>(r)?;
        emit(f(v, s, None)?, st)?;
    } else if let Some(f) = one {
        let (v, s) = pairs::<T, 3>(r)?;
        emit([Ok(f(v, s, None)?)], st)?;
    } else if matches!(function, 29 | 31) {
        let (a, sa) = pairs::<T, 1>(r)?;
        let (zp, zm) = (count::<T>("z_plus", r)?, count::<T>("z_minus", r)?);
        let (i, si) = pairs::<T, 1>(r)?;
        let ([a, i], [sa, si]) = ([a[0], i[0]], [sa[0], si[0]]);
        let p = if function == 29 {
            ue::dhll_ln_gamma_propagate([a, i], [sa, si], zp, zm, None)?
        } else {
            ue::davies_ln_gamma_propagate([a, i], [sa, si], zp, zm, None)?
        };
        emit([Ok(p)], st)?;
    } else if function == 30 {
        let (a, sa) = pairs::<T, 2>(r)?;
        let (zp, zm) = (count::<T>("z_plus", r)?, count::<T>("z_minus", r)?);
        let (i, si) = pairs::<T, 1>(r)?;
        let (v, s) = ([a[0], a[1], i[0]], [sa[0], sa[1], si[0]]);
        emit([Ok(ue::edh_ln_gamma_propagate(v, s, zp, zm, None)?)], st)?;
    } else if matches!(function, 32 | 33) {
        let (a, sa) = pairs::<T, 5>(r)?;
        let ints = (
            count::<T>("z_m", r)?,
            count::<T>("z_x", r)?,
            count::<T>("nu_m", r)?,
            count::<T>("nu_x", r)?,
        );
        let (m, sm) = pairs::<T, 1>(r)?;
        let mut v = [m[0]; 6];
        let mut s = [sm[0]; 6];
        for ((d, x), (e, y)) in v.iter_mut().zip(a).zip(s.iter_mut().zip(sa)) {
            *d = x;
            *e = y;
        }
        let p = if function == 32 {
            ue::pitzer_ln_gamma_propagate(v, s, ints.0, ints.1, ints.2, ints.3, None)?
        } else {
            ue::pitzer_osmotic_coefficient_propagate(v, s, ints.0, ints.1, ints.2, ints.3, None)?
        };
        emit([Ok(p)], st)?;
    } else {
        return Err(UErr::Wire);
    }
    if r.0.is_empty() {
        Ok(())
    } else {
        Err(UErr::Wire)
    }
}

fn plain_code(e: &Error, function: u32) -> i32 {
    ricemath_activity_capi::fault_of(e, parameters(function))
        .detail()
        .code
}

fn run<T: Float>(function: u32) -> i32 {
    STORE.with(|cell| {
        let mut st = cell.borrow_mut();
        let args = core::mem::take(&mut st.args);
        st.out.clear();
        st.text.clear();
        let result = dispatch::<T>(function, &mut Reader(&args), &mut st);
        st.args = args;
        let (code, message) = match result {
            Ok(()) => return 0,
            Err(UErr::Wire | UErr::Fault(Fault::BadCall(_))) => {
                (super::RM_ACTIVITY_WASM_BAD_CALL, String::new())
            }
            Err(UErr::Fault(Fault::Core(e)) | UErr::Core(UncertainError::Plain(e))) => {
                (plain_code(&e, function), format!("{e}"))
            }
            Err(UErr::Core(UncertainError::BadStdDev { input })) => (
                RM_ACTIVITY_WASM_BAD_STD_DEV,
                format!("std_dev of {input} is negative, infinite or NaN"),
            ),
            Err(UErr::Core(UncertainError::BadCorrelation { reason })) => {
                (RM_ACTIVITY_WASM_BAD_CORRELATION, reason.to_string())
            }
            Err(UErr::Core(UncertainError::Unavailable(u))) => {
                (RM_ACTIVITY_WASM_UNAVAILABLE, u.reason.to_string())
            }
            Err(UErr::Core(_)) => (super::RM_ACTIVITY_WASM_BAD_CALL, String::new()),
        };
        st.out.clear();
        st.text.clear();
        put(&mut st, &message);
        code
    })
}

/// Call a function with uncertain arguments; see the module doc for the wire format. The
/// return value is the status code (0, the plain codes, or 100 to 103).
pub fn call_u<T: Float>(
    function: u32,
    args: &[f64],
    out: &mut Vec<f64>,
    text: &mut Vec<u8>,
) -> i32 {
    STORE.with(|cell| cell.borrow_mut().args = args.to_vec());
    let code = run::<T>(function);
    STORE.with(|cell| {
        let st = cell.borrow();
        out.clone_from(&st.out);
        text.clone_from(&st.text);
    });
    code
}

/// Reserve the argument area; returns its address, or 0.
// SAFETY: unique symbol with the documented C ABI.
#[unsafe(no_mangle)]
pub extern "C" fn rm_activity_wasm_u_args(count: u32) -> u32 {
    STORE.with(|cell| {
        let mut st = cell.borrow_mut();
        st.out.clear();
        st.text.clear();
        let n = usize::try_from(count).unwrap_or(usize::MAX);
        st.args.clear();
        if n > MAX {
            return 0;
        }
        st.args.resize(n, 0.0);
        address(st.args.as_ptr())
    })
}
/// Run a function; `single` is 0 for f64, else f32.
// SAFETY: unique symbol with the documented C ABI.
#[unsafe(no_mangle)]
pub extern "C" fn rm_activity_wasm_u_call(function: u32, single: u32) -> i32 {
    if single == 0 {
        run::<f64>(function)
    } else {
        run::<f32>(function)
    }
}
/// Address of the result numbers.
// SAFETY: unique symbol with the documented C ABI.
#[unsafe(no_mangle)]
pub extern "C" fn rm_activity_wasm_u_result_ptr() -> u32 {
    STORE.with(|c| address(c.borrow().out.as_ptr()))
}
/// Count of result numbers.
// SAFETY: unique symbol with the documented C ABI.
#[unsafe(no_mangle)]
pub extern "C" fn rm_activity_wasm_u_result_len() -> u32 {
    STORE.with(|c| u32::try_from(c.borrow().out.len()).unwrap_or(0))
}
/// Address of the text buffer.
// SAFETY: unique symbol with the documented C ABI.
#[unsafe(no_mangle)]
pub extern "C" fn rm_activity_wasm_u_text_ptr() -> u32 {
    STORE.with(|c| address(c.borrow().text.as_ptr()))
}
/// Length of the text buffer in bytes.
// SAFETY: unique symbol with the documented C ABI.
#[unsafe(no_mangle)]
pub extern "C" fn rm_activity_wasm_u_text_len() -> u32 {
    STORE.with(|c| u32::try_from(c.borrow().text.len()).unwrap_or(0))
}
/// Name of a status code 101 to 103 as a NUL-ended text; 0 for another code.
// SAFETY: unique symbol with the documented C ABI.
#[unsafe(no_mangle)]
pub extern "C" fn rm_activity_wasm_u_status_name(status: i32) -> u32 {
    match status {
        RM_ACTIVITY_WASM_BAD_STD_DEV => address(c"bad_std_dev".as_ptr()),
        RM_ACTIVITY_WASM_BAD_CORRELATION => address(c"bad_correlation".as_ptr()),
        RM_ACTIVITY_WASM_UNAVAILABLE => address(c"unavailable".as_ptr()),
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run_args(function: u32, args: &[f64]) -> (i32, Vec<f64>, Vec<u8>) {
        let (mut out, mut text) = (Vec::new(), Vec::new());
        let code = call_u::<f64>(function, args, &mut out, &mut text);
        (code, out, text)
    }
    #[test]
    fn value_has_plain_bits_and_zero_std_dev_is_exact() {
        let (code, out, _) = run_args(1, &[1.3, 0.0, 0.7, 0.0, 0.35, 0.0]);
        assert_eq!(code, 0);
        let mut plain = Vec::new();
        super::super::call::<f64>(1, &[1.3, 0.7, 0.35], &mut plain).unwrap();
        assert_eq!(
            out.get(1).map(|v| v.to_bits()),
            plain.first().map(|v| v.to_bits())
        );
        assert_eq!(out.get(2).copied(), Some(0.0));
    }
    #[test]
    fn bad_std_dev_names_std_dev() {
        let (code, out, text) = run_args(1, &[1.3, -1.0, 0.7, 0.0, 0.35, 0.0]);
        assert_eq!(code, RM_ACTIVITY_WASM_BAD_STD_DEV);
        assert_eq!(out.len(), 0);
        assert!(String::from_utf8_lossy(&text).contains("std_dev"));
    }
    #[test]
    fn near_limit_gives_the_result_with_the_input_name() {
        let (code, out, text) = run_args(1, &[1.3, 0.0, 0.7, 0.0, 0.99, 0.01]);
        assert_eq!(code, 0);
        assert_eq!(out.first().copied(), Some(1.0));
        assert_eq!(text, b"x1\0");
    }
}
