//! Given binary fixture inputs, batch lanes preserve scalar bits and errors.
mod common;
use ricemath_activity::binary::*;
use ricemath_activity::{Error, Float, batch::*};

type Scalar<T, R> = fn(T, T, T) -> Result<R, Error>;
type Batch<T, R> = fn(&[T], &[T], &[T], &mut [Result<R, Error>]) -> Result<(), BatchError>;

fn check<T: Float, R: Copy + core::fmt::Debug>(
    key: &str,
    scalar: Scalar<T, R>,
    batch: Batch<T, R>,
    bits: impl Fn(R) -> Vec<u64>,
    flatten: impl Fn(R) -> Vec<T>,
) {
    let rows: Vec<_> = common::cached_rows::<T>()
        .iter()
        .filter(|r| r.key == key)
        .collect();
    assert!(!rows.is_empty());
    for n in [0, 1, 63, 64, 65, 200] {
        let mut a = Vec::new();
        let mut b = Vec::new();
        let mut x = Vec::new();
        for row in rows.iter().cycle().take(n) {
            let c = &common::cases()[&row.case];
            a.push(T::from_f64(c.get::<f64>("a12")[0]));
            b.push(T::from_f64(c.get::<f64>("a21")[0]));
            x.push(T::from_f64(row.x[0]));
        }
        for bad in [None, Some(f64::NAN), Some(f64::INFINITY), Some(-1.0)] {
            let mut inputs = x.clone();
            if let (Some(v), Some(lane)) = (bad, inputs.get_mut(n / 2)) {
                *lane = T::from_f64(v);
            }
            let mut out = vec![Err(Error::NotConverged { steps: 17 }); n];
            batch(&a, &b, &inputs, &mut out).unwrap();
            for (((&av, &bv), &xv), got) in a.iter().zip(&b).zip(&inputs).zip(out) {
                match (scalar(av, bv, xv), got) {
                    (Ok(want), Ok(actual)) => assert_eq!(bits(want), bits(actual)),
                    (want, actual) => assert_eq!(want.err(), actual.err()),
                }
            }
        }
    }
    // Given each mismatched slice, when called, then no output is written.
    for lengths in [
        [1, 2, 2, 2],
        [2, 1, 2, 2],
        [2, 2, 1, 2],
        [2, 2, 2, 1],
        [2, 2, 2, 3],
    ] {
        let [na, nb, nx, no] = lengths;
        let a = vec![T::from_f64(1.0); na];
        let b = vec![T::from_f64(1.0); nb];
        let x = vec![T::from_f64(0.5); nx];
        let sentinel = Error::NotConverged { steps: 17 };
        let mut out = vec![Err(sentinel); no];
        let (name, actual) = if nb != na {
            ("a21", nb)
        } else if nx != na {
            ("x1", nx)
        } else {
            ("out", no)
        };
        assert_eq!(
            batch(&a, &b, &x, &mut out),
            Err(BatchError {
                name,
                expected: na,
                actual
            })
        );
        assert!(out.iter().all(|v| v.as_ref().err() == Some(&sentinel)));
    }
    // Batch fixture replay retains the existing independent O/S validation.
    assert!(
        common::replay::<T, _>(key, |c, _, x| {
            let a = common::conv::<T>(&c.get("a12"));
            let b = common::conv::<T>(&c.get("a21"));
            let mut out = [Err(Error::NotConverged { steps: 17 })];
            batch(&a, &b, x, &mut out).unwrap();
            out[0].map(&flatten)
        })
        .counts()
        .0 > 0
    );
}

macro_rules! precision {
    ($test:ident, $t:ty, $bits:expr) => {
        #[test]
        fn $test() {
            let pair = |v: [$t; 2]| v.into_iter().map(|x| ($bits)(x)).collect();
            let one = |v: $t| vec![($bits)(v)];
            check(
                "margules_ln_gamma",
                margules_ln_gamma::<$t>,
                margules_ln_gamma_batch::<$t>,
                pair,
                |v| v.to_vec(),
            );
            check(
                "van_laar_ln_gamma",
                van_laar_ln_gamma::<$t>,
                van_laar_ln_gamma_batch::<$t>,
                pair,
                |v| v.to_vec(),
            );
            check(
                "margules_gibbs_excess",
                margules_gibbs_excess::<$t>,
                margules_gibbs_excess_batch::<$t>,
                one,
                |v| vec![v],
            );
            check(
                "van_laar_gibbs_excess",
                van_laar_gibbs_excess::<$t>,
                van_laar_gibbs_excess_batch::<$t>,
                one,
                |v| vec![v],
            );
            #[cfg(not(feature = "simd"))]
            assert_eq!(batch_kernel(), "scalar");
        }
    };
}
precision!(f64_bits_errors_and_lengths, f64, |v: f64| v.to_bits());
precision!(f32_bits_errors_and_lengths, f32, |v: f32| u64::from(
    v.to_bits()
));

#[cfg(feature = "simd")]
mod simd {
    use super::*;
    use std::sync::Mutex;
    static HOOK: Mutex<()> = Mutex::new(());

    // Given the feature, when the kernel is forced scalar or not, then the cases pass and the name follows.
    #[test]
    fn both_kernels_equal_bits() {
        let _guard = HOOK.lock().unwrap();
        #[cfg(target_arch = "aarch64")]
        let fast = "neon";
        #[cfg(not(target_arch = "aarch64"))]
        let fast = if cfg!(target_arch = "x86_64") && std::is_x86_feature_detected!("avx2") {
            "avx2"
        } else {
            "scalar"
        };
        force_scalar_kernel(false);
        assert_eq!(batch_kernel(), fast);
        f64_bits_errors_and_lengths();
        f32_bits_errors_and_lengths();
        force_scalar_kernel(true);
        assert_eq!(batch_kernel(), "scalar");
        f64_bits_errors_and_lengths();
        f32_bits_errors_and_lengths();
        force_scalar_kernel(false);
    }
}
