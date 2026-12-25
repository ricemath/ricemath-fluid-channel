# Methods: batch

## batch_kernel

Calculates: the name of the loop that the batch functions use on this machine.

Steps: with the `simd` feature, and when the run-time check `simd::available()` is true, the result is `"neon"` on aarch64 and `"avx2"` on other targets. In every other case the result is `"scalar"`. It takes no input and cannot fail.

Definition: the result names the code path; it does not change any number.
