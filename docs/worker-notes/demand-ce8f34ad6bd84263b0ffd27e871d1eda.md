Plan: feature simd; src/simd/x86_64.rs computes lane arithmetic with AVX2 (no FMA); kernel.rs checks inputs and results per lane in scalar and falls back to the scalar fn for invalid lanes.
lib.rs: forbid(unsafe_code) only without simd; check_lints.py regex relaxed to match.
