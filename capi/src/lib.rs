//! Stateless C bindings for activity models.
#![cfg_attr(not(feature = "std"), no_std)]

use ricemath_activity::{Error, Float, Interaction, binary, wilson};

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

fn run(nulls: &[bool], params: &[&[&str]], f: impl FnOnce() -> Result<(), Error>) -> i32 {
    if let Some(p) = nulls.iter().position(|&v| v) {
        return at(RM_ACTIVITY_NULL_POINTER, Some(p));
    }
    match guard(f) {
        Ok(Ok(())) => RM_ACTIVITY_OK,
        Ok(Err(e)) => error_code(&e, params),
        Err(()) => RM_ACTIVITY_PANIC,
    }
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

unsafe fn missing<T>(p: *const RmActivityInteraction<T>) -> bool {
    if p.is_null() {
        return true;
    }
    // SAFETY: caller supplies a readable aligned table whenever it is nonnull.
    let p = unsafe { &*p };
    (p.a.is_null() && p.a_len != 0)
        || (p.b.is_null() && p.b_len != 0)
        || (p.e.is_null() && p.e_len != 0)
        || (p.f.is_null() && p.f_len != 0)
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

#[rustfmt::skip]
macro_rules! abi {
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
    (val, $a:ident) => { false };
    (len, $a:ident) => { false };
    // SAFETY: the C caller guarantees a readable table when nonnull.
    (table, $a:ident) => { unsafe { missing($a) } };
    ($kind:ident, $a:ident) => { $a.is_null() };
}
#[rustfmt::skip]
macro_rules! names {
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
        /// All slice sizes in bytes must fit `isize::MAX` within a single allocation.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($a: abi!($kind, $t)),*) -> i32 {
            run(&[$(null!($kind, $a)),*], &[$(names!($kind, $a)),*], || {
                // SAFETY: nulls were checked; remaining pointer requirements are the caller's contract.
                unsafe { $body }
            })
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

#[cfg(test)]
mod tests {
    use super::*;
    use core::{
        mem::{offset_of, size_of},
        ptr,
    };

    macro_rules! parity {
        ($test:ident, $t:ty, $ml:ident, $mg:ident, $vl:ident, $vg:ident, $wl:ident, $wg:ident) => {
            #[test]
            fn $test() {
                let (a12, a21, x1) = (
                    <$t>::from_f64(1.2),
                    <$t>::from_f64(0.7),
                    <$t>::from_f64(0.3),
                );
                let mut pair = [<$t>::from_f64(0.0); 2];
                let pair_abis: [unsafe extern "C" fn($t, $t, $t, *mut $t) -> i32; 2] = [$ml, $vl];
                let pair_cores: [fn($t, $t, $t) -> Result<[$t; 2], Error>; 2] =
                    [binary::margules_ln_gamma, binary::van_laar_ln_gamma];
                for (abi, core) in pair_abis.into_iter().zip(pair_cores) {
                    // SAFETY: pair is writable for two values.
                    assert_eq!(unsafe { abi(a12, a21, x1, pair.as_mut_ptr()) }, 0);
                    assert_eq!(
                        pair.map(<$t>::to_bits),
                        core(a12, a21, x1).unwrap().map(<$t>::to_bits)
                    );
                }
                let mut out = <$t>::from_f64(0.0);
                let scalar_abis: [unsafe extern "C" fn($t, $t, $t, *mut $t) -> i32; 2] = [$mg, $vg];
                let scalar_cores: [fn($t, $t, $t) -> Result<$t, Error>; 2] =
                    [binary::margules_gibbs_excess, binary::van_laar_gibbs_excess];
                for (abi, core) in scalar_abis.into_iter().zip(scalar_cores) {
                    // SAFETY: out is writable for one value.
                    assert_eq!(unsafe { abi(a12, a21, x1, &raw mut out) }, 0);
                    assert_eq!(out.to_bits(), core(a12, a21, x1).unwrap().to_bits());
                }
                let a = [
                    <$t>::from_f64(0.0),
                    <$t>::from_f64(-0.3),
                    <$t>::from_f64(0.2),
                    <$t>::from_f64(0.0),
                ];
                let x = [<$t>::from_f64(0.3), <$t>::from_f64(0.7)];
                let table = RmActivityInteraction {
                    n: 2,
                    a: a.as_ptr(),
                    a_len: 4,
                    b: ptr::null(),
                    b_len: 0,
                    e: ptr::null(),
                    e_len: 0,
                    f: ptr::null(),
                    f_len: 0,
                };
                let core = Interaction::new(2, &a, &[], &[], &[]).unwrap();
                let (mut work, mut expected) = ([0.0; 2], [<$t>::from_f64(0.0); 2]);
                ricemath_activity::wilson::wilson_ln_gamma(
                    &core,
                    <$t>::from_f64(350.0),
                    &x,
                    &mut work,
                    &mut expected,
                )
                .unwrap();
                // SAFETY: arrays are live, correctly sized, and disjoint.
                assert_eq!(
                    unsafe {
                        $wl(
                            &raw const table,
                            <$t>::from_f64(350.0),
                            x.as_ptr(),
                            2,
                            work.as_mut_ptr(),
                            2,
                            pair.as_mut_ptr(),
                            2,
                        )
                    },
                    0
                );
                assert_eq!(pair.map(<$t>::to_bits), expected.map(<$t>::to_bits));
                // SAFETY: table and x are readable; out is disjoint and writable.
                assert_eq!(
                    unsafe {
                        $wg(
                            &raw const table,
                            <$t>::from_f64(350.0),
                            x.as_ptr(),
                            2,
                            &raw mut out,
                        )
                    },
                    0
                );
                assert_eq!(
                    out.to_bits(),
                    ricemath_activity::wilson::wilson_gibbs_excess(
                        &core,
                        <$t>::from_f64(350.0),
                        &x
                    )
                    .unwrap()
                    .to_bits()
                );
            }
        };
    }
    parity!(
        bits_f64,
        f64,
        rm_activity_margules_ln_gamma,
        rm_activity_margules_gibbs_excess,
        rm_activity_van_laar_ln_gamma,
        rm_activity_van_laar_gibbs_excess,
        rm_activity_wilson_ln_gamma,
        rm_activity_wilson_gibbs_excess
    );
    parity!(
        bits_f32,
        f32,
        rm_activity_margules_ln_gamma_f32,
        rm_activity_margules_gibbs_excess_f32,
        rm_activity_van_laar_ln_gamma_f32,
        rm_activity_van_laar_gibbs_excess_f32,
        rm_activity_wilson_ln_gamma_f32,
        rm_activity_wilson_gibbs_excess_f32
    );

    #[test]
    fn errors_and_null_precedence() {
        let (mut pair, mut work) = ([42.0; 2], [0.0; 2]);
        let x = [0.3, 0.7];
        let a = [0.0; 4];
        let mut table = RmActivityInteraction {
            n: 2,
            a: a.as_ptr(),
            a_len: 3,
            b: ptr::null(),
            b_len: 0,
            e: ptr::null(),
            e_len: 0,
            f: ptr::null(),
            f_len: 0,
        };
        // SAFETY: pair holds two writable values; NaN is checked by the core.
        assert_eq!(
            unsafe { rm_activity_margules_ln_gamma(f64::NAN, 1.0, 0.3, pair.as_mut_ptr()) },
            257
        );
        assert_eq!(pair.map(f64::to_bits), [42.0_f64.to_bits(); 2]);
        // SAFETY: all nonnull pointers refer to live disjoint arrays of the stated lengths.
        assert_eq!(
            unsafe {
                rm_activity_wilson_ln_gamma(
                    &raw const table,
                    350.0,
                    x.as_ptr(),
                    2,
                    work.as_mut_ptr(),
                    2,
                    pair.as_mut_ptr(),
                    2,
                )
            },
            257
        );
        table.a_len = 4;
        // SAFETY: work holds at least the one stated element.
        assert_eq!(
            unsafe {
                rm_activity_wilson_ln_gamma(
                    &raw const table,
                    350.0,
                    x.as_ptr(),
                    2,
                    work.as_mut_ptr(),
                    1,
                    pair.as_mut_ptr(),
                    2,
                )
            },
            1281
        );
        table.b_len = 4;
        // SAFETY: the null table field is rejected before slice creation.
        assert_eq!(
            unsafe {
                rm_activity_wilson_ln_gamma(
                    &raw const table,
                    350.0,
                    x.as_ptr(),
                    2,
                    work.as_mut_ptr(),
                    2,
                    pair.as_mut_ptr(),
                    2,
                )
            },
            260
        );
        table.b_len = 0;
        // SAFETY: null x is rejected even with zero length.
        assert_eq!(
            unsafe {
                rm_activity_wilson_ln_gamma(
                    &raw const table,
                    350.0,
                    ptr::null(),
                    0,
                    work.as_mut_ptr(),
                    2,
                    pair.as_mut_ptr(),
                    2,
                )
            },
            772
        );
        assert_eq!(error_code(&Error::NoValue { reason: "test" }, &[]), 2);
        assert_eq!(error_code(&Error::NotConverged { steps: 7 }, &[]), 3);
        assert_eq!(
            error_code(
                &Error::InvalidInput {
                    name: "missing",
                    reason: "test"
                },
                &[&["x"]]
            ),
            1
        );
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn layout() {
        macro_rules! check {
            ($t:ty) => {
                assert_eq!(size_of::<RmActivityInteraction<$t>>(), 72);
                assert_eq!(
                    [
                        offset_of!(RmActivityInteraction<$t>, n),
                        offset_of!(RmActivityInteraction<$t>, a),
                        offset_of!(RmActivityInteraction<$t>, a_len),
                        offset_of!(RmActivityInteraction<$t>, b),
                        offset_of!(RmActivityInteraction<$t>, b_len),
                        offset_of!(RmActivityInteraction<$t>, e),
                        offset_of!(RmActivityInteraction<$t>, e_len),
                        offset_of!(RmActivityInteraction<$t>, f),
                        offset_of!(RmActivityInteraction<$t>, f_len)
                    ],
                    [0, 8, 16, 24, 32, 40, 48, 56, 64]
                );
            };
        }
        check!(f64);
        check!(f32);
    }
}
