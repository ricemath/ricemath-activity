# Methods: batch.rs

## batch_kernel

Returns the name of the kernel that the batch functions use: the text `scalar` when the crate is built without the feature `simd`; with the feature, the name that the SIMD module reports. It is a definition: no calculation, no branch at run time.

## force_scalar_kernel

Only with the feature `simd`. Stores the flag `on` in an atomic value of the SIMD module; when it is set the batch functions use the scalar kernel. No calculation and no error.
