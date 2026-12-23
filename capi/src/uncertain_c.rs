//! C exports for numbers with an uncertainty: the `_u` and `_propagate` forms.
//!
//! Each export calls the `_propagate` function of the core crate, so the value of the result has
//! the bits of the plain call. An error writes nothing to the outputs.
use super::{
    Error, Fault, Float, RM_ACTIVITY_NULL_POINTER, RM_ACTIVITY_PANIC, RM_ACTIVITY_UNKNOWN_ERROR,
    RmActivityErrorDetail, at, count_u32, fault_of, finish, guard,
};
use core::ffi::c_char;
use ricemath_activity::uncertain::{Propagated, Unavailable, UncertainError};
use ricemath_activity::{uncertain_binary, uncertain_electrolyte};

/// A `std_dev` that is negative, infinite or NaN.
pub const RM_ACTIVITY_BAD_STD_DEV: i32 = 7;
/// A correlation matrix that is not symmetric, has a diagonal other than 1, or is not
/// positive semidefinite.
pub const RM_ACTIVITY_BAD_CORRELATION: i32 = 8;
/// The only output (or every output) is unavailable.
pub const RM_ACTIVITY_UNAVAILABLE: i32 = 9;
/// Note kind: the result is valid, an input is near its limit.
pub const RM_ACTIVITY_NOTE_NEAR_LIMIT: i32 = 1;
/// Note kind: the output is unavailable (value and `std_dev` are NaN).
pub const RM_ACTIVITY_NOTE_UNAVAILABLE: i32 = 2;

/// An input number with its standard deviation. The layout is frozen.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasured<T> {
    /// The nominal value.
    pub value: T,
    /// The standard deviation, in the unit of the value.
    pub std_dev: T,
}
/// An output number with its standard deviation and a note. The layout is frozen.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredOut<T> {
    /// The value, with the bits of the plain result.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// 0, or kind + 256 * (input position + 1).
    pub note: i32,
}

/// Return a static text for a note.
// SAFETY: this symbol has a unique name and the documented C ABI.
#[unsafe(no_mangle)]
pub extern "C" fn rm_activity_note_text(note: i32) -> *const c_char {
    match note & 255 {
        0 => c"nothing to report",
        1 => c"near_limit: an input is within 2 standard deviations of its limit; the result is valid",
        2 => c"unavailable: the output has a jump or no single finite slope; value and std_dev are NaN",
        _ => c"unknown note",
    }
    .as_ptr()
}

pub(crate) struct Spec<'a, const N: usize> {
    pos: [usize; N],
    names: [&'static str; N],
    params: &'a [&'a [&'a str]],
}
struct Row<T, const N: usize> {
    value: T,
    std_dev: T,
    note: i32,
    grad: [T; N],
}
type Outs<T, const N: usize, const M: usize> = [Result<Propagated<T, N>, Unavailable>; M];

fn panic_fault() -> Fault {
    Fault {
        code: RM_ACTIVITY_PANIC,
        field: "",
        reason: "the library had an internal error",
        found: None,
    }
}
fn null_fault(p: usize, field: &'static str) -> Fault {
    Fault {
        code: at(RM_ACTIVITY_NULL_POINTER, Some(p)),
        field,
        reason: "the pointer is null",
        found: None,
    }
}
fn pos_of<const N: usize>(spec: &Spec<'_, N>, name: &str) -> Option<usize> {
    spec.names
        .iter()
        .position(|n| *n == name)
        .and_then(|i| spec.pos.get(i).copied())
}
fn error_fault<const N: usize>(spec: &Spec<'_, N>, e: UncertainError) -> Fault {
    match e {
        UncertainError::BadStdDev { input } => Fault {
            code: at(RM_ACTIVITY_BAD_STD_DEV, pos_of(spec, input)),
            field: input,
            reason: "std_dev is negative, infinite or NaN",
            found: None,
        },
        UncertainError::BadCorrelation { reason } => Fault {
            code: RM_ACTIVITY_BAD_CORRELATION,
            field: "corr",
            reason,
            found: None,
        },
        UncertainError::Unavailable(u) => unavailable_fault(spec, u),
        UncertainError::Plain(e) => fault_of(&e, spec.params),
        _ => Fault {
            code: RM_ACTIVITY_UNKNOWN_ERROR,
            field: "",
            reason: "unknown error",
            found: None,
        },
    }
}
fn unavailable_fault<const N: usize>(spec: &Spec<'_, N>, u: Unavailable) -> Fault {
    let p = spec
        .names
        .iter()
        .position(|n| u.reason.contains(n))
        .and_then(|i| spec.pos.get(i).copied());
    Fault {
        code: at(RM_ACTIVITY_UNAVAILABLE, p),
        field: "",
        reason: u.reason,
        found: None,
    }
}
fn compute<T: Float, const N: usize, const M: usize>(
    spec: &Spec<'_, N>,
    f: impl FnOnce() -> Result<Outs<T, N, M>, UncertainError>,
) -> Result<[Row<T, N>; M], Fault> {
    let mut slot = None;
    if guard(|| {
        slot = Some(f());
        Ok::<(), Error>(())
    })
    .is_err()
    {
        return Err(panic_fault());
    }
    let outs = slot
        .ok_or_else(panic_fault)?
        .map_err(|e| error_fault(spec, e))?;
    let nan = T::from_f64(f64::NAN);
    if outs.iter().all(Result::is_err) {
        if let Some(Err(u)) = outs.first() {
            return Err(unavailable_fault(spec, *u));
        }
    }
    let mut outs = outs.into_iter();
    Ok(core::array::from_fn(|_| match outs.next() {
        Some(Ok(p)) => Row {
            value: p.output.value,
            std_dev: p.output.std_dev,
            note: p.output.warning.map_or(0, |w| {
                at(RM_ACTIVITY_NOTE_NEAR_LIMIT, pos_of(spec, w.input))
            }),
            grad: p.gradient,
        },
        Some(Err(u)) => Row {
            value: nan,
            std_dev: nan,
            note: unavailable_fault(spec, u).code - RM_ACTIVITY_UNAVAILABLE
                + RM_ACTIVITY_NOTE_UNAVAILABLE,
            grad: [nan; N],
        },
        None => Row {
            value: nan,
            std_dev: nan,
            note: 0,
            grad: [nan; N],
        },
    }))
}

/// # Safety
/// Pointers are valid as stated in the C header.
pub(crate) unsafe fn prop_entry<T: Float, const N: usize, const M: usize>(
    spec: &Spec<'_, N>,
    ptrs: (*const T, *const T, *const T),
    outs: (*mut T, *mut T, *mut i32, *mut T),
    detail: *mut RmActivityErrorDetail,
    f: impl FnOnce([T; N], [T; N], Option<&[[T; N]; N]>) -> Result<Outs<T, N, M>, UncertainError>,
) -> i32 {
    let (value, std_dev, corr) = ptrs;
    let (ov, os, on, og) = outs;
    let checks = [
        (value.is_null(), "value"),
        (std_dev.is_null(), "std_dev"),
        (ov.is_null(), "out_value"),
        (os.is_null(), "out_std_dev"),
        (on.is_null(), "out_note"),
    ];
    let result = if let Some((p, c)) = checks.iter().enumerate().find(|(_, c)| c.0) {
        Err(null_fault(p, c.1))
    } else {
        // SAFETY: nulls were checked; the C contract gives N readable numbers.
        let vs = unsafe { core::slice::from_raw_parts(value, N) };
        // SAFETY: as above.
        let ss = unsafe { core::slice::from_raw_parts(std_dev, N) };
        let v: [T; N] = core::array::from_fn(|i| vs.get(i).copied().unwrap_or(T::from_f64(0.0)));
        let s: [T; N] = core::array::from_fn(|i| ss.get(i).copied().unwrap_or(T::from_f64(0.0)));
        let c: Option<[[T; N]; N]> = (!corr.is_null()).then(|| {
            // SAFETY: the C contract gives N*N readable numbers when corr is not null.
            let cs = unsafe { core::slice::from_raw_parts(corr, N * N) };
            core::array::from_fn(|i| {
                core::array::from_fn(|j| cs.get(i * N + j).copied().unwrap_or(T::from_f64(0.0)))
            })
        });
        compute(spec, || f(v, s, c.as_ref()))
    };
    match result {
        Ok(rows) => {
            // SAFETY: the C contract gives M writable outputs.
            let ovs = unsafe { core::slice::from_raw_parts_mut(ov, M) };
            // SAFETY: as above.
            let oss = unsafe { core::slice::from_raw_parts_mut(os, M) };
            // SAFETY: as above.
            let ons = unsafe { core::slice::from_raw_parts_mut(on, M) };
            let ogs = if og.is_null() {
                &mut []
            } else {
                // SAFETY: the C contract gives M*N gradient entries when out_grad is not null.
                unsafe { core::slice::from_raw_parts_mut(og, M * N) }
            };
            for (k, r) in rows.iter().enumerate() {
                if let Some(x) = ovs.get_mut(k) {
                    *x = r.value;
                }
                if let Some(x) = oss.get_mut(k) {
                    *x = r.std_dev;
                }
                if let Some(x) = ons.get_mut(k) {
                    *x = r.note;
                }
                for (i, g) in r.grad.iter().enumerate() {
                    if let Some(x) = ogs.get_mut(k * N + i) {
                        *x = *g;
                    }
                }
            }
            finish(Ok(()), detail)
        }
        Err(e) => finish(Err(e), detail),
    }
}

/// # Safety
/// Pointers are valid as stated in the C header.
pub(crate) unsafe fn u_entry<T: Float, const N: usize, const M: usize>(
    spec: &Spec<'_, N>,
    inputs: [RmMeasured<T>; N],
    out: *mut RmMeasuredOut<T>,
    detail: *mut RmActivityErrorDetail,
    f: impl FnOnce([T; N], [T; N]) -> Result<Outs<T, N, M>, UncertainError>,
) -> i32 {
    let result = if out.is_null() {
        Err(null_fault(N, "out"))
    } else {
        let v = inputs.map(|m| m.value);
        let s = inputs.map(|m| m.std_dev);
        compute(spec, || f(v, s))
    };
    match result {
        Ok(rows) => {
            // SAFETY: the C contract gives M writable outputs.
            let outs = unsafe { core::slice::from_raw_parts_mut(out, M) };
            for (slot, r) in outs.iter_mut().zip(rows.iter()) {
                *slot = RmMeasuredOut {
                    value: r.value,
                    std_dev: r.std_dev,
                    note: r.note,
                };
            }
            finish(Ok(()), detail)
        }
        Err(e) => finish(Err(e), detail),
    }
}

macro_rules! mty {
    (m, $t:ty) => { RmMeasured<$t> };
    (c, $t:ty) => { $t };
}
macro_rules! ufn {
    ($doc:literal, ($u:ident, $p:ident, f64), ($u32:ident, $p32:ident, f32), $($rest:tt)*) => {
        ufn!(@one $doc, $u, $p, f64, $($rest)*);
        ufn!(@one $doc, $u32, $p32, f32, $($rest)*);
    };
    (@one $doc:literal, $u:ident, $p:ident, $t:ty, N=$n:literal, M=$m:literal,
     sig ($($a:ident: $k:ident),*), reals ($($r:ident),*), counts ($($c:ident),*),
     pos [$($pp:literal),*], $f:expr) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` is writable for the outputs of the function; `detail` is null or writable
        /// for one struct. Inputs are passed by value.
        // SAFETY: each exported symbol has a unique name and the documented C ABI.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $u($($a: mty!($k, $t)),*, out: *mut RmMeasuredOut<$t>, detail: *mut RmActivityErrorDetail) -> i32 {
            let spec = Spec::<$n> { pos: [$($pp),*], names: [$(stringify!($r)),*], params: &[$(&[stringify!($a)]),*] };
            // SAFETY: pointer requirements are the caller's contract.
            unsafe { u_entry::<$t, $n, $m>(&spec, [$($r),*], out, detail, |v, s| ($f)(v, s, None)) }
        }
        #[doc = $doc]
        ///
        /// Lower-level form: all real inputs in arrays, an optional n x n row-major
        /// correlation matrix, and the full gradient (outputs x inputs, row-major, may be null).
        ///
        /// # Safety
        /// Arrays are readable for the inputs; output arrays are writable for the outputs;
        /// `detail` is null or writable for one struct.
        // SAFETY: each exported symbol has a unique name and the documented C ABI.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $p(value: *const $t, std_dev: *const $t, $($c: $t,)* corr: *const $t,
            out_value: *mut $t, out_std_dev: *mut $t, out_note: *mut i32, out_grad: *mut $t,
            detail: *mut RmActivityErrorDetail) -> i32 {
            let spec = Spec::<$n> { pos: [$($pp),*], names: [$(stringify!($r)),*], params: &[$(&[stringify!($a)]),*] };
            // SAFETY: pointer requirements are the caller's contract.
            unsafe { prop_entry::<$t, $n, $m>(&spec, (value, std_dev, corr), (out_value, out_std_dev, out_note, out_grad), detail, $f) }
        }
    };
}
macro_rules! bin3 {
    ($doc:literal, $u:ident, $u32:ident, $p:ident, $p32:ident, $m:literal, $core:path, $wrap:expr) => {
        ufn!($doc, ($u, $p, f64), ($u32, $p32, f32), N = 3, M = $m,
            sig (a12: m, a21: m, x1: m), reals (a12, a21, x1), counts (),
            pos [0, 1, 2], |v, s, c| ($wrap)($core(v, s, c)));
    };
}
fn one<T, const N: usize>(
    r: Result<Propagated<T, N>, UncertainError>,
) -> Result<Outs<T, N, 1>, UncertainError> {
    r.map(|p| [Ok(p)])
}
fn pair<T, const N: usize>(
    r: Result<Outs<T, N, 2>, UncertainError>,
) -> Result<Outs<T, N, 2>, UncertainError> {
    r
}
bin3!(
    "Uncertain Margules ln gamma.",
    rm_activity_margules_ln_gamma_u,
    rm_activity_margules_ln_gamma_f32_u,
    rm_activity_margules_ln_gamma_propagate,
    rm_activity_margules_ln_gamma_f32_propagate,
    2,
    uncertain_binary::margules_ln_gamma_propagate,
    pair
);
bin3!(
    "Uncertain Margules excess Gibbs energy.",
    rm_activity_margules_gibbs_excess_u,
    rm_activity_margules_gibbs_excess_f32_u,
    rm_activity_margules_gibbs_excess_propagate,
    rm_activity_margules_gibbs_excess_f32_propagate,
    1,
    uncertain_binary::margules_gibbs_excess_propagate,
    one
);
bin3!(
    "Uncertain Margules ln gamma derivative.",
    rm_activity_margules_ln_gamma_dx_u,
    rm_activity_margules_ln_gamma_dx_f32_u,
    rm_activity_margules_ln_gamma_dx_propagate,
    rm_activity_margules_ln_gamma_dx_f32_propagate,
    2,
    uncertain_binary::margules_ln_gamma_dx_propagate,
    pair
);
bin3!(
    "Uncertain Margules stability.",
    rm_activity_margules_stability_u,
    rm_activity_margules_stability_f32_u,
    rm_activity_margules_stability_propagate,
    rm_activity_margules_stability_f32_propagate,
    1,
    uncertain_binary::margules_stability_propagate,
    one
);
bin3!(
    "Uncertain van Laar ln gamma.",
    rm_activity_van_laar_ln_gamma_u,
    rm_activity_van_laar_ln_gamma_f32_u,
    rm_activity_van_laar_ln_gamma_propagate,
    rm_activity_van_laar_ln_gamma_f32_propagate,
    2,
    uncertain_binary::van_laar_ln_gamma_propagate,
    pair
);
bin3!(
    "Uncertain van Laar excess Gibbs energy.",
    rm_activity_van_laar_gibbs_excess_u,
    rm_activity_van_laar_gibbs_excess_f32_u,
    rm_activity_van_laar_gibbs_excess_propagate,
    rm_activity_van_laar_gibbs_excess_f32_propagate,
    1,
    uncertain_binary::van_laar_gibbs_excess_propagate,
    one
);
bin3!(
    "Uncertain van Laar ln gamma derivative.",
    rm_activity_van_laar_ln_gamma_dx_u,
    rm_activity_van_laar_ln_gamma_dx_f32_u,
    rm_activity_van_laar_ln_gamma_dx_propagate,
    rm_activity_van_laar_ln_gamma_dx_f32_propagate,
    2,
    uncertain_binary::van_laar_ln_gamma_dx_propagate,
    pair
);
bin3!(
    "Uncertain van Laar stability.",
    rm_activity_van_laar_stability_u,
    rm_activity_van_laar_stability_f32_u,
    rm_activity_van_laar_stability_propagate,
    rm_activity_van_laar_stability_f32_propagate,
    1,
    uncertain_binary::van_laar_stability_propagate,
    one
);

macro_rules! dh2 {
    ($doc:literal, $u:ident, $u32:ident, $p:ident, $p32:ident, $core:path) => {
        ufn!($doc, ($u, $p, f64), ($u32, $p32, f32), N = 2, M = 1,
            sig (a: m, z_plus: c, z_minus: c, ionic_strength: m), reals (a, ionic_strength),
            counts (z_plus, z_minus), pos [0, 3],
            |v, s, c| one($core(v, s, count_u32("z_plus", z_plus)?, count_u32("z_minus", z_minus)?, c)));
    };
}
dh2!(
    "Uncertain Debye-Hueckel limiting law ln gamma.",
    rm_activity_dhll_ln_gamma_u,
    rm_activity_dhll_ln_gamma_f32_u,
    rm_activity_dhll_ln_gamma_propagate,
    rm_activity_dhll_ln_gamma_f32_propagate,
    uncertain_electrolyte::dhll_ln_gamma_propagate
);
dh2!(
    "Uncertain Davies ln gamma.",
    rm_activity_davies_ln_gamma_u,
    rm_activity_davies_ln_gamma_f32_u,
    rm_activity_davies_ln_gamma_propagate,
    rm_activity_davies_ln_gamma_f32_propagate,
    uncertain_electrolyte::davies_ln_gamma_propagate
);
ufn!("Uncertain extended Debye-Hueckel ln gamma.",
    (rm_activity_edh_ln_gamma_u, rm_activity_edh_ln_gamma_propagate, f64),
    (rm_activity_edh_ln_gamma_f32_u, rm_activity_edh_ln_gamma_f32_propagate, f32),
    N = 3, M = 1,
    sig (a: m, ba: m, z_plus: c, z_minus: c, ionic_strength: m), reals (a, ba, ionic_strength),
    counts (z_plus, z_minus), pos [0, 1, 4],
    |v, s, c| one(uncertain_electrolyte::edh_ln_gamma_propagate(v, s, count_u32("z_plus", z_plus)?, count_u32("z_minus", z_minus)?, c)));
macro_rules! pitzer {
    ($doc:literal, $u:ident, $u32:ident, $p:ident, $p32:ident, $core:path) => {
        ufn!($doc, ($u, $p, f64), ($u32, $p32, f32), N = 6, M = 1,
            sig (a_phi: m, beta0: m, beta1: m, c_phi: m, alpha: m, z_m: c, z_x: c, nu_m: c, nu_x: c, molality: m),
            reals (a_phi, beta0, beta1, c_phi, alpha, molality), counts (z_m, z_x, nu_m, nu_x),
            pos [0, 1, 2, 3, 4, 9],
            |v, s, c| one($core(v, s, count_u32("z_m", z_m)?, count_u32("z_x", z_x)?, count_u32("nu_m", nu_m)?, count_u32("nu_x", nu_x)?, c)));
    };
}
pitzer!(
    "Uncertain Pitzer mean ionic ln gamma.",
    rm_activity_pitzer_ln_gamma_u,
    rm_activity_pitzer_ln_gamma_f32_u,
    rm_activity_pitzer_ln_gamma_propagate,
    rm_activity_pitzer_ln_gamma_f32_propagate,
    uncertain_electrolyte::pitzer_ln_gamma_propagate
);
pitzer!(
    "Uncertain Pitzer osmotic coefficient.",
    rm_activity_pitzer_osmotic_coefficient_u,
    rm_activity_pitzer_osmotic_coefficient_f32_u,
    rm_activity_pitzer_osmotic_coefficient_propagate,
    rm_activity_pitzer_osmotic_coefficient_f32_propagate,
    uncertain_electrolyte::pitzer_osmotic_coefficient_propagate
);
