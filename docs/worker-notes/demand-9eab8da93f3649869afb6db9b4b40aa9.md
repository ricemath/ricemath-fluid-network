I will inspect the retained ARM64 SIMD implementation and gate configuration.
I will reproduce the reported batch and gate failures with focused checks.
I will fix the cause within this task's scope and preserve scalar bit equality.
I will run the declared gate and record any validation limits.
The gate prerequisite tests pass. Batch tests still assume ARM64 uses scalar dispatch; I am reproducing this under QEMU before correcting that assertion.
