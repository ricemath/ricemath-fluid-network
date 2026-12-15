I will inspect the retained ARM64 SIMD implementation and gate configuration.
I will reproduce the reported batch and gate failures with focused checks.
I will fix the cause within this task's scope and preserve scalar bit equality.
I will run the declared gate and record any validation limits.
The gate prerequisite tests pass. Batch tests still assume ARM64 uses scalar dispatch; I am reproducing this under QEMU before correcting that assertion.
QEMU reproduced all four failures at the kernel-name assertion. I corrected the ARM64 expectation and kernel-name docs, and added gate-section regression tests for missing tools and propagated failures.
All six gate-section tests pass, including single-skip and failure propagation cases. Rust formatting passes; the full gate and corrected QEMU batch run are still compiling.
