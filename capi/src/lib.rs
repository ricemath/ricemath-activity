//! Stateless C bindings for activity models.
#![cfg_attr(not(feature = "std"), no_std)]
use core::ffi::c_char;
mod number_forms;
pub use number_forms::*;
/// Exact C ratio; denominator must be nonzero. Results are reduced with positive denominators.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmRatio {
    /// Signed numerator.
    pub num: i64,
    /// Signed denominator on input; positive on success.
    pub den: i64,
}
mod uncertain_c;
pub use uncertain_c::*;
// Hosted static and dynamic libraries use the platform panic runtime.
// Freestanding targets keep the no_std panic handler below.
#[cfg(all(not(feature = "std"), not(target_os = "none")))]
extern crate std;
use ricemath_activity::{
    Error, Float, Groups, Interaction, binary, derivatives_n, derivatives_t, electrolyte, nrtl,
    regular, unifac, unifac_derivatives, unifac_dortmund, uniquac, vle, wilson,
};
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    // Core functions return errors. A static library is the last Rust artifact of a
    // firmware image and must hold the panic handler.
    loop {
        core::hint::spin_loop();
    }
}
/// Success.
pub const RM_ACTIVITY_OK: i32 = 0;
/// Invalid input (`Error::InvalidInput`).
pub const RM_ACTIVITY_INVALID_INPUT: i32 = 1;
/// No finite value (`Error::NoValue`).
pub const RM_ACTIVITY_NO_VALUE: i32 = 2;
/// Iteration failed (`Error::NotConverged`).
pub const RM_ACTIVITY_NOT_CONVERGED: i32 = 3;
/// A required pointer is null.
pub const RM_ACTIVITY_NULL_POINTER: i32 = 4;
/// A Rust panic was caught.
pub const RM_ACTIVITY_PANIC: i32 = 5;
/// A core error variant unknown to this version.
pub const RM_ACTIVITY_UNKNOWN_ERROR: i32 = 6;
/// Wilson scratch values per component.
pub const RM_ACTIVITY_WILSON_WORK: usize = ricemath_activity::WILSON_WORK;
/// NRTL scratch values per component.
pub const RM_ACTIVITY_NRTL_WORK: usize = ricemath_activity::NRTL_WORK;
/// UNIQUAC scratch values per component.
pub const RM_ACTIVITY_UNIQUAC_WORK: usize = ricemath_activity::UNIQUAC_WORK;
/// Molar gas constant in J/(mol K).
pub const RM_ACTIVITY_GAS_CONSTANT: f64 = ricemath_activity::GAS_CONSTANT;
/// The expected count is valid.
pub const RM_ACTIVITY_DETAIL_EXPECTED: u32 = 1;
/// The found count is valid.
pub const RM_ACTIVITY_DETAIL_FOUND: u32 = 2;
/// The index is valid.
pub const RM_ACTIVITY_DETAIL_INDEX: u32 = 4;
/// The expected floating value is valid.
pub const RM_ACTIVITY_DETAIL_EXPECTED_VALUE: u32 = 8;
/// The found floating value is valid.
pub const RM_ACTIVITY_DETAIL_FOUND_VALUE: u32 = 16;
/// Caller-owned error details, shared by both floating types; unset numbers are zero.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmActivityErrorDetail {
    /// Encoded error code, or zero on success.
    pub code: i32,
    /// Bit mask identifying valid numeric fields.
    pub set: u32,
    /// Expected count when its bit is set.
    pub expected: u64,
    /// Found count or iteration steps when its bit is set.
    pub found: u64,
    /// Index when its bit is set.
    pub index: u64,
    /// Expected value when its bit is set.
    pub expected_value: f64,
    /// Found value when its bit is set.
    pub found_value: f64,
    /// Core field name, nul-terminated UTF-8.
    pub field: [c_char; 32],
    /// Reason, nul-terminated UTF-8.
    pub reason: [c_char; 128],
}
const ZERO_DETAIL: RmActivityErrorDetail = RmActivityErrorDetail {
    code: 0,
    set: 0,
    expected: 0,
    found: 0,
    index: 0,
    expected_value: 0.0,
    found_value: 0.0,
    field: [0; 32],
    reason: [0; 128],
};
/// Compact failure carried until the C boundary writes caller-owned details.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
    found: Option<u64>,
}
impl Fault {
    /// Produce zero-filled details with UTF-8 text truncated before the final nul.
    #[must_use]
    pub fn detail(&self) -> RmActivityErrorDetail {
        let mut detail = ZERO_DETAIL;
        detail.code = self.code;
        if let Some(found) = self.found {
            detail.set = RM_ACTIVITY_DETAIL_FOUND;
            detail.found = found;
        }
        copy_text(self.field, &mut detail.field);
        copy_text(self.reason, &mut detail.reason);
        detail
    }
}
fn copy_text(text: &str, out: &mut [c_char]) {
    let mut end = text.len().min(out.len().saturating_sub(1));
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    for (slot, byte) in out.iter_mut().zip(text.bytes().take(end)) {
        *slot = c_char::from_ne_bytes([byte]);
    }
}
/// Decode the low-byte error kind from an encoded code.
// SAFETY: this symbol has a unique name and the documented C ABI.
#[unsafe(no_mangle)]
pub extern "C" fn rm_activity_error_kind(code: i32) -> i32 {
    code & 255
}
/// Return a static nul-terminated UTF-8 name for an error kind.
// SAFETY: this symbol has a unique name and the documented C ABI.
#[unsafe(no_mangle)]
pub extern "C" fn rm_activity_error_kind_name(kind: i32) -> *const c_char {
    match kind {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"no_value",
        3 => c"not_converged",
        4 => c"null_pointer",
        5 => c"panic",
        6 => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
/// Return the static nul-terminated library version.
// SAFETY: this symbol has a unique name and the documented C ABI.
#[unsafe(no_mangle)]
pub extern "C" fn rm_activity_version() -> *const c_char {
    concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr().cast()
}
fn at(kind: i32, position: Option<usize>) -> i32 {
    position
        .and_then(|p| i32::try_from(p).ok())
        .and_then(|p| p.checked_add(1))
        .and_then(|p| p.checked_mul(256))
        .and_then(|p| p.checked_add(kind))
        .unwrap_or(kind)
}
/// Encode a core error; each parameter lists the core names that belong to it.
#[must_use]
pub fn error_code(e: &Error, params: &[&[&str]]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => at(
            RM_ACTIVITY_INVALID_INPUT,
            params.iter().position(|p| p.contains(name)),
        ),
        Error::NoValue { .. } => RM_ACTIVITY_NO_VALUE,
        Error::NotConverged { .. } => RM_ACTIVITY_NOT_CONVERGED,
        _ => RM_ACTIVITY_UNKNOWN_ERROR,
    }
}
/// Encode a core error and retain its original field, reason or iteration count.
#[must_use]
pub fn fault_of(e: &Error, params: &[&[&str]]) -> Fault {
    let mut fault = Fault {
        code: error_code(e, params),
        field: "",
        reason: "",
        found: None,
    };
    match e {
        Error::InvalidInput { name, reason } => {
            fault.field = name;
            fault.reason = reason;
        }
        Error::NoValue { reason } => fault.reason = reason,
        Error::NotConverged { steps } => fault.found = Some(u64::from(*steps)),
        _ => {}
    }
    fault
}
fn guard(f: impl FnOnce() -> Result<(), Error>) -> Result<Result<(), Error>, ()> {
    #[cfg(feature = "std")]
    {
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)).map_err(|_| ())
    }
    #[cfg(not(feature = "std"))]
    {
        Ok(f())
    }
}
fn run(
    nulls: &[Option<&'static str>],
    params: &[&[&str]],
    f: impl FnOnce() -> Result<(), Error>,
) -> Result<(), Fault> {
    if let Some((p, &Some(field))) = nulls.iter().enumerate().find(|(_, v)| v.is_some()) {
        return Err(Fault {
            code: at(RM_ACTIVITY_NULL_POINTER, Some(p)),
            field,
            reason: "the pointer is null",
            found: None,
        });
    }
    match guard(f) {
        Ok(result) => result.map_err(|e| fault_of(&e, params)),
        Err(()) => Err(Fault {
            code: RM_ACTIVITY_PANIC,
            field: "",
            reason: "the library had an internal error",
            found: None,
        }),
    }
}
fn finish(result: Result<(), Fault>, detail: *mut RmActivityErrorDetail) -> i32 {
    let value = result.map_or_else(|fault| fault.detail(), |()| ZERO_DETAIL);
    if !detail.is_null() {
        // SAFETY: export's caller guarantees one writable, disjoint detail struct.
        unsafe {
            detail.write(value);
        }
    }
    value.code
}
unsafe fn put<V: Into<O>, O>(out: *mut O, result: Result<V, Error>) -> Result<(), Error> {
    let value = result?;
    // SAFETY: caller provides one valid writable output, disjoint from inputs.
    unsafe {
        out.write(value.into());
    }
    Ok(())
}
unsafe fn put_pair<T>(out: *mut T, result: Result<[T; 2], Error>) -> Result<(), Error> {
    // SAFETY: caller provides two contiguous writable outputs.
    unsafe { put(out.cast::<[T; 2]>(), result) }
}
unsafe fn slice<'a, T>(p: *const T, n: usize) -> &'a [T] {
    if n == 0 {
        &[]
    } else {
        // SAFETY: caller guarantees alignment, initialized storage and lifetime for n elements.
        unsafe { core::slice::from_raw_parts(p, n) }
    }
}
unsafe fn slice_mut<'a, T>(p: *mut T, n: usize) -> &'a mut [T] {
    if n == 0 {
        &mut []
    } else {
        // SAFETY: caller guarantees exclusive aligned storage and lifetime for n elements.
        unsafe { core::slice::from_raw_parts_mut(p, n) }
    }
}
/// Caller-owned row-major interaction tables; null fields are permitted only at length zero.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmActivityInteraction<T> {
    /// Number of rows and columns.
    pub n: usize,
    /// Dimensionless coefficients.
    pub a: *const T,
    /// Number of a coefficients.
    pub a_len: usize,
    /// Coefficients in K.
    pub b: *const T,
    /// Number of b coefficients.
    pub b_len: usize,
    /// Logarithmic coefficients (dimensionless).
    pub e: *const T,
    /// Number of e coefficients.
    pub e_len: usize,
    /// Linear coefficients in 1/K.
    pub f: *const T,
    /// Number of f coefficients.
    pub f_len: usize,
}
trait Missing {
    fn missing(&self) -> Option<&'static str>;
}
impl<T> Missing for RmActivityInteraction<T> {
    fn missing(&self) -> Option<&'static str> {
        [
            (self.a.is_null(), self.a_len, "a"),
            (self.b.is_null(), self.b_len, "b"),
            (self.e.is_null(), self.e_len, "e"),
            (self.f.is_null(), self.f_len, "f"),
        ]
        .into_iter()
        .find_map(|(null, len, name)| (null && len != 0).then_some(name))
    }
}
unsafe fn missing<M: Missing>(p: *const M, name: &'static str) -> Option<&'static str> {
    if p.is_null() {
        return Some(name);
    }
    // SAFETY: caller supplies a readable aligned table whenever it is nonnull.
    unsafe { &*p }.missing()
}
unsafe fn interaction<'a, T: Float>(
    p: *const RmActivityInteraction<T>,
) -> Result<Interaction<'a, T>, Error> {
    // SAFETY: run checked the table pointer; caller guarantees readable table storage.
    let p = unsafe { &*p };
    // SAFETY: caller guarantees readable a storage; zero length permits null.
    let a = unsafe { slice(p.a, p.a_len) };
    // SAFETY: caller guarantees readable b storage; zero length permits null.
    let b = unsafe { slice(p.b, p.b_len) };
    // SAFETY: caller guarantees readable e storage; zero length permits null.
    let e = unsafe { slice(p.e, p.e_len) };
    // SAFETY: caller guarantees readable f storage; zero length permits null.
    let f = unsafe { slice(p.f, p.f_len) };
    Interaction::new(p.n, a, b, e, f)
}
unsafe fn wilson_l<T: Float>(
    lambda: *const RmActivityInteraction<T>,
    t: T,
    x: *const T,
    x_len: usize,
    work: *mut f64,
    work_len: usize,
    out: *mut T,
    out_len: usize,
) -> Result<(), Error> {
    // SAFETY: export checked nulls; caller provides readable table and arrays.
    let lambda = unsafe { interaction(lambda) }?;
    // SAFETY: x spans x_len initialized elements.
    let x = unsafe { slice(x, x_len) };
    // SAFETY: work is exclusive and spans work_len elements.
    let work = unsafe { slice_mut(work, work_len) };
    // SAFETY: out is exclusive, disjoint from inputs and spans out_len elements.
    let out = unsafe { slice_mut(out, out_len) };
    wilson::wilson_ln_gamma(&lambda, t, x, work, out)
}
unsafe fn wilson_g<T: Float>(
    lambda: *const RmActivityInteraction<T>,
    t: T,
    x: *const T,
    x_len: usize,
    out: *mut T,
) -> Result<(), Error> {
    // SAFETY: export checked nulls; caller provides readable table and arrays.
    let lambda = unsafe { interaction(lambda) }?;
    // SAFETY: x spans x_len initialized elements.
    let x = unsafe { slice(x, x_len) };
    // SAFETY: out holds one writable value disjoint from inputs.
    unsafe { put(out, wilson::wilson_gibbs_excess(&lambda, t, x)) }
}
/// Caller-owned Nrtl parameters; null array fields require length zero.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmActivityNrtl<T> {
    /// Interaction coefficients.
    pub tau: RmActivityInteraction<T>,
    /// Nonrandomness coefficients.
    pub alpha: *const T,
    /// Number of alpha coefficients.
    pub alpha_len: usize,
}
impl<T> Missing for RmActivityNrtl<T> {
    fn missing(&self) -> Option<&'static str> {
        self.tau.missing().or_else(|| {
            [(self.alpha.is_null(), self.alpha_len, "alpha")]
                .into_iter()
                .find_map(|(null, len, name)| (null && len != 0).then_some(name))
        })
    }
}
/// Caller-owned Uniquac parameters; null array fields require length zero.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmActivityUniquac<T> {
    /// Interaction coefficients.
    pub tau: RmActivityInteraction<T>,
    /// Component volume parameters.
    pub r: *const T,
    /// Number of volume parameters.
    pub r_len: usize,
    /// Component area parameters.
    pub q: *const T,
    /// Number of area parameters.
    pub q_len: usize,
}
impl<T> Missing for RmActivityUniquac<T> {
    fn missing(&self) -> Option<&'static str> {
        self.tau.missing().or_else(|| {
            [
                (self.r.is_null(), self.r_len, "r"),
                (self.q.is_null(), self.q_len, "q"),
            ]
            .into_iter()
            .find_map(|(null, len, name)| (null && len != 0).then_some(name))
        })
    }
}
/// Caller-owned Regular parameters; null array fields require length zero.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmActivityRegular<T> {
    /// Molar volumes in m^3/mol.
    pub v: *const T,
    /// Number of molar volumes.
    pub v_len: usize,
    /// Solubility parameters in Pa^(1/2).
    pub delta: *const T,
    /// Number of solubility parameters.
    pub delta_len: usize,
}
impl<T> Missing for RmActivityRegular<T> {
    fn missing(&self) -> Option<&'static str> {
        [
            (self.v.is_null(), self.v_len, "v"),
            (self.delta.is_null(), self.delta_len, "delta"),
        ]
        .into_iter()
        .find_map(|(null, len, name)| (null && len != 0).then_some(name))
    }
}
/// Caller-owned Groups parameters; null array fields require length zero.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmActivityGroups<T> {
    /// Number of components.
    pub n: usize,
    /// Number of main groups.
    pub m: usize,
    /// Subgroup volume parameters.
    pub r: *const T,
    /// Number of subgroup volume parameters.
    pub r_len: usize,
    /// Subgroup area parameters.
    pub q: *const T,
    /// Number of subgroup area parameters.
    pub q_len: usize,
    /// Main group indices of subgroups.
    pub main: *const usize,
    /// Number of main group indices.
    pub main_len: usize,
    /// Component-major subgroup counts.
    pub nu: *const T,
    /// Number of subgroup counts.
    pub nu_len: usize,
}
impl<T> Missing for RmActivityGroups<T> {
    fn missing(&self) -> Option<&'static str> {
        [
            (self.r.is_null(), self.r_len, "r"),
            (self.q.is_null(), self.q_len, "q"),
            (self.main.is_null(), self.main_len, "main"),
            (self.nu.is_null(), self.nu_len, "nu"),
        ]
        .into_iter()
        .find_map(|(null, len, name)| (null && len != 0).then_some(name))
    }
}
/// Caller-owned Unifac parameters; null array fields require length zero.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmActivityUnifac<T> {
    /// Subgroup parameters and component counts.
    pub groups: RmActivityGroups<T>,
    /// Main-group interaction coefficients.
    pub psi: RmActivityInteraction<T>,
}
impl<T> Missing for RmActivityUnifac<T> {
    fn missing(&self) -> Option<&'static str> {
        self.groups.missing().or_else(|| self.psi.missing())
    }
}
unsafe fn nrtl<'a, T: Float>(
    p: *const RmActivityNrtl<T>,
) -> Result<(Interaction<'a, T>, &'a [T]), Error> {
    // SAFETY: null checks passed; caller supplies readable model storage.
    let p = unsafe { &*p };
    // SAFETY: the nested interaction and its arrays passed null checks.
    let tau = unsafe { interaction(&raw const p.tau) }?;
    // SAFETY: caller supplies readable array storage for the stated length.
    let alpha = unsafe { slice(p.alpha, p.alpha_len) };
    Ok((tau, alpha))
}
type UniquacInputs<'a, T> = (Interaction<'a, T>, &'a [T], &'a [T]);
unsafe fn uniquac<'a, T: Float>(
    p: *const RmActivityUniquac<T>,
) -> Result<UniquacInputs<'a, T>, Error> {
    // SAFETY: null checks passed; caller supplies readable model storage.
    let p = unsafe { &*p };
    // SAFETY: the nested interaction and its arrays passed null checks.
    let tau = unsafe { interaction(&raw const p.tau) }?;
    // SAFETY: caller supplies readable array storage for the stated length.
    let r = unsafe { slice(p.r, p.r_len) };
    // SAFETY: caller supplies readable array storage for the stated length.
    let q = unsafe { slice(p.q, p.q_len) };
    Ok((tau, r, q))
}
unsafe fn regular<'a, T: Float>(p: *const RmActivityRegular<T>) -> (&'a [T], &'a [T]) {
    // SAFETY: null checks passed; caller supplies readable model storage.
    let p = unsafe { &*p };
    // SAFETY: caller supplies readable array storage for the stated length.
    let v = unsafe { slice(p.v, p.v_len) };
    // SAFETY: caller supplies readable array storage for the stated length.
    let delta = unsafe { slice(p.delta, p.delta_len) };
    (v, delta)
}
unsafe fn unifac<'a, T: Float>(
    p: *const RmActivityUnifac<T>,
) -> Result<(Groups<'a, T>, Interaction<'a, T>), Error> {
    // SAFETY: null checks passed; caller supplies readable model storage.
    let p = unsafe { &*p };
    // SAFETY: caller supplies readable subgroup storage for the stated length.
    let r = unsafe { slice(p.groups.r, p.groups.r_len) };
    // SAFETY: caller supplies readable subgroup storage for the stated length.
    let q = unsafe { slice(p.groups.q, p.groups.q_len) };
    // SAFETY: caller supplies readable subgroup storage for the stated length.
    let main = unsafe { slice(p.groups.main, p.groups.main_len) };
    // SAFETY: caller supplies readable subgroup storage for the stated length.
    let nu = unsafe { slice(p.groups.nu, p.groups.nu_len) };
    let groups = Groups::new(p.groups.n, p.groups.m, r, q, main, nu)?;
    // SAFETY: the nested interaction and its arrays passed null checks.
    let psi = unsafe { interaction(&raw const p.psi) }?;
    Ok((groups, psi))
}
#[rustfmt::skip]
macro_rules! model_helper {
    ($name:ident, $model:ident, $reader:ident [$($check:tt)*], ($t:ident, $x:ident), $fields:pat, ($($a:ident: $ty:ty),*), ($($p:ident, $len:ident),*), $mode:ident $out:ident, $body:expr) => {
        unsafe fn $name<T: Float>(model: *const $model<T>, $t: T, $x: *const T, x_len: usize, $($a: $ty),*) -> Result<(), Error> {
            // SAFETY: export checked nested nulls; caller supplies readable model arrays.
            let $fields = unsafe { $reader(model) } $($check)*;
            // SAFETY: caller supplies x_len readable composition entries.
            let $x = unsafe { slice($x, x_len) };
            $(
                // SAFETY: caller supplies exclusive disjoint storage for the stated length.
                let $p = unsafe { slice_mut($p, $len) };
            )*
            model_helper!(@$mode $out, $body)
        }
    };
    (@vector $out:ident, $body:expr) => { $body };
    (@scalar $out:ident, $body:expr) => {
        // SAFETY: caller supplies one exclusive, disjoint scalar output.
        unsafe { put($out, $body) }
    };
}
#[rustfmt::skip]
model_helper!(nrtl_ln_gamma_c, RmActivityNrtl, nrtl [?], (t, x), (tau, alpha), (work: *mut f64, work_len: usize, out: *mut T, out_len: usize), (work, work_len, out, out_len), vector out, nrtl::nrtl_ln_gamma(&tau, alpha, t, x, work, out));
#[rustfmt::skip]
model_helper!(nrtl_gibbs_excess_c, RmActivityNrtl, nrtl [?], (t, x), (tau, alpha), (out: *mut T), (), scalar out, nrtl::nrtl_gibbs_excess(&tau, alpha, t, x));
#[rustfmt::skip]
model_helper!(uniquac_ln_gamma_c, RmActivityUniquac, uniquac [?], (t, x), (tau, r, q), (work: *mut f64, work_len: usize, out: *mut T, out_len: usize), (work, work_len, out, out_len), vector out, uniquac::uniquac_ln_gamma(r, q, &tau, t, x, work, out));
#[rustfmt::skip]
model_helper!(uniquac_gibbs_excess_c, RmActivityUniquac, uniquac [?], (t, x), (tau, r, q), (out: *mut T), (), scalar out, uniquac::uniquac_gibbs_excess(r, q, &tau, t, x));
#[rustfmt::skip]
model_helper!(regular_ln_gamma_c, RmActivityRegular, regular [], (t, x), (v, delta), (out: *mut T, out_len: usize), (out, out_len), vector out, regular::regular_ln_gamma(v, delta, t, x, out));
#[rustfmt::skip]
model_helper!(regular_gibbs_excess_c, RmActivityRegular, regular [], (t, x), (v, delta), (out: *mut T), (), scalar out, regular::regular_gibbs_excess(v, delta, t, x));
#[rustfmt::skip]
model_helper!(regular_flory_huggins_ln_gamma_c, RmActivityRegular, regular [], (t, x), (v, delta), (out: *mut T, out_len: usize), (out, out_len), vector out, regular::regular_flory_huggins_ln_gamma(v, delta, t, x, out));
#[rustfmt::skip]
model_helper!(regular_flory_huggins_gibbs_excess_c, RmActivityRegular, regular [], (t, x), (v, delta), (out: *mut T), (), scalar out, regular::regular_flory_huggins_gibbs_excess(v, delta, t, x));
#[rustfmt::skip]
model_helper!(unifac_ln_gamma_c, RmActivityUnifac, unifac [?], (t, x), (groups, psi), (work: *mut f64, work_len: usize, out: *mut T, out_len: usize), (work, work_len, out, out_len), vector out, unifac::unifac_ln_gamma(&groups, &psi, t, x, work, out));
#[rustfmt::skip]
model_helper!(unifac_gibbs_excess_c, RmActivityUnifac, unifac [?], (t, x), (groups, psi), (work: *mut f64, work_len: usize, out: *mut T), (work, work_len), scalar out, unifac::unifac_gibbs_excess(&groups, &psi, t, x, work));
#[rustfmt::skip]
model_helper!(unifac_dortmund_ln_gamma_c, RmActivityUnifac, unifac [?], (t, x), (groups, psi), (work: *mut f64, work_len: usize, out: *mut T, out_len: usize), (work, work_len, out, out_len), vector out, unifac_dortmund::unifac_dortmund_ln_gamma(&groups, &psi, t, x, work, out));
#[rustfmt::skip]
model_helper!(unifac_dortmund_gibbs_excess_c, RmActivityUnifac, unifac [?], (t, x), (groups, psi), (work: *mut f64, work_len: usize, out: *mut T), (work, work_len), scalar out, unifac_dortmund::unifac_dortmund_gibbs_excess(&groups, &psi, t, x, work));
/// Activity callback: write n logarithms, return zero on success or NaN on failure.
/// Pointers are valid only during the synchronous call and must not be retained.
pub type RmActivityCallback<T> = Option<unsafe extern "C" fn(*const T, usize, *mut T) -> T>;

unsafe fn phase<T: Float>(
    (psat, psat_len): (*const T, usize),
    (composition, composition_len): (*const T, usize),
    ln_gamma: RmActivityCallback<T>,
    (work, work_len): (*mut T, usize),
    (fractions, fractions_len): (*mut T, usize),
    out: *mut T,
) -> Result<(), Error> {
    // SAFETY: export checked nulls; caller supplies readable input arrays.
    let psat = unsafe { slice(psat, psat_len) };
    // SAFETY: composition spans its stated readable length.
    let composition = unsafe { slice(composition, composition_len) };
    // SAFETY: fractions is writable, exclusive and disjoint from inputs.
    let fractions = unsafe { slice_mut(fractions, fractions_len) };
    let callback = |x: &[T], lg: &mut [T]| {
        // SAFETY: callback is nonnull, synchronous, and receives live disjoint slices.
        let result = unsafe {
            ln_gamma.ok_or(Error::NoValue {
                reason: "missing callback",
            })?(x.as_ptr(), x.len(), lg.as_mut_ptr())
        };
        if result.to_f64().is_finite() {
            Ok(())
        } else {
            Err(Error::NoValue {
                reason: "activity callback failed",
            })
        }
    };
    let result = if work.is_null() {
        vle::bubble_pressure(psat, composition, callback, fractions)
    } else {
        // SAFETY: dew export checked work; caller supplies exclusive scratch storage.
        let work = unsafe { slice_mut(work, work_len) };
        vle::dew_pressure(psat, composition, callback, work, fractions)
    };
    // SAFETY: out is writable for one scalar and disjoint from all other arrays.
    unsafe { put(out, result) }
}

#[rustfmt::skip]
macro_rules! abi {
    (nrtl, $t:ty) => { *const RmActivityNrtl<$t> };
    (uniquac, $t:ty) => { *const RmActivityUniquac<$t> };
    (regular, $t:ty) => { *const RmActivityRegular<$t> };
    (unifac, $t:ty) => { *const RmActivityUnifac<$t> };

    (callback, $t:ty) => { RmActivityCallback<$t> };
    (scratch, $t:ty) => { *mut $t };
    (val, $t:ty) => { $t };
    (len, $t:ty) => { usize };
    (arr, $t:ty) => { *const $t };
    (buf, $t:ty) => { *mut $t };
    (work, $t:ty) => { *mut f64 };
    (out, $t:ty) => { *mut $t };
    (pair, $t:ty) => { *mut $t };
    (table, $t:ty) => { *const RmActivityInteraction<$t> };
}
#[rustfmt::skip]
macro_rules! null {
    // SAFETY: caller supplies a readable model whenever nonnull.
    (nrtl, $a:ident) => { unsafe { missing($a, stringify!($a)) } };
    // SAFETY: caller supplies a readable model whenever nonnull.
    (uniquac, $a:ident) => { unsafe { missing($a, stringify!($a)) } };
    // SAFETY: caller supplies a readable model whenever nonnull.
    (regular, $a:ident) => { unsafe { missing($a, stringify!($a)) } };
    // SAFETY: caller supplies a readable model whenever nonnull.
    (unifac, $a:ident) => { unsafe { missing($a, stringify!($a)) } };

    (callback, $a:ident) => { $a.is_none().then_some(stringify!($a)) };
    (val, $a:ident) => { None };
    (len, $a:ident) => { None };
    // SAFETY: the C caller guarantees a readable table when nonnull.
    (table, $a:ident) => { unsafe { missing($a, stringify!($a)) } };
    ($kind:ident, $a:ident) => { $a.is_null().then_some(stringify!($a)) };
}
#[rustfmt::skip]
macro_rules! names {
    (nrtl, $a:ident) => { &[stringify!($a), "n", "a", "b", "e", "f", "alpha"] };
    (uniquac, $a:ident) => { &[stringify!($a), "n", "a", "b", "e", "f", "r", "q"] };
    (regular, $a:ident) => { &[stringify!($a), "v", "delta"] };
    (unifac, $a:ident) => { &[stringify!($a), "n", "m", "r", "q", "main", "nu", "psi", "a", "b", "e", "f"] };

    (table, $a:ident) => { &[stringify!($a), "n", "a", "b", "e", "f"] };
    ($kind:ident, $a:ident) => { &[stringify!($a)] };
}
macro_rules! export {
    ($doc:literal, $name:ident, $f32:ident, ($($a:ident: $kind:ident),*), $body:expr) => {
        export!(@one $doc, $name, f64, ($($a: $kind),*), $body);
        export!(@one $doc, $f32, f32, ($($a: $kind),*), $body);
    };
    (@one $doc:literal, $name:ident, $t:ty, ($($a:ident: $kind:ident),*), $body:expr) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Nonnull pointers must be aligned and valid for their stated lengths (pair: two,
        /// scalar output: one). Inputs must remain readable during the call. Mutable
        /// buffers must be exclusive and disjoint from inputs, tables, and each other.
        /// `detail` is null or writable for one struct and overlaps no other parameter
        /// (not checked). Use one struct for each call in progress.
        /// All slice sizes in bytes must fit `isize::MAX` within a single allocation.
        // SAFETY: each exported symbol has a unique name and the documented C ABI.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($a: abi!($kind, $t)),*, detail: *mut RmActivityErrorDetail) -> i32 {
            finish(run(&[$(null!($kind, $a)),*], &[$(names!($kind, $a)),*], || {
                // SAFETY: nulls were checked; remaining pointer requirements are the caller's contract.
                unsafe { $body }
            }), detail)
        }
    };
}
#[rustfmt::skip]
export!("Margules activity logarithms (no unit).", rm_activity_margules_ln_gamma, rm_activity_margules_ln_gamma_f32, (a12: val, a21: val, x1: val, out: pair), put_pair(out, binary::margules_ln_gamma(a12, a21, x1)));
#[rustfmt::skip]
export!("Margules excess Gibbs energy gE/(R t) (no unit).", rm_activity_margules_gibbs_excess, rm_activity_margules_gibbs_excess_f32, (a12: val, a21: val, x1: val, out: out), put(out, binary::margules_gibbs_excess(a12, a21, x1)));
#[rustfmt::skip]
export!("Van Laar activity logarithms (no unit).", rm_activity_van_laar_ln_gamma, rm_activity_van_laar_ln_gamma_f32, (a12: val, a21: val, x1: val, out: pair), put_pair(out, binary::van_laar_ln_gamma(a12, a21, x1)));
#[rustfmt::skip]
export!("Van Laar excess Gibbs energy gE/(R t) (no unit).", rm_activity_van_laar_gibbs_excess, rm_activity_van_laar_gibbs_excess_f32, (a12: val, a21: val, x1: val, out: out), put(out, binary::van_laar_gibbs_excess(a12, a21, x1)));
#[rustfmt::skip]
export!("Wilson activity logarithms (no unit), t in K.", rm_activity_wilson_ln_gamma, rm_activity_wilson_ln_gamma_f32, (lambda: table, t: val, x: arr, x_len: len, work: work, work_len: len, out: buf, out_len: len), wilson_l(lambda, t, x, x_len, work, work_len, out, out_len));
#[rustfmt::skip]
export!("Wilson excess Gibbs energy gE/(R t) (no unit), t in K.", rm_activity_wilson_gibbs_excess, rm_activity_wilson_gibbs_excess_f32, (lambda: table, t: val, x: arr, x_len: len, out: out), wilson_g(lambda, t, x, x_len, out));
#[rustfmt::skip]
export!("NRTL activity logarithms (no unit), t in K.", rm_activity_nrtl_ln_gamma, rm_activity_nrtl_ln_gamma_f32, (model: nrtl, t: val, x: arr, x_len: len, work: work, work_len: len, out: buf, out_len: len), nrtl_ln_gamma_c(model, t, x, x_len, work, work_len, out, out_len));
#[rustfmt::skip]
export!("NRTL excess Gibbs energy gE/(R t) (no unit), t in K.", rm_activity_nrtl_gibbs_excess, rm_activity_nrtl_gibbs_excess_f32, (model: nrtl, t: val, x: arr, x_len: len, out: out), nrtl_gibbs_excess_c(model, t, x, x_len, out));
#[rustfmt::skip]
export!("UNIQUAC activity logarithms (no unit), t in K.", rm_activity_uniquac_ln_gamma, rm_activity_uniquac_ln_gamma_f32, (model: uniquac, t: val, x: arr, x_len: len, work: work, work_len: len, out: buf, out_len: len), uniquac_ln_gamma_c(model, t, x, x_len, work, work_len, out, out_len));
#[rustfmt::skip]
export!("UNIQUAC excess Gibbs energy gE/(R t) (no unit), t in K.", rm_activity_uniquac_gibbs_excess, rm_activity_uniquac_gibbs_excess_f32, (model: uniquac, t: val, x: arr, x_len: len, out: out), uniquac_gibbs_excess_c(model, t, x, x_len, out));
#[rustfmt::skip]
export!("Regular solution activity logarithms (no unit), t in K.", rm_activity_regular_ln_gamma, rm_activity_regular_ln_gamma_f32, (model: regular, t: val, x: arr, x_len: len, out: buf, out_len: len), regular_ln_gamma_c(model, t, x, x_len, out, out_len));
#[rustfmt::skip]
export!("Regular solution excess Gibbs energy gE/(R t) (no unit), t in K.", rm_activity_regular_gibbs_excess, rm_activity_regular_gibbs_excess_f32, (model: regular, t: val, x: arr, x_len: len, out: out), regular_gibbs_excess_c(model, t, x, x_len, out));
#[rustfmt::skip]
export!("Regular solution with Flory-Huggins activity logarithms (no unit), t in K.", rm_activity_regular_flory_huggins_ln_gamma, rm_activity_regular_flory_huggins_ln_gamma_f32, (model: regular, t: val, x: arr, x_len: len, out: buf, out_len: len), regular_flory_huggins_ln_gamma_c(model, t, x, x_len, out, out_len));
#[rustfmt::skip]
export!("Regular solution with Flory-Huggins excess Gibbs energy gE/(R t) (no unit), t in K.", rm_activity_regular_flory_huggins_gibbs_excess, rm_activity_regular_flory_huggins_gibbs_excess_f32, (model: regular, t: val, x: arr, x_len: len, out: out), regular_flory_huggins_gibbs_excess_c(model, t, x, x_len, out));
#[rustfmt::skip]
export!("UNIFAC activity logarithms (no unit), t in K.", rm_activity_unifac_ln_gamma, rm_activity_unifac_ln_gamma_f32, (model: unifac, t: val, x: arr, x_len: len, work: work, work_len: len, out: buf, out_len: len), unifac_ln_gamma_c(model, t, x, x_len, work, work_len, out, out_len));
#[rustfmt::skip]
export!("UNIFAC excess Gibbs energy gE/(R t) (no unit), t in K.", rm_activity_unifac_gibbs_excess, rm_activity_unifac_gibbs_excess_f32, (model: unifac, t: val, x: arr, x_len: len, work: work, work_len: len, out: out), unifac_gibbs_excess_c(model, t, x, x_len, work, work_len, out));
#[rustfmt::skip]
export!("Dortmund UNIFAC activity logarithms (no unit), t in K.", rm_activity_unifac_dortmund_ln_gamma, rm_activity_unifac_dortmund_ln_gamma_f32, (model: unifac, t: val, x: arr, x_len: len, work: work, work_len: len, out: buf, out_len: len), unifac_dortmund_ln_gamma_c(model, t, x, x_len, work, work_len, out, out_len));
#[rustfmt::skip]
export!("Dortmund UNIFAC excess Gibbs energy gE/(R t) (no unit), t in K.", rm_activity_unifac_dortmund_gibbs_excess, rm_activity_unifac_dortmund_gibbs_excess_f32, (model: unifac, t: val, x: arr, x_len: len, work: work, work_len: len, out: out), unifac_dortmund_gibbs_excess_c(model, t, x, x_len, work, work_len, out));

/// Required UNIFAC scratch entries for n components and g subgroups.
///
/// # Safety
/// `out` must be writable for one usize. `detail` is null or writable for one
/// disjoint detail struct. All pointers must be aligned.
// SAFETY: this exported symbol has a unique name and the documented C ABI.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_activity_unifac_work_len(n: usize, g: usize, out: *mut usize, detail: *mut RmActivityErrorDetail) -> i32 {
    finish(run(&[None, None, out.is_null().then_some("out")], &[&["n"], &["g"], &["out"]], || {
        // SAFETY: null was checked; caller supplies one writable output.
        unsafe { put(out, Ok(unifac::unifac_work_len(n, g))) }
    }), detail)
}
#[rustfmt::skip]
model_helper!(regular_flory_huggins_ln_gamma_dn_c, RmActivityRegular, regular [], (t, x), (v, delta), (out: *mut T, out_len: usize), (out, out_len), vector out, regular::regular_flory_huggins_ln_gamma_dn(v, delta, t, x, out));
#[rustfmt::skip]
model_helper!(regular_ln_gamma_dn_c, RmActivityRegular, regular [], (t, x), (v, delta), (out: *mut T, out_len: usize), (out, out_len), vector out, regular::regular_ln_gamma_dn(v, delta, t, x, out));
#[rustfmt::skip]
model_helper!(nrtl_ln_gamma_dn_c, RmActivityNrtl, nrtl [?], (t, x), (tau, alpha), (work: *mut f64, work_len: usize, out: *mut T, out_len: usize), (work, work_len, out, out_len), vector out, nrtl::nrtl_ln_gamma_dn(&tau, alpha, t, x, work, out));
#[rustfmt::skip]
export!("Binary composition derivative or stability (dimensionless).", rm_activity_margules_ln_gamma_dx, rm_activity_margules_ln_gamma_dx_f32, (a12: val, a21: val, x1: val, out: pair), put_pair(out, binary::margules_ln_gamma_dx(a12, a21, x1)));
#[rustfmt::skip]
export!("Binary composition derivative or stability (dimensionless).", rm_activity_margules_stability, rm_activity_margules_stability_f32, (a12: val, a21: val, x1: val, out: out), put(out, binary::margules_stability(a12, a21, x1)));
#[rustfmt::skip]
export!("Binary composition derivative or stability (dimensionless).", rm_activity_van_laar_ln_gamma_dx, rm_activity_van_laar_ln_gamma_dx_f32, (a12: val, a21: val, x1: val, out: pair), put_pair(out, binary::van_laar_ln_gamma_dx(a12, a21, x1)));
#[rustfmt::skip]
export!("Binary composition derivative or stability (dimensionless).", rm_activity_van_laar_stability, rm_activity_van_laar_stability_f32, (a12: val, a21: val, x1: val, out: out), put(out, binary::van_laar_stability(a12, a21, x1)));
#[rustfmt::skip]
export!("NRTL composition derivatives (no unit), t in K.", rm_activity_nrtl_ln_gamma_dn, rm_activity_nrtl_ln_gamma_dn_f32, (model: nrtl, t: val, x: arr, x_len: len, work: work, work_len: len, out: buf, out_len: len), nrtl_ln_gamma_dn_c(model, t, x, x_len, work, work_len, out, out_len));
#[rustfmt::skip]
export!("Regular solution composition derivatives (no unit), t in K.", rm_activity_regular_ln_gamma_dn, rm_activity_regular_ln_gamma_dn_f32, (model: regular, t: val, x: arr, x_len: len, out: buf, out_len: len), regular_ln_gamma_dn_c(model, t, x, x_len, out, out_len));
#[rustfmt::skip]
export!("Regular solution composition derivatives (no unit), t in K.", rm_activity_regular_flory_huggins_ln_gamma_dn, rm_activity_regular_flory_huggins_ln_gamma_dn_f32, (model: regular, t: val, x: arr, x_len: len, out: buf, out_len: len), regular_flory_huggins_ln_gamma_dn_c(model, t, x, x_len, out, out_len));

#[rustfmt::skip]
model_helper!(uniquac_ln_gamma_dn_c, RmActivityUniquac, uniquac [?], (t, x), (tau, r, q), (work: *mut f64, work_len: usize, out: *mut T, out_len: usize), (work, work_len, out, out_len), vector out, uniquac::uniquac_ln_gamma_dn(r, q, &tau, t, x, work, out));
#[rustfmt::skip]
export!("UNIQUAC composition derivatives (no unit), t in K.", rm_activity_uniquac_ln_gamma_dn, rm_activity_uniquac_ln_gamma_dn_f32, (model: uniquac, t: val, x: arr, x_len: len, work: work, work_len: len, out: buf, out_len: len), uniquac_ln_gamma_dn_c(model, t, x, x_len, work, work_len, out, out_len));
#[rustfmt::skip]
export!("Bubble pressure and vapor fractions, in the caller pressure unit.", rm_activity_bubble_pressure, rm_activity_bubble_pressure_f32, (psat: arr, psat_len: len, x: arr, x_len: len, ln_gamma: callback, y: buf, y_len: len, out: out), phase((psat, psat_len), (x, x_len), ln_gamma, (core::ptr::null_mut(), 0), (y, y_len), out));
#[rustfmt::skip]
export!("Dew pressure and liquid fractions, in the caller pressure unit.", rm_activity_dew_pressure, rm_activity_dew_pressure_f32, (psat: arr, psat_len: len, y: arr, y_len: len, ln_gamma: callback, work: scratch, work_len: len, x: buf, x_len: len, out: out), phase((psat, psat_len), (y, y_len), ln_gamma, (work, work_len), (x, x_len), out));

/// Whole number in `0..=u32::MAX`. Charges travel as the call's float type.
fn count_u32<T: Float>(name: &'static str, value: T) -> Result<u32, Error> {
    let v = value.to_f64();
    // Set the bits from high to low: `n` ends as the largest `u32` that is not above `v`.
    let n = (0..u32::BITS).rev().fold(0_u32, |n, bit| {
        let next = n | (1 << bit);
        if f64::from(next) <= v { next } else { n }
    });
    // Equal bits only if `v` is that whole number. NaN, -0.0, fractions and out of range differ.
    if f64::from(n).to_bits() == v.to_bits() {
        return Ok(n);
    }
    Err(Error::InvalidInput {
        name,
        reason: "a whole number from 0 to 4294967295",
    })
}
fn dhll_c<T: Float>(a: T, z_plus: T, z_minus: T, ionic_strength: T) -> Result<T, Error> {
    electrolyte::dhll_ln_gamma(
        a,
        count_u32("z_plus", z_plus)?,
        count_u32("z_minus", z_minus)?,
        ionic_strength,
    )
}
fn edh_c<T: Float>(a: T, ba: T, z_plus: T, z_minus: T, ionic_strength: T) -> Result<T, Error> {
    electrolyte::edh_ln_gamma(
        a,
        ba,
        count_u32("z_plus", z_plus)?,
        count_u32("z_minus", z_minus)?,
        ionic_strength,
    )
}
fn davies_c<T: Float>(a: T, z_plus: T, z_minus: T, ionic_strength: T) -> Result<T, Error> {
    electrolyte::davies_ln_gamma(
        a,
        count_u32("z_plus", z_plus)?,
        count_u32("z_minus", z_minus)?,
        ionic_strength,
    )
}
fn pitzer_salt<T: Float>(
    coeff: [T; 5],
    counts: [T; 4],
) -> Result<electrolyte::PitzerSalt<T>, Error> {
    let [a_phi, beta0, beta1, c_phi, alpha] = coeff;
    let [z_m, z_x, nu_m, nu_x] = counts;
    Ok(electrolyte::PitzerSalt {
        a_phi,
        beta0,
        beta1,
        c_phi,
        alpha,
        z_m: count_u32("z_m", z_m)?,
        z_x: count_u32("z_x", z_x)?,
        nu_m: count_u32("nu_m", nu_m)?,
        nu_x: count_u32("nu_x", nu_x)?,
    })
}
fn pitzer_c<T: Float>(
    coeff: [T; 5],
    counts: [T; 4],
    molality: T,
    osmotic: bool,
) -> Result<T, Error> {
    let salt = pitzer_salt(coeff, counts)?;
    if osmotic {
        electrolyte::pitzer_osmotic_coefficient(&salt, molality)
    } else {
        electrolyte::pitzer_ln_gamma(&salt, molality)
    }
}
#[rustfmt::skip]
export!("Debye-Hueckel limiting-law ln gamma (no unit).", rm_activity_dhll_ln_gamma, rm_activity_dhll_ln_gamma_f32, (a: val, z_plus: val, z_minus: val, ionic_strength: val, out: out), put(out, dhll_c(a, z_plus, z_minus, ionic_strength)));
#[rustfmt::skip]
export!("Extended Debye-Hueckel ln gamma (no unit).", rm_activity_edh_ln_gamma, rm_activity_edh_ln_gamma_f32, (a: val, ba: val, z_plus: val, z_minus: val, ionic_strength: val, out: out), put(out, edh_c(a, ba, z_plus, z_minus, ionic_strength)));
#[rustfmt::skip]
export!("Davies ln gamma (no unit).", rm_activity_davies_ln_gamma, rm_activity_davies_ln_gamma_f32, (a: val, z_plus: val, z_minus: val, ionic_strength: val, out: out), put(out, davies_c(a, z_plus, z_minus, ionic_strength)));
#[rustfmt::skip]
export!("Pitzer mean ionic ln gamma of one salt (no unit).", rm_activity_pitzer_ln_gamma, rm_activity_pitzer_ln_gamma_f32, (a_phi: val, beta0: val, beta1: val, c_phi: val, alpha: val, z_m: val, z_x: val, nu_m: val, nu_x: val, molality: val, out: out), put(out, pitzer_c([a_phi, beta0, beta1, c_phi, alpha], [z_m, z_x, nu_m, nu_x], molality, false)));
#[rustfmt::skip]
export!("Pitzer osmotic coefficient of one salt (no unit).", rm_activity_pitzer_osmotic_coefficient, rm_activity_pitzer_osmotic_coefficient_f32, (a_phi: val, beta0: val, beta1: val, c_phi: val, alpha: val, z_m: val, z_x: val, nu_m: val, nu_x: val, molality: val, out: out), put(out, pitzer_c([a_phi, beta0, beta1, c_phi, alpha], [z_m, z_x, nu_m, nu_x], molality, true)));

#[rustfmt::skip]
model_helper!(wilson_ln_gamma_dt_c, RmActivityInteraction, interaction [?], (t, x), p, (work: *mut f64, work_len: usize, out: *mut T, out_len: usize), (work, work_len, out, out_len), vector out, derivatives_t::wilson_ln_gamma_dt(&p, t, x, work, out));
#[rustfmt::skip]
model_helper!(wilson_excess_enthalpy_c, RmActivityInteraction, interaction [?], (t, x), p, (work: *mut f64, work_len: usize, out: *mut T), (work, work_len), scalar out, derivatives_t::wilson_excess_enthalpy(&p, t, x, work));
#[rustfmt::skip]
model_helper!(wilson_ln_gamma_dn_c, RmActivityInteraction, interaction [?], (t, x), p, (work: *mut f64, work_len: usize, out: *mut T, out_len: usize), (work, work_len, out, out_len), vector out, derivatives_n::wilson_ln_gamma_dn(&p, t, x, work, out));
#[rustfmt::skip]
model_helper!(uniquac_ln_gamma_dt_c, RmActivityUniquac, uniquac [?], (t, x), (p, r, q), (work: *mut f64, work_len: usize, out: *mut T, out_len: usize), (work, work_len, out, out_len), vector out, derivatives_t::uniquac_ln_gamma_dt(r, q, &p, t, x, work, out));
#[rustfmt::skip]
model_helper!(uniquac_excess_enthalpy_c, RmActivityUniquac, uniquac [?], (t, x), (p, r, q), (work: *mut f64, work_len: usize, out: *mut T), (work, work_len), scalar out, derivatives_t::uniquac_excess_enthalpy(r, q, &p, t, x, work));
unsafe fn nrtl_ln_gamma_dt_c<T: Float>(
    model: *const RmActivityNrtl<T>,
    t: T,
    x: *const T,
    x_len: usize,
    (alpha_dt, alpha_dt_len): (*const T, usize),
    (work, work_len): (*mut f64, usize),
    out: *mut T,
    out_len: usize,
) -> Result<(), Error> {
    // SAFETY: export checked nested nulls; caller supplies readable model arrays.
    let (p, alpha) = unsafe { nrtl(model) }?;
    // SAFETY: caller supplies x_len readable composition entries.
    let x = unsafe { slice(x, x_len) };
    // SAFETY: caller supplies alpha_dt_len readable derivative entries.
    let alpha_dt = unsafe { slice(alpha_dt, alpha_dt_len) };
    // SAFETY: caller supplies exclusive scratch disjoint from inputs and outputs.
    let work = unsafe { slice_mut(work, work_len) };
    // SAFETY: caller supplies out_len writable entries disjoint from other storage.
    let out = unsafe { slice_mut(out, out_len) };
    derivatives_t::nrtl_ln_gamma_dt(&p, alpha, alpha_dt, t, x, work, out)
}
unsafe fn nrtl_excess_enthalpy_c<T: Float>(
    model: *const RmActivityNrtl<T>,
    t: T,
    x: *const T,
    x_len: usize,
    (alpha_dt, alpha_dt_len): (*const T, usize),
    (work, work_len): (*mut f64, usize),
    out: *mut T,
) -> Result<(), Error> {
    // SAFETY: export checked nested nulls; caller supplies readable model arrays.
    let (p, alpha) = unsafe { nrtl(model) }?;
    // SAFETY: caller supplies x_len readable composition entries.
    let x = unsafe { slice(x, x_len) };
    // SAFETY: caller supplies alpha_dt_len readable derivative entries.
    let alpha_dt = unsafe { slice(alpha_dt, alpha_dt_len) };
    // SAFETY: caller supplies exclusive scratch disjoint from inputs and outputs.
    let work = unsafe { slice_mut(work, work_len) };
    // SAFETY: caller supplies one exclusive, disjoint scalar output.
    unsafe {
        put(
            out,
            derivatives_t::nrtl_excess_enthalpy(&p, alpha, alpha_dt, t, x, work),
        )
    }
}
#[rustfmt::skip]
export!("Temperature derivatives (1/K), t in K.", rm_activity_wilson_ln_gamma_dt, rm_activity_wilson_ln_gamma_dt_f32, (lambda: table, t: val, x: arr, x_len: len, work: work, work_len: len, out: buf, out_len: len), wilson_ln_gamma_dt_c(lambda, t, x, x_len, work, work_len, out, out_len));
#[rustfmt::skip]
export!("Molar excess enthalpy (J/mol), t in K.", rm_activity_wilson_excess_enthalpy, rm_activity_wilson_excess_enthalpy_f32, (lambda: table, t: val, x: arr, x_len: len, work: work, work_len: len, out: out), wilson_excess_enthalpy_c(lambda, t, x, x_len, work, work_len, out));
#[rustfmt::skip]
export!("Composition derivative matrix (dimensionless), t in K.", rm_activity_wilson_ln_gamma_dn, rm_activity_wilson_ln_gamma_dn_f32, (lambda: table, t: val, x: arr, x_len: len, work: work, work_len: len, out: buf, out_len: len), wilson_ln_gamma_dn_c(lambda, t, x, x_len, work, work_len, out, out_len));
#[rustfmt::skip]
export!("Temperature derivatives (1/K), t in K.", rm_activity_nrtl_ln_gamma_dt, rm_activity_nrtl_ln_gamma_dt_f32, (model: nrtl, t: val, x: arr, x_len: len, alpha_dt: arr, alpha_dt_len: len, work: work, work_len: len, out: buf, out_len: len), nrtl_ln_gamma_dt_c(model, t, x, x_len, (alpha_dt, alpha_dt_len), (work, work_len), out, out_len));
#[rustfmt::skip]
export!("Molar excess enthalpy (J/mol), t in K.", rm_activity_nrtl_excess_enthalpy, rm_activity_nrtl_excess_enthalpy_f32, (model: nrtl, t: val, x: arr, x_len: len, alpha_dt: arr, alpha_dt_len: len, work: work, work_len: len, out: out), nrtl_excess_enthalpy_c(model, t, x, x_len, (alpha_dt, alpha_dt_len), (work, work_len), out));
#[rustfmt::skip]
export!("Temperature derivatives (1/K), t in K.", rm_activity_uniquac_ln_gamma_dt, rm_activity_uniquac_ln_gamma_dt_f32, (model: uniquac, t: val, x: arr, x_len: len, work: work, work_len: len, out: buf, out_len: len), uniquac_ln_gamma_dt_c(model, t, x, x_len, work, work_len, out, out_len));
#[rustfmt::skip]
export!("Molar excess enthalpy (J/mol), t in K.", rm_activity_uniquac_excess_enthalpy, rm_activity_uniquac_excess_enthalpy_f32, (model: uniquac, t: val, x: arr, x_len: len, work: work, work_len: len, out: out), uniquac_excess_enthalpy_c(model, t, x, x_len, work, work_len, out));
#[rustfmt::skip]
model_helper!(unifac_ln_gamma_dt_c, RmActivityUnifac, unifac [?], (t, x), (groups, psi), (work: *mut f64, work_len: usize, out: *mut T, out_len: usize), (work, work_len, out, out_len), vector out, unifac_derivatives::unifac_ln_gamma_dt(&groups, &psi, t, x, work, out));
#[rustfmt::skip]
model_helper!(unifac_excess_enthalpy_c, RmActivityUnifac, unifac [?], (t, x), (groups, psi), (work: *mut f64, work_len: usize, out: *mut T), (work, work_len), scalar out, unifac_derivatives::unifac_excess_enthalpy(&groups, &psi, t, x, work));
#[rustfmt::skip]
model_helper!(unifac_ln_gamma_dn_c, RmActivityUnifac, unifac [?], (t, x), (groups, psi), (work: *mut f64, work_len: usize, out: *mut T, out_len: usize), (work, work_len, out, out_len), vector out, unifac_derivatives::unifac_ln_gamma_dn(&groups, &psi, t, x, work, out));
#[rustfmt::skip]
model_helper!(unifac_dortmund_ln_gamma_dt_c, RmActivityUnifac, unifac [?], (t, x), (groups, psi), (work: *mut f64, work_len: usize, out: *mut T, out_len: usize), (work, work_len, out, out_len), vector out, unifac_derivatives::unifac_dortmund_ln_gamma_dt(&groups, &psi, t, x, work, out));
#[rustfmt::skip]
model_helper!(unifac_dortmund_excess_enthalpy_c, RmActivityUnifac, unifac [?], (t, x), (groups, psi), (work: *mut f64, work_len: usize, out: *mut T), (work, work_len), scalar out, unifac_derivatives::unifac_dortmund_excess_enthalpy(&groups, &psi, t, x, work));
#[rustfmt::skip]
model_helper!(unifac_dortmund_ln_gamma_dn_c, RmActivityUnifac, unifac [?], (t, x), (groups, psi), (work: *mut f64, work_len: usize, out: *mut T, out_len: usize), (work, work_len, out, out_len), vector out, unifac_derivatives::unifac_dortmund_ln_gamma_dn(&groups, &psi, t, x, work, out));
#[rustfmt::skip]
export!("UNIFAC temperature derivatives (1/K), t in K.", rm_activity_unifac_ln_gamma_dt, rm_activity_unifac_ln_gamma_dt_f32, (model: unifac, t: val, x: arr, x_len: len, work: work, work_len: len, out: buf, out_len: len), unifac_ln_gamma_dt_c(model, t, x, x_len, work, work_len, out, out_len));
#[rustfmt::skip]
export!("UNIFAC molar excess enthalpy (J/mol), t in K.", rm_activity_unifac_excess_enthalpy, rm_activity_unifac_excess_enthalpy_f32, (model: unifac, t: val, x: arr, x_len: len, work: work, work_len: len, out: out), unifac_excess_enthalpy_c(model, t, x, x_len, work, work_len, out));
#[rustfmt::skip]
export!("UNIFAC composition derivative matrix (dimensionless), t in K.", rm_activity_unifac_ln_gamma_dn, rm_activity_unifac_ln_gamma_dn_f32, (model: unifac, t: val, x: arr, x_len: len, work: work, work_len: len, out: buf, out_len: len), unifac_ln_gamma_dn_c(model, t, x, x_len, work, work_len, out, out_len));
#[rustfmt::skip]
export!("Dortmund UNIFAC temperature derivatives (1/K), t in K.", rm_activity_unifac_dortmund_ln_gamma_dt, rm_activity_unifac_dortmund_ln_gamma_dt_f32, (model: unifac, t: val, x: arr, x_len: len, work: work, work_len: len, out: buf, out_len: len), unifac_dortmund_ln_gamma_dt_c(model, t, x, x_len, work, work_len, out, out_len));
#[rustfmt::skip]
export!("Dortmund UNIFAC molar excess enthalpy (J/mol), t in K.", rm_activity_unifac_dortmund_excess_enthalpy, rm_activity_unifac_dortmund_excess_enthalpy_f32, (model: unifac, t: val, x: arr, x_len: len, work: work, work_len: len, out: out), unifac_dortmund_excess_enthalpy_c(model, t, x, x_len, work, work_len, out));
#[rustfmt::skip]
export!("Dortmund UNIFAC composition derivative matrix (dimensionless), t in K.", rm_activity_unifac_dortmund_ln_gamma_dn, rm_activity_unifac_dortmund_ln_gamma_dn_f32, (model: unifac, t: val, x: arr, x_len: len, work: work, work_len: len, out: buf, out_len: len), unifac_dortmund_ln_gamma_dn_c(model, t, x, x_len, work, work_len, out, out_len));

/// Required UNIFAC temperature derivative scratch entries for g subgroups.
///
/// # Safety
/// `out` must be writable for one usize. `detail` is null or writable for one
/// disjoint detail struct. All pointers must be aligned.
// SAFETY: this exported symbol has a unique name and the documented C ABI.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_activity_unifac_dt_work_len(g: usize, out: *mut usize, detail: *mut RmActivityErrorDetail) -> i32 {
    finish(run(&[None, out.is_null().then_some("out")], &[&["g"], &["out"]], || {
        // SAFETY: null was checked; caller supplies one writable output.
        unsafe { put(out, Ok(unifac_derivatives::unifac_dt_work_len(g))) }
    }), detail)
}

/// Required UNIFAC composition derivative scratch entries for g subgroups.
///
/// # Safety
/// `out` must be writable for one usize. `detail` is null or writable for one
/// disjoint detail struct. All pointers must be aligned.
// SAFETY: this exported symbol has a unique name and the documented C ABI.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_activity_unifac_dn_work_len(g: usize, out: *mut usize, detail: *mut RmActivityErrorDetail) -> i32 {
    finish(run(&[None, out.is_null().then_some("out")], &[&["g"], &["out"]], || {
        // SAFETY: null was checked; caller supplies one writable output.
        unsafe { put(out, Ok(unifac_derivatives::unifac_dn_work_len(g))) }
    }), detail)
}

#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    use core::{mem::{offset_of, size_of}, ptr};
    macro_rules! parity {
        ($test:ident, $t:ty, $ml:ident, $mg:ident, $vl:ident, $vg:ident, $wl:ident, $wg:ident) => {
            #[test]
            fn $test() {
                let (a12, a21, x1): ($t, $t, $t) = (1.2, 0.7, 0.3);
                let mut pair: [$t; 2] = [0.0; 2];
                let abis: [unsafe extern "C" fn($t, $t, $t, *mut $t, *mut RmActivityErrorDetail) -> i32; 2] = [$ml, $vl];
                let cores: [fn($t, $t, $t) -> Result<[$t; 2], Error>; 2] = [binary::margules_ln_gamma, binary::van_laar_ln_gamma];
                for (abi, core) in abis.into_iter().zip(cores) {
                    // SAFETY: pair is writable for two values.
                    let code = unsafe { abi(a12, a21, x1, pair.as_mut_ptr(), ptr::null_mut()) };
                    assert_eq!(code, 0);
                    assert_eq!(pair.map(<$t>::to_bits), core(a12, a21, x1).unwrap().map(<$t>::to_bits));
                }
                let mut out: $t = 0.0;
                let abis: [unsafe extern "C" fn($t, $t, $t, *mut $t, *mut RmActivityErrorDetail) -> i32; 2] = [$mg, $vg];
                let cores: [fn($t, $t, $t) -> Result<$t, Error>; 2] = [binary::margules_gibbs_excess, binary::van_laar_gibbs_excess];
                for (abi, core) in abis.into_iter().zip(cores) {
                    // SAFETY: out is writable for one value.
                    let code = unsafe { abi(a12, a21, x1, &raw mut out, ptr::null_mut()) };
                    assert_eq!(code, 0);
                    assert_eq!(out.to_bits(), core(a12, a21, x1).unwrap().to_bits());
                }
                let a: [$t; 4] = [0.0, -0.3, 0.2, 0.0];
                let x: [$t; 2] = [0.3, 0.7];
                let table = RmActivityInteraction { n: 2, a: a.as_ptr(), a_len: 4, b: ptr::null(), b_len: 0, e: ptr::null(), e_len: 0, f: ptr::null(), f_len: 0 };
                let core = Interaction::new(2, &a, &[], &[], &[]).unwrap();
                let (mut work, mut expected) = ([0.0; 2], [0.0; 2]);
                wilson::wilson_ln_gamma(&core, 350.0, &x, &mut work, &mut expected).unwrap();
                // SAFETY: arrays are live, correctly sized, and disjoint.
                let code = unsafe { $wl(&raw const table, 350.0, x.as_ptr(), 2, work.as_mut_ptr(), 2, pair.as_mut_ptr(), 2, ptr::null_mut()) };
                assert_eq!(code, 0);
                assert_eq!(pair.map(<$t>::to_bits), expected.map(<$t>::to_bits));
                // SAFETY: table and x are readable; out is disjoint and writable.
                let code = unsafe { $wg(&raw const table, 350.0, x.as_ptr(), 2, &raw mut out, ptr::null_mut()) };
                assert_eq!(code, 0);
                assert_eq!(out.to_bits(), wilson::wilson_gibbs_excess(&core, 350.0, &x).unwrap().to_bits());
            }
        };
    }
    parity!(bits_f64, f64, rm_activity_margules_ln_gamma, rm_activity_margules_gibbs_excess, rm_activity_van_laar_ln_gamma, rm_activity_van_laar_gibbs_excess, rm_activity_wilson_ln_gamma, rm_activity_wilson_gibbs_excess);
    parity!(bits_f32, f32, rm_activity_margules_ln_gamma_f32, rm_activity_margules_gibbs_excess_f32, rm_activity_van_laar_ln_gamma_f32, rm_activity_van_laar_gibbs_excess_f32, rm_activity_wilson_ln_gamma_f32, rm_activity_wilson_gibbs_excess_f32);
    #[test]
    fn errors_and_null_precedence() {
        let (mut pair, mut work) = ([42.0; 2], [0.0; 2]);
        let x = [0.3, 0.7];
        let a = [0.0; 4];
        let mut table = RmActivityInteraction { n: 2, a: a.as_ptr(), a_len: 3, b: ptr::null(), b_len: 0, e: ptr::null(), e_len: 0, f: ptr::null(), f_len: 0 };
        // SAFETY: pair holds two writable values; NaN is checked by the core.
        let code = unsafe { rm_activity_margules_ln_gamma(f64::NAN, 1.0, 0.3, pair.as_mut_ptr(), ptr::null_mut()) };
        assert_eq!(code, 257);
        assert_eq!(pair.map(f64::to_bits), [42.0_f64.to_bits(); 2]);
        // SAFETY: all pointers refer to live disjoint arrays of the stated lengths.
        let code = unsafe { rm_activity_wilson_ln_gamma(&raw const table, 350.0, x.as_ptr(), 2, work.as_mut_ptr(), 2, pair.as_mut_ptr(), 2, ptr::null_mut()) };
        assert_eq!(code, 257);
        table.a_len = 4;
        // SAFETY: work holds at least the one stated element.
        let code = unsafe { rm_activity_wilson_ln_gamma(&raw const table, 350.0, x.as_ptr(), 2, work.as_mut_ptr(), 1, pair.as_mut_ptr(), 2, ptr::null_mut()) };
        assert_eq!(code, 1281);
        table.b_len = 4;
        // SAFETY: the null table field is rejected before slice creation.
        let code = unsafe { rm_activity_wilson_ln_gamma(&raw const table, 350.0, x.as_ptr(), 2, work.as_mut_ptr(), 2, pair.as_mut_ptr(), 2, ptr::null_mut()) };
        assert_eq!(code, 260);
        // SAFETY: both nulls are rejected, with the table parameter first.
        let code = unsafe { rm_activity_wilson_ln_gamma(&raw const table, 350.0, ptr::null(), 0, work.as_mut_ptr(), 2, pair.as_mut_ptr(), 2, ptr::null_mut()) };
        assert_eq!(code, 260);
        table.b_len = 0;
        // SAFETY: null x is rejected even with zero length and invalid t.
        let code = unsafe { rm_activity_wilson_ln_gamma(&raw const table, -1.0, ptr::null(), 0, work.as_mut_ptr(), 2, pair.as_mut_ptr(), 2, ptr::null_mut()) };
        assert_eq!(code, 772);
        // SAFETY: null output is rejected before the NaN input is checked.
        let code = unsafe { rm_activity_margules_ln_gamma(f64::NAN, 1.0, 0.3, ptr::null_mut(), ptr::null_mut()) };
        assert_eq!(code, 1028);
        let mut out = 42.0;
        // SAFETY: scalar out is valid; overflow is reported without a write.
        let code = unsafe { rm_activity_van_laar_gibbs_excess(f64::MAX, f64::MAX, 0.3, &raw mut out, ptr::null_mut()) };
        assert_eq!(code, 2);
        assert_eq!(out.to_bits(), 42.0_f64.to_bits());
    }
    #[test]
    fn error_mapping() {
        assert_eq!(error_code(&Error::NoValue { reason: "test" }, &[]), 2);
        assert_eq!(error_code(&Error::NotConverged { steps: 7 }, &[]), 3);
        let e = Error::InvalidInput { name: "a", reason: "test" };
        assert_eq!(error_code(&e, &[&["a"], &["a"]]), 257);
        assert_eq!(error_code(&e, &[&["x"]]), 1);
        assert_eq!(at(1, Some(usize::MAX)), 1);
        assert_eq!(finish(run(&[], &[], || Ok(())), ptr::null_mut()), 0);
        assert_eq!(finish(run(&[], &[], || Err(e)), ptr::null_mut()), 1);
    }
    #[cfg(feature = "std")]
    #[test]
    fn panic_is_caught() {
        let mut detail = dirty();
        assert_eq!(finish(run(&[], &[], || std::panic::panic_any("boundary test")), &raw mut detail), 5);
        text(detail.field, "");
        text(detail.reason, "the library had an internal error");
    }
    #[cfg(target_pointer_width = "64")]
    #[test]
    fn layout() {
        macro_rules! check {
            ($t:ty) => {
                assert_eq!(size_of::<RmActivityInteraction<$t>>(), 72);
                assert_eq!([offset_of!(RmActivityInteraction<$t>, n), offset_of!(RmActivityInteraction<$t>, a), offset_of!(RmActivityInteraction<$t>, a_len), offset_of!(RmActivityInteraction<$t>, b), offset_of!(RmActivityInteraction<$t>, b_len), offset_of!(RmActivityInteraction<$t>, e), offset_of!(RmActivityInteraction<$t>, e_len), offset_of!(RmActivityInteraction<$t>, f), offset_of!(RmActivityInteraction<$t>, f_len)], [0, 8, 16, 24, 32, 40, 48, 56, 64]);
            };
        }
        check!(f64);
        check!(f32);
    }
    #[test]
    fn detail_layout() {
        assert_eq!(size_of::<RmActivityErrorDetail>(), 208);
        assert_eq!([offset_of!(RmActivityErrorDetail, code), offset_of!(RmActivityErrorDetail, set), offset_of!(RmActivityErrorDetail, expected), offset_of!(RmActivityErrorDetail, found), offset_of!(RmActivityErrorDetail, index), offset_of!(RmActivityErrorDetail, expected_value), offset_of!(RmActivityErrorDetail, found_value), offset_of!(RmActivityErrorDetail, field), offset_of!(RmActivityErrorDetail, reason)], [0, 4, 8, 16, 24, 32, 40, 48, 80]);
    }
    fn zero() -> RmActivityErrorDetail {
        RmActivityErrorDetail { code: 0, set: 0, expected: 0, found: 0, index: 0, expected_value: 0.0, found_value: 0.0, field: [0; 32], reason: [0; 128] }
    }
    fn dirty() -> RmActivityErrorDetail {
        RmActivityErrorDetail { code: 99, set: 99, expected: 99, found: 99, index: 99, expected_value: 99.0, found_value: 99.0, field: [99; 32], reason: [99; 128] }
    }
    fn text<const N: usize>(bytes: [c_char; N], expected: &str) {
        let bytes = bytes.map(|b| u8::from_ne_bytes(b.to_ne_bytes()));
        assert!(bytes.iter().skip(expected.len()).all(|&b| b == 0));
        assert_eq!(core::str::from_utf8(bytes.get(..expected.len()).unwrap()).unwrap(), expected);
    }
    macro_rules! details {
        ($test:ident, $case:ident, $t:ty, $ml:ident, $vl:ident, $vg:ident, $wl:ident) => {
            fn $case(case: usize, detail: *mut RmActivityErrorDetail) -> (i32, [$t; 2]) {
                let (mut out, mut work) = ([42.0; 2], [0.0; 2]);
                let (a, x): ([$t; 4], [$t; 2]) = ([0.0; 4], [0.3, 0.7]);
                let table = RmActivityInteraction { n: 2, a: a.as_ptr(), a_len: if case == 2 { 3 } else { 4 }, b: ptr::null(), b_len: if case == 4 { 4 } else { 0 }, e: ptr::null(), e_len: 0, f: ptr::null(), f_len: 0 };
                let code = match case {
                    // SAFETY: output and optional detail are live and disjoint.
                    0 => unsafe { $ml(<$t>::NAN, 0.8, 0.3, out.as_mut_ptr(), detail) },
                    // SAFETY: output and optional detail are live and disjoint.
                    1 => unsafe { $vl(1.0, -1.0, 0.5, out.as_mut_ptr(), detail) },
                    // SAFETY: arrays have their stated lengths; null x is rejected before use.
                    2..=4 => unsafe { $wl(&raw const table, 350.0, if case == 3 { ptr::null() } else { x.as_ptr() }, 2, work.as_mut_ptr(), 2, out.as_mut_ptr(), 2, detail) },
                    // SAFETY: output and optional detail are live and disjoint.
                    _ => unsafe { $vg(<$t>::MAX, <$t>::MAX, 0.3, out.as_mut_ptr(), detail) },
                };
                (code, out)
            }
            #[test]
            fn $test() {
                let cases = [(257, "a12", "must be finite"), (513, "a21", "parameters must both be zero or nonzero with the same sign"), (257, "a", "has the wrong length"), (772, "x", "the pointer is null"), (260, "b", "the pointer is null"), (2, "", "the result is not a finite value of the type")];
                for (case, (code, field, reason)) in cases.into_iter().enumerate().take(if size_of::<$t>() == 4 { 5 } else { 6 }) {
                    let mut detail = dirty();
                    let (actual, out) = $case(case, &raw mut detail);
                    assert_eq!(actual, code);
                    assert_eq!(out.map(<$t>::to_bits), [42.0; 2].map(<$t>::to_bits));
                    let mut expected = zero();
                    expected.code = code;
                    expected.field = detail.field;
                    expected.reason = detail.reason;
                    assert_eq!(detail, expected);
                    text(detail.field, field);
                    text(detail.reason, reason);
                    let (actual, out) = $case(case, ptr::null_mut());
                    assert_eq!(actual, code);
                    assert_eq!(out.map(<$t>::to_bits), [42.0; 2].map(<$t>::to_bits));
                    let mut out = [0.0; 2];
                    // SAFETY: output and detail are live and disjoint.
                    assert_eq!(unsafe { $ml(1.0, 0.8, 0.3, out.as_mut_ptr(), &raw mut detail) }, 0);
                    assert_eq!(detail, zero());
                }
            }
        };
    }
    details!(details_f64, case_f64, f64, rm_activity_margules_ln_gamma, rm_activity_van_laar_ln_gamma, rm_activity_van_laar_gibbs_excess, rm_activity_wilson_ln_gamma);
    details!(details_f32, case_f32, f32, rm_activity_margules_ln_gamma_f32, rm_activity_van_laar_ln_gamma_f32, rm_activity_van_laar_gibbs_excess_f32, rm_activity_wilson_ln_gamma_f32);
    #[test]
    fn finite_f32_maximum() {
        let mut detail = dirty();
        let (code, out) = case_f32(5, &raw mut detail);
        assert_eq!(code, 0);
        assert_eq!(detail, zero());
        assert_eq!(out.first().unwrap().to_bits(), binary::van_laar_gibbs_excess(f32::MAX, f32::MAX, 0.3).unwrap().to_bits());
        assert_eq!(case_f32(5, ptr::null_mut()).0, 0);
    }
    #[test]
    fn core_details_and_truncation() {
        for steps in [0, 200] {
            let detail = fault_of(&Error::NotConverged { steps }, &[]).detail();
            let mut expected = zero();
            expected.code = 3;
            expected.set = RM_ACTIVITY_DETAIL_FOUND;
            expected.found = u64::from(steps);
            assert_eq!(detail, expected);
        }
        let detail = fault_of(&Error::InvalidInput { name: "n", reason: "needs at least one row" }, &[&["lambda", "n", "a", "b", "e", "f"], &["t"]]).detail();
        assert_eq!(detail.code, 257);
        text(detail.field, "n");
        for (source, expected) in [("1234567890123456789012345678901", "1234567890123456789012345678901"), ("12345678901234567890123456789012", "1234567890123456789012345678901"), ("1234567890123456789012345678901234567890", "1234567890123456789012345678901"), ("123456789012345678901234567890é", "123456789012345678901234567890")] {
            let detail = Fault { code: 1, field: source, reason: source, found: None }.detail();
            text(detail.field, expected);
            text(detail.reason, source);
        }
        let prefix = "123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890123456";
        for source in [concat!("123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890123456", "7"), concat!("123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890123456", "78"), concat!("123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890123456", "78901234567890123456789012345678901234")] {
            let detail = Fault { code: 1, field: "", reason: source, found: None }.detail();
            text(detail.reason, source.get(..127).unwrap());
        }
        let detail = Fault { code: 1, field: "", reason: concat!("123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890123456", "é"), found: None }.detail();
        text(detail.reason, prefix);
        for (bit, expected) in [(RM_ACTIVITY_DETAIL_EXPECTED, 1), (RM_ACTIVITY_DETAIL_FOUND, 2), (RM_ACTIVITY_DETAIL_INDEX, 4), (RM_ACTIVITY_DETAIL_EXPECTED_VALUE, 8), (RM_ACTIVITY_DETAIL_FOUND_VALUE, 16)] { assert_eq!(bit, expected); }
    }
    #[cfg(feature = "std")]
    #[test]
    fn independent_callers() {
        std::thread::scope(|scope| {
            for (case, code, field) in [(0, 257, "a12"), (1, 513, "a21"), (2, 257, "a"), (3, 772, "x")] {
                scope.spawn(move || {
                    for call in [case_f64, case_f32_bridge] {
                        let mut detail = dirty();
                        assert_eq!(call(case, &raw mut detail).0, code);
                        assert_eq!(detail.code, code);
                        text(detail.field, field);
                    }
                });
            }
        });
    }
    #[cfg(feature = "std")]
    fn case_f32_bridge(case: usize, detail: *mut RmActivityErrorDetail) -> (i32, [f64; 2]) {
        let (code, out) = case_f32(case, detail);
        (code, out.map(f64::from))
    }
    #[test]
    fn metadata() {
        assert_eq!(rm_activity_error_kind(769), 1);
        for (kind, name) in [(0, "ok"), (1, "invalid_input"), (2, "no_value"), (3, "not_converged"), (4, "null_pointer"), (5, "panic"), (6, "unknown_error"), (99, "unknown")] {
            // SAFETY: metadata functions return static nul-terminated strings.
            assert_eq!(unsafe { core::ffi::CStr::from_ptr(rm_activity_error_kind_name(kind)) }.to_str().unwrap(), name);
        }
        // SAFETY: version returns a static nul-terminated string.
        assert_eq!(unsafe { core::ffi::CStr::from_ptr(rm_activity_version()) }.to_str().unwrap(), ricemath_activity::VERSION);
        assert_eq!(RM_ACTIVITY_WILSON_WORK, ricemath_activity::WILSON_WORK);
        assert_eq!(RM_ACTIVITY_NRTL_WORK, ricemath_activity::NRTL_WORK);
        assert_eq!(RM_ACTIVITY_UNIQUAC_WORK, ricemath_activity::UNIQUAC_WORK);
        assert_eq!(RM_ACTIVITY_GAS_CONSTANT.to_bits(), ricemath_activity::GAS_CONSTANT.to_bits());
    }

    macro_rules! model_parity {
        ($d:tt, $test:ident, $t:ty, $nl:ident, $ng:ident, $ql:ident, $qg:ident, $rl:ident, $rg:ident, $fl:ident, $fg:ident, $ul:ident, $ug:ident, $dl:ident, $dg:ident) => {
            #[test]
            fn $test() {
                let a: [$t; 4] = [0.0, -0.3, 0.2, 0.0];
                let b: [$t; 4] = [0.0, -150.0, -420.0, 0.0];
                let alpha: [$t; 4] = [0.0, 0.3, 0.3, 0.0];
                let (r, q): ([$t; 2], [$t; 2]) = ([2.1, 0.92], [1.97, 1.4]);
                let (v, delta): ([$t; 2], [$t; 2]) = ([1e-4, 2e-4], [20000.0, 15000.0]);
                let x: [$t; 2] = [0.4, 0.6];
                let tau = RmActivityInteraction { n: 2, a: a.as_ptr(), a_len: 4, b: b.as_ptr(), b_len: 4, e: ptr::null(), e_len: 0, f: ptr::null(), f_len: 0 };
                let nrtl = RmActivityNrtl { tau, alpha: alpha.as_ptr(), alpha_len: 4 };
                let uniquac = RmActivityUniquac { tau, r: r.as_ptr(), r_len: 2, q: q.as_ptr(), q_len: 2 };
                let regular = RmActivityRegular { v: v.as_ptr(), v_len: 2, delta: delta.as_ptr(), delta_len: 2 };
                let core_tau = Interaction::new(2, &a, &b, &[], &[]).unwrap();
                let (mut out, mut expected, mut work): ([$t; 2], [$t; 2], [f64; 17]) = ([0.0; 2], [0.0; 2], [0.0; 17]);
                macro_rules! logarithms {
                    ($d abi:ident, $d model:ident, $d temp:expr, $d core:expr $d (, $d scratch:expr)*) => {
                        $d core.unwrap();
                        // SAFETY: model, arrays and buffers are live, correctly sized and disjoint.
                        assert_eq!(unsafe { $d abi(&raw const $d model, $d temp, x.as_ptr(), 2, $d ($d scratch, 17,)* out.as_mut_ptr(), 2, ptr::null_mut()) }, 0);
                        assert_eq!(out.map(<$t>::to_bits), expected.map(<$t>::to_bits));
                    };
                }
                macro_rules! energy {
                    ($d abi:ident, $d model:ident, $d temp:expr, $d core:expr $d (, $d scratch:expr)*) => {
                        let expected = $d core.unwrap();
                        let mut out: $t = 42.0;
                        // SAFETY: model and x are readable; scratch and scalar output are disjoint.
                        assert_eq!(unsafe { $d abi(&raw const $d model, $d temp, x.as_ptr(), 2, $d ($d scratch, 17,)* &raw mut out, ptr::null_mut()) }, 0);
                        assert_eq!(out.to_bits(), expected.to_bits());
                    };
                }
                logarithms!($nl, nrtl, 350.0, ricemath_activity::nrtl_ln_gamma(&core_tau, &alpha, 350.0, &x, &mut work, &mut expected), work.as_mut_ptr());
                energy!($ng, nrtl, 350.0, ricemath_activity::nrtl_gibbs_excess(&core_tau, &alpha, 350.0, &x));
                logarithms!($ql, uniquac, 350.0, ricemath_activity::uniquac_ln_gamma(&r, &q, &core_tau, 350.0, &x, &mut work, &mut expected), work.as_mut_ptr());
                energy!($qg, uniquac, 350.0, ricemath_activity::uniquac_gibbs_excess(&r, &q, &core_tau, 350.0, &x));
                logarithms!($rl, regular, 300.0, ricemath_activity::regular_ln_gamma(&v, &delta, 300.0, &x, &mut expected));
                energy!($rg, regular, 300.0, ricemath_activity::regular_gibbs_excess(&v, &delta, 300.0, &x));
                logarithms!($fl, regular, 300.0, ricemath_activity::regular_flory_huggins_ln_gamma(&v, &delta, 300.0, &x, &mut expected));
                energy!($fg, regular, 300.0, ricemath_activity::regular_flory_huggins_gibbs_excess(&v, &delta, 300.0, &x));
                let values = |key| -> std::vec::Vec<$t> {
                    include_str!("../../tests/fixtures/cases.tsv").lines().find_map(|line| {
                        let mut parts = line.split('\t');
                        (parts.next() == Some("301") && parts.next() == Some(key)).then(|| parts.next().unwrap().split(',').map(|v| v.parse().unwrap()).collect())
                    }).unwrap()
                };
                let (r, q, nu, b) = (values("R"), values("Q"), values("nu"), values("b"));
                let main = [0, 0, 1, 2, 3];
                let groups = RmActivityGroups { n: 2, m: 4, r: r.as_ptr(), r_len: 5, q: q.as_ptr(), q_len: 5, main: main.as_ptr(), main_len: 5, nu: nu.as_ptr(), nu_len: 10 };
                let psi = RmActivityInteraction { n: 4, a: ptr::null(), a_len: 0, b: b.as_ptr(), b_len: 16, e: ptr::null(), e_len: 0, f: ptr::null(), f_len: 0 };
                let mut unifac = RmActivityUnifac { groups, psi };
                let core_groups = ricemath_activity::Groups::new(2, 4, &r, &q, &main, &nu).unwrap();
                let core_psi = Interaction::new(4, &[], &b, &[], &[]).unwrap();
                logarithms!($ul, unifac, 330.0, ricemath_activity::unifac_ln_gamma(&core_groups, &core_psi, 330.0, &x, &mut work, &mut expected), work.as_mut_ptr());
                energy!($ug, unifac, 330.0, ricemath_activity::unifac_gibbs_excess(&core_groups, &core_psi, 330.0, &x, &mut work), work.as_mut_ptr());
                logarithms!($dl, unifac, 330.0, ricemath_activity::unifac_dortmund_ln_gamma(&core_groups, &core_psi, 330.0, &x, &mut work, &mut expected), work.as_mut_ptr());
                energy!($dg, unifac, 330.0, ricemath_activity::unifac_dortmund_gibbs_excess(&core_groups, &core_psi, 330.0, &x, &mut work), work.as_mut_ptr());
                let mut invalid = nrtl;
                invalid.alpha_len = 3;
                let mut scalar: $t = 42.0;
                let mut detail = dirty();
                for details in [&raw mut detail, ptr::null_mut()] {
                    // SAFETY: readable model and x, disjoint scalar and optional detail output.
                    assert_eq!(unsafe { $ng(&raw const invalid, 350.0, x.as_ptr(), 2, &raw mut scalar, details) }, 257);
                }
                assert_eq!(scalar.to_bits(), [42.0; 1].map(<$t>::to_bits)[0]);
                text(detail.field, "alpha"); text(detail.reason, "has the wrong length");
                // SAFETY: work contains the single advertised element; the core rejects its length.
                assert_eq!(unsafe { $ul(&raw const unifac, 330.0, x.as_ptr(), 2, work.as_mut_ptr(), 1, out.as_mut_ptr(), 2, ptr::null_mut()) }, 1281);
                unifac.groups.main = ptr::null();
                for details in [&raw mut detail, ptr::null_mut()] {
                    // SAFETY: missing main is rejected before any slices are created, even with null x.
                    assert_eq!(unsafe { $ug(&raw const unifac, 330.0, ptr::null(), 2, work.as_mut_ptr(), 17, &raw mut scalar, details) }, 260);
                }
                text(detail.field, "main"); text(detail.reason, "the pointer is null");
            }
        };
    }
    model_parity!($, models_f64, f64, rm_activity_nrtl_ln_gamma, rm_activity_nrtl_gibbs_excess, rm_activity_uniquac_ln_gamma, rm_activity_uniquac_gibbs_excess, rm_activity_regular_ln_gamma, rm_activity_regular_gibbs_excess, rm_activity_regular_flory_huggins_ln_gamma, rm_activity_regular_flory_huggins_gibbs_excess, rm_activity_unifac_ln_gamma, rm_activity_unifac_gibbs_excess, rm_activity_unifac_dortmund_ln_gamma, rm_activity_unifac_dortmund_gibbs_excess);
    model_parity!($, models_f32, f32, rm_activity_nrtl_ln_gamma_f32, rm_activity_nrtl_gibbs_excess_f32, rm_activity_uniquac_ln_gamma_f32, rm_activity_uniquac_gibbs_excess_f32, rm_activity_regular_ln_gamma_f32, rm_activity_regular_gibbs_excess_f32, rm_activity_regular_flory_huggins_ln_gamma_f32, rm_activity_regular_flory_huggins_gibbs_excess_f32, rm_activity_unifac_ln_gamma_f32, rm_activity_unifac_gibbs_excess_f32, rm_activity_unifac_dortmund_ln_gamma_f32, rm_activity_unifac_dortmund_gibbs_excess_f32);
    #[test]
    fn group_work_length() {
        let mut out = 0;
        // SAFETY: out is writable and detail is optional.
        assert_eq!(unsafe { rm_activity_unifac_work_len(2, 3, &raw mut out, ptr::null_mut()) }, 0);
        assert_eq!(out, 11);
    }
    #[cfg(target_pointer_width = "64")]
    #[test]
    fn model_layouts() {
        macro_rules! check {
            ($t:ty) => {
                assert_eq!([size_of::<RmActivityNrtl<$t>>(), size_of::<RmActivityUniquac<$t>>(), size_of::<RmActivityRegular<$t>>(), size_of::<RmActivityGroups<$t>>(), size_of::<RmActivityUnifac<$t>>()], [88, 104, 32, 80, 152]);
                assert_eq!([offset_of!(RmActivityNrtl<$t>, tau), offset_of!(RmActivityNrtl<$t>, alpha), offset_of!(RmActivityNrtl<$t>, alpha_len)], [0, 72, 80]);
                assert_eq!([offset_of!(RmActivityUniquac<$t>, tau), offset_of!(RmActivityUniquac<$t>, r), offset_of!(RmActivityUniquac<$t>, r_len), offset_of!(RmActivityUniquac<$t>, q), offset_of!(RmActivityUniquac<$t>, q_len)], [0, 72, 80, 88, 96]);
                assert_eq!([offset_of!(RmActivityRegular<$t>, v), offset_of!(RmActivityRegular<$t>, v_len), offset_of!(RmActivityRegular<$t>, delta), offset_of!(RmActivityRegular<$t>, delta_len)], [0, 8, 16, 24]);
                assert_eq!([offset_of!(RmActivityGroups<$t>, n), offset_of!(RmActivityGroups<$t>, m), offset_of!(RmActivityGroups<$t>, r), offset_of!(RmActivityGroups<$t>, r_len), offset_of!(RmActivityGroups<$t>, q), offset_of!(RmActivityGroups<$t>, q_len), offset_of!(RmActivityGroups<$t>, main), offset_of!(RmActivityGroups<$t>, main_len), offset_of!(RmActivityGroups<$t>, nu), offset_of!(RmActivityGroups<$t>, nu_len)], [0, 8, 16, 24, 32, 40, 48, 56, 64, 72]);
                assert_eq!([offset_of!(RmActivityUnifac<$t>, groups), offset_of!(RmActivityUnifac<$t>, psi)], [0, 80]);
            };
        }
        check!(f64); check!(f32);
    }
    // Check one call with a detail struct that starts as 0x5a bytes and again with a null detail.
    fn expect(call: &mut dyn FnMut(*mut RmActivityErrorDetail) -> i32, code: i32, field: &str, reason: &str) {
        let byte = i32::from_ne_bytes([0x5a; 4]);
        let mut detail = RmActivityErrorDetail { code: byte, set: 0x5a5a_5a5a, expected: !0, found: !0, index: !0, expected_value: 1.0, found_value: 1.0, field: [0x5a; 32], reason: [0x5a; 128] };
        assert_eq!(call(&raw mut detail), code);
        let mut expected = zero();
        expected.code = code;
        expected.field = detail.field;
        expected.reason = detail.reason;
        assert_eq!(detail, expected);
        text(detail.field, field);
        text(detail.reason, reason);
        assert_eq!(call(ptr::null_mut()), code);
    }
    macro_rules! detail_values {
        ($test:ident, $t:ty, $nl:ident, $ug:ident, $rl:ident, $ql:ident) => {
            #[test]
            fn $test() {
                const MARK: $t = 42.0;
                let (a, b): ([$t; 4], [$t; 4]) = ([0.0, -0.3, 0.2, 0.0], [0.0, -150.0, -420.0, 0.0]);
                let alpha: [$t; 4] = [0.0, 0.3, 0.3, 0.0];
                let (r, q, v, delta): ([$t; 2], [$t; 2], [$t; 2], [$t; 2]) = ([2.1, 0.92], [1.97, 1.4], [1e-4, 2e-4], [20000.0, 15000.0]);
                let x: [$t; 2] = [0.4, 0.6];
                let tau = RmActivityInteraction { n: 2, a: a.as_ptr(), a_len: 4, b: b.as_ptr(), b_len: 4, e: ptr::null(), e_len: 0, f: ptr::null(), f_len: 0 };
                let nrtl = RmActivityNrtl { tau, alpha: alpha.as_ptr(), alpha_len: 4 };
                let uniquac = RmActivityUniquac { tau, r: r.as_ptr(), r_len: 2, q: q.as_ptr(), q_len: 2 };
                let regular = RmActivityRegular { v: v.as_ptr(), v_len: 2, delta: delta.as_ptr(), delta_len: 2 };
                let fixture = |case: &str, key: &str| -> std::vec::Vec<$t> {
                    include_str!("../../tests/fixtures/cases.tsv").lines().find_map(|line| {
                        let mut parts = line.split('\t');
                        (parts.next() == Some(case) && parts.next() == Some(key)).then(|| parts.next().unwrap().split(',').map(|v| v.parse().unwrap()).collect())
                    }).unwrap()
                };
                let (ur, uq, nu, ub) = (fixture("301", "R"), fixture("301", "Q"), fixture("301", "nu"), fixture("301", "b"));
                let main = [0, 0, 1, 2, 3];
                let groups = RmActivityGroups { n: 2, m: 4, r: ur.as_ptr(), r_len: 5, q: uq.as_ptr(), q_len: 5, main: main.as_ptr(), main_len: 5, nu: nu.as_ptr(), nu_len: 10 };
                let psi = RmActivityInteraction { n: 4, a: ptr::null(), a_len: 0, b: ub.as_ptr(), b_len: 16, e: ptr::null(), e_len: 0, f: ptr::null(), f_len: 0 };
                let unifac = RmActivityUnifac { groups, psi };
                let (mut out, mut work): ([$t; 3], [f64; 17]) = ([MARK; 3], [0.0; 17]);
                // Each call keeps its output marker; the macro checks that after the call.
                macro_rules! keep { ($d:ident, $e:expr) => {{
                    out.fill(MARK);
                    // SAFETY: model, x and buffers are live and disjoint; the call rejects or runs the input.
                    let code = unsafe { $e };
                    assert!(out.iter().all(|o| o.to_bits() == MARK.to_bits()));
                    code
                }}; }
                macro_rules! bare { ($e:expr) => {
                    // SAFETY: model and x are live; the null output is rejected before any write.
                    unsafe { $e }
                }; }
                let w = work.as_mut_ptr();
                let o = out.as_mut_ptr();
                // SAFETY (all calls below): models, x and buffers are live and disjoint; the core or the null check rejects the call.
                let mut u = uniquac;
                u.r_len = 1;
                expect(&mut |d| keep!(d, $ql(&raw const u, 350.0, x.as_ptr(), 2, w, 17, o, 2, d)), 257, "r", "has the wrong length");
                let mut g = regular;
                g.v_len = 0;
                expect(&mut |d| keep!(d, $rl(&raw const g, 300.0, x.as_ptr(), 2, o, 2, d)), 257, "v", "is too short");
                g = regular;
                g.delta_len = 1;
                expect(&mut |d| keep!(d, $rl(&raw const g, 300.0, x.as_ptr(), 2, o, 2, d)), 257, "delta", "has the wrong length");
                let mut f = unifac;
                let b9: [$t; 9] = [0.0, 1.0, 2.0, 3.0, 0.0, 4.0, 5.0, 6.0, 0.0];
                f.psi.n = 3;
                f.psi.b = b9.as_ptr();
                f.psi.b_len = 9;
                expect(&mut |d| keep!(d, $ug(&raw const f, 330.0, x.as_ptr(), 2, w, 17, o, d)), 257, "psi", "has the wrong length");
                let bad_main = [0, 0, 1, 2, 4];
                f = unifac;
                f.groups.main = bad_main.as_ptr();
                expect(&mut |d| keep!(d, $ug(&raw const f, 330.0, x.as_ptr(), 2, w, 17, o, d)), 257, "main", "each main group index must be below m");
                let mut bad_nu = nu.clone();
                bad_nu[0] = 0.5;
                f = unifac;
                f.groups.nu = bad_nu.as_ptr();
                expect(&mut |d| keep!(d, $ug(&raw const f, 330.0, x.as_ptr(), 2, w, 17, o, d)), 257, "nu", "each count must be a whole number");
                expect(&mut |d| keep!(d, $rl(&raw const regular, 300.0, x.as_ptr(), 2, o, 3, d)), 1281, "out", "has the wrong length");
                expect(&mut |d| keep!(d, $nl(ptr::null(), 350.0, x.as_ptr(), 2, w, 17, o, 2, d)), 260, "model", "the pointer is null");
                let mut n = nrtl;
                n.alpha = ptr::null();
                expect(&mut |d| keep!(d, $nl(&raw const n, 350.0, x.as_ptr(), 2, w, 17, o, 2, d)), 260, "alpha", "the pointer is null");
                f = unifac;
                f.psi.b = ptr::null();
                expect(&mut |d| keep!(d, $ug(&raw const f, 330.0, x.as_ptr(), 2, w, 17, o, d)), 260, "b", "the pointer is null");
                // SAFETY: the null output is rejected before any write.
                expect(&mut |d| bare!($nl(&raw const nrtl, 350.0, x.as_ptr(), 2, w, 17, ptr::null_mut(), 2, d)), 1796, "out", "the pointer is null");
                // SAFETY: as above.
                expect(&mut |d| bare!($ug(&raw const unifac, 330.0, x.as_ptr(), 2, w, 17, ptr::null_mut(), d)), 1796, "out", "the pointer is null");
                // SAFETY: as above.
                expect(&mut |d| bare!($rl(&raw const regular, 300.0, x.as_ptr(), 2, ptr::null_mut(), 2, d)), 1284, "out", "the pointer is null");
                // SAFETY: as above.
                expect(&mut |d| bare!(rm_activity_unifac_work_len(2, 3, ptr::null_mut(), d)), 772, "out", "the pointer is null");
                // Case 142: a tau of -800 overflows the exponential, so the core finds no finite value.
                let (a142, alpha142) = (fixture("142", "a"), fixture("142", "alpha"));
                let tau142 = RmActivityInteraction { n: 2, a: a142.as_ptr(), a_len: 4, b: ptr::null(), b_len: 0, e: ptr::null(), e_len: 0, f: ptr::null(), f_len: 0 };
                let n142 = RmActivityNrtl { tau: tau142, alpha: alpha142.as_ptr(), alpha_len: 4 };
                let half: [$t; 2] = [0.5, 0.5];
                expect(&mut |d| keep!(d, $nl(&raw const n142, 300.0, half.as_ptr(), 2, w, 17, o, 2, d)), 2, "", "the result is not a finite value of the type");
                // A successful call with the same struct clears every field.
                let mut detail = RmActivityErrorDetail { code: 7, set: 7, expected: 7, found: 7, index: 7, expected_value: 7.0, found_value: 7.0, field: [0x5a; 32], reason: [0x5a; 128] };
                // SAFETY: valid model and buffers.
                assert_eq!(unsafe { $nl(&raw const nrtl, 350.0, x.as_ptr(), 2, w, 17, o, 2, &raw mut detail) }, 0);
                assert_eq!(detail, zero());
            }
        };
    }
    detail_values!(detail_values_f64, f64, rm_activity_nrtl_ln_gamma, rm_activity_unifac_gibbs_excess, rm_activity_regular_ln_gamma, rm_activity_uniquac_ln_gamma);
    detail_values!(detail_values_f32, f32, rm_activity_nrtl_ln_gamma_f32, rm_activity_unifac_gibbs_excess_f32, rm_activity_regular_ln_gamma_f32, rm_activity_uniquac_ln_gamma_f32);

}
