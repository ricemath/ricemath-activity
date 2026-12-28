# Benchmarks of the batch functions

This document shows the cost of each batch function. The unit is ns per element. A lower value is better.

- Processor family: Intel Xeon E5 v4 (Broadwell-EP), AVX2, no AVX-512.
- Compiler: rustc 1.100.1 (2026-11-25), release profile.
- SIMD kernel in this run: `scalar` (no AVX2 kernel remains).

Three measurements are made for each function and size:

- Scalar loop: a loop that calls the scalar function.
- Batch, scalar kernel: the batch function with the scalar kernel forced on.
- Batch, SIMD kernel: the batch function with the SIMD kernel.

Command to repeat the measurements:

```sh
cargo bench --features simd --bench batch
```

The benchmark uses no extra dependency. Each value is the median of five timings.

## Results

The table is the run after this change (x86-64 with AVX2). The AVX2 kernels are removed, so the SIMD
column runs the scalar kernel there. The times before this change, in ns per element (scalar loop, batch
with scalar kernel, batch with AVX2 kernel):

- margules_ln_gamma, 64 elements: loop 14.38, scalar kernel 28.14, SIMD kernel 33.74
- margules_gibbs_excess, 64 elements: loop 12.54, scalar kernel 25.67, SIMD kernel 21.95
- van_laar_ln_gamma, 64 elements: loop 18.71, scalar kernel 35.16, SIMD kernel 38.49
- van_laar_gibbs_excess, 64 elements: loop 16.77, scalar kernel 35.72, SIMD kernel 28.76
- margules_ln_gamma, 1000 elements: loop 14.34, scalar kernel 28.08, SIMD kernel 41.67
- margules_gibbs_excess, 1000 elements: loop 12.27, scalar kernel 25.69, SIMD kernel 22.31
- van_laar_ln_gamma, 1000 elements: loop 18.56, scalar kernel 35.89, SIMD kernel 37.25
- van_laar_gibbs_excess, 1000 elements: loop 16.61, scalar kernel 34.41, SIMD kernel 28.04
- margules_ln_gamma, 100000 elements: loop 16.19, scalar kernel 30.26, SIMD kernel 28.02
- margules_gibbs_excess, 100000 elements: loop 10.69, scalar kernel 27.01, SIMD kernel 19.16
- van_laar_ln_gamma, 100000 elements: loop 17.05, scalar kernel 36.71, SIMD kernel 43.62
- van_laar_gibbs_excess, 100000 elements: loop 21.40, scalar kernel 37.97, SIMD kernel 32.44

| Function | Elements | Scalar loop (ns/element) | Batch, scalar kernel (ns/element) | Batch, SIMD kernel (ns/element) |
|---|---|---|---|---|
| margules_ln_gamma | 64 | 18.54 | 20.46 | 20.46 |
| margules_gibbs_excess | 64 | 13.67 | 17.46 | 17.18 |
| van_laar_ln_gamma | 64 | 18.81 | 22.61 | 22.70 |
| van_laar_gibbs_excess | 64 | 17.10 | 20.38 | 18.64 |
| margules_ln_gamma | 1000 | 13.62 | 17.09 | 17.75 |
| margules_gibbs_excess | 1000 | 12.65 | 14.71 | 14.97 |
| van_laar_ln_gamma | 1000 | 18.42 | 20.30 | 22.37 |
| van_laar_gibbs_excess | 1000 | 16.82 | 18.46 | 18.42 |
| margules_ln_gamma | 100000 | 15.18 | 18.74 | 18.46 |
| margules_gibbs_excess | 100000 | 14.17 | 17.70 | 17.51 |
| van_laar_ln_gamma | 100000 | 19.85 | 22.03 | 22.35 |
| van_laar_gibbs_excess | 100000 | 17.45 | 19.86 | 19.58 |

## Cause and decision

The cause was a mix of two faults. (1) Each batch call copied 64 results through a staging array, and the
AVX2 check ran for each group of four lanes. This made the scalar kernel about 2 times slower than the loop;
the staging array and the per-group check are removed, and the gap to the loop fell to about 1.1 to 1.3
times. (2) The arithmetic of one element is small (about 12 operations). The AVX2 kernel is called for each
group of four lanes, passes arrays through memory, and the result of each lane is a `Result`. This costs more
than the 4-lane arithmetic saves. After repair (1) the AVX2 kernel was still 25 to 70 percent slower than the
scalar kernel at 1000 elements (for example 25.7 against 18.1 ns for `margules_ln_gamma`), so no kernel keeps
an AVX2 path: all four batch functions use the scalar kernel on x86-64. The NEON kernels on ARM64 are not
measured here and stay as they were. The bits of each result are the same as the scalar function.

Timings change from run to run. Repeat the command on your own processor.

## Single calls (plain scalar functions)

This part shows the cost of one call of the 3 most used scalar functions. It is the base to compare against when a caller adds an uncertainty to the inputs. The plain call must not become slower.

Method: `cargo bench --bench plain_calls`. Each function runs 2 000 000 calls in a loop, and the first input changes a little in each call. The value is the median of five timings, in ns per call. Release profile, same processor family and compiler as above, no extra dependency. The numbers are of the head before any uncertainty feature.

- margules_ln_gamma: 17.14 ns per call
- margules_gibbs_excess: 7.13 ns per call
- van_laar_ln_gamma: 12.62 ns per call
