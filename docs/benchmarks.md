# Benchmarks of the batch functions

This document shows the cost of each batch function. The unit is ns per element. A lower value is better.

- Processor family: Intel Xeon E5 v4 (Broadwell-EP), AVX2, no AVX-512.
- Compiler: rustc 1.100.1 (2026-11-25), release profile.
- SIMD kernel in this run: `avx2`.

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

| Function | Elements | Scalar loop (ns/element) | Batch, scalar kernel (ns/element) | Batch, SIMD kernel (ns/element) |
|---|---|---|---|---|
| margules_ln_gamma | 64 | 14.38 | 28.14 | 33.74 |
| margules_gibbs_excess | 64 | 12.54 | 25.67 | 21.95 |
| van_laar_ln_gamma | 64 | 18.71 | 35.16 | 38.49 |
| van_laar_gibbs_excess | 64 | 16.77 | 35.72 | 28.76 |
| margules_ln_gamma | 1000 | 14.34 | 28.08 | 41.67 |
| margules_gibbs_excess | 1000 | 12.27 | 25.69 | 22.31 |
| van_laar_ln_gamma | 1000 | 18.56 | 35.89 | 37.25 |
| van_laar_gibbs_excess | 1000 | 16.61 | 34.41 | 28.04 |
| margules_ln_gamma | 100000 | 16.19 | 30.26 | 28.02 |
| margules_gibbs_excess | 100000 | 10.69 | 27.01 | 19.16 |
| van_laar_ln_gamma | 100000 | 17.05 | 36.71 | 43.62 |
| van_laar_gibbs_excess | 100000 | 21.40 | 37.97 | 32.44 |

## Reading the results

The gain is smaller than expected. The reasons:

- The SIMD kernel must give the same bits as the scalar function. It uses no fused multiply-add and no reordered sum.
- The batch path stores a `Result` for each element and checks each input. This costs time.
- The SIMD kernel is faster than the scalar kernel for the two Gibbs functions (about 15 to 30 percent).
- For `margules_ln_gamma` and `van_laar_ln_gamma` the SIMD kernel is not faster than the scalar kernel at most sizes.
- In this run the batch functions are slower than a plain loop over the scalar function. The batch API gives the same bits and the same errors, not more speed.

Timings change from run to run. Repeat the command on your own processor.

## Single calls (plain scalar functions)

This part shows the cost of one call of the 3 most used scalar functions. It is the base to compare against when a caller adds an uncertainty to the inputs. The plain call must not become slower.

Method: `cargo bench --bench plain_calls`. Each function runs 2 000 000 calls in a loop, and the first input changes a little in each call. The value is the median of five timings, in ns per call. Release profile, same processor family and compiler as above, no extra dependency. The numbers are of the head before any uncertainty feature.

- margules_ln_gamma: 17.14 ns per call
- margules_gibbs_excess: 7.13 ns per call
- van_laar_ln_gamma: 12.62 ns per call
