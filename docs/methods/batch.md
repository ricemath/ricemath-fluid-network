# Methods: batch

## batch_kernel

Calculates nothing. It returns the name of the batch kernel that runs the lanes: `"scalar"` without the `simd` feature; with the feature, `"avx2"` on x86-64 with AVX2, `"neon"` on ARM64 and `"scalar"` otherwise. No equation. Steps: one compile-time and run-time feature test. No range, no error. Source: this is a definition of the crate.

The functions `reynolds_batch` and `minor_loss_batch` are bulk forms: each lane gives the bits of the plain function (`reynolds`, `minor_loss`), so they have the same-as entry and no section.
