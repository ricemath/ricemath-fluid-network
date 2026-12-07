//! C caller regressions for error details, Manning selection and pipe open flags.
use core::{ffi::CStr, ptr};
use ricemath_fluid_network::{self as fluid, Error};
use ricemath_fluid_network_capi::{self as capi, RmFluidnetworkErrorDetail as Detail};

fn assert_kind(code: i32, kind: i32, name: &str) {
    assert_eq!(code & 255, kind);
    assert_eq!(capi::rm_fluidnetwork_error_kind(code), kind);
    // SAFETY: the export returns a static, nul-terminated kind name.
    let actual = unsafe { CStr::from_ptr(capi::rm_fluidnetwork_error_kind_name(code)) };
    assert_eq!(actual.to_bytes(), name.as_bytes());
}

fn assert_text<const N: usize>(actual: [core::ffi::c_char; N], expected: &str) {
    let bytes = actual.map(|byte| byte.to_ne_bytes()[0]);
    assert_eq!(bytes.last(), Some(&0));
    assert_eq!(
        bytes.split(|byte| *byte == 0).next(),
        Some(expected.as_bytes())
    );
}

#[test]
fn every_kind_name_keeps_its_numeric_kind_with_position_bits() {
    for (kind, name) in [
        (0, "ok"),
        (1, "invalid_input"),
        (2, "singular"),
        (3, "no_convergence"),
        (4, "no_value"),
        (5, "parse"),
        (6, "null_pointer"),
        (7, "panic"),
        (8, "unknown"),
    ] {
        assert_kind(kind, kind, name);
        assert_kind(768 + kind, kind, name);
    }
}

macro_rules! boundary_tests {
    ($no_value:ident, $pipe:ident, $t:ty, $gain:ident, $loss:ident) => {
        #[test]
        fn $no_value() {
            // Given a finite curve whose slope is not finite exactly at zero flow.
            let curve: [$t; 3] = [1.0, 1.0, 0.5];
            let expected = fluid::pump_gain(curve, 1.0, 0.0);
            assert!(matches!(expected, Err(Error::NoValue { .. })));
            let mut out: [$t; 2] = [17.0, -19.0];
            let before = out.map(<$t>::to_bits);
            let mut detail = Detail::default();
            // When the C caller requests gain at that boundary.
            let code =
                // SAFETY: curve and outputs point to live, aligned, disjoint objects.
                unsafe { capi::$gain(&raw const curve, 1.0, 0.0, &raw mut out, &raw mut detail) };
            // Then the exact core reason survives, with no numeric fields or output writes.
            assert_eq!(code, 4);
            assert_kind(code, 4, "no_value");
            assert_eq!(detail.code, code);
            assert_eq!(detail.set, 0);
            assert_eq!(out.map(<$t>::to_bits), before);
            if let Err(Error::NoValue { reason }) = expected {
                assert_text(detail.reason, reason);
            }
            assert_eq!(
                detail,
                Detail {
                    code,
                    reason: detail.reason,
                    ..Detail::default()
                }
            );
        }

        #[test]
        fn $pipe() {
            let mut core: fluid::Pipe<$t> = fluid::Pipe {
                start: 0,
                end: 1,
                length: 11.0,
                diameter: 0.4,
                roughness: 0.02,
                minor_loss: 0.0,
                open: true,
            };
            let law: capi::RmLaw<$t> = capi::RmLaw {
                kind: 2,
                viscosity: 0.0,
            };
            let mut pipe = capi::RmPipe::from(core);
            for open in [0, 1] {
                // Given either valid open flag and the Manning law code.
                pipe.open = open;
                core.open = open == 1;
                for flow in [-0.03, 0.0, 0.03] {
                    let expected = fluid::pipe_loss(fluid::Law::ChezyManning, &core, flow);
                    let mut out: [$t; 2] = [17.0; 2];
                    let mut detail = Detail {
                        code: 99,
                        set: 31,
                        ..Detail::default()
                    };
                    // SAFETY: pipe and output objects are live, aligned and disjoint.
                    let code = unsafe {
                        capi::$loss(law, &raw const pipe, flow, &raw mut out, &raw mut detail)
                    };
                    // Then both output bits match core, including at zero flow.
                    assert_eq!(code, 0);
                    assert_eq!(
                        expected.map(|pair| pair.map(<$t>::to_bits)),
                        Ok(out.map(<$t>::to_bits))
                    );
                    assert_eq!(detail, Detail::default());
                }
            }
            for open in [-1, 2] {
                // Given a flag outside the two valid boundary values.
                pipe.open = open;
                let mut out: [$t; 2] = [17.0; 2];
                let before = out.map(<$t>::to_bits);
                let mut detail = Detail::default();
                // SAFETY: pipe and output objects are live, aligned and disjoint.
                let code = unsafe {
                    capi::$loss(law, &raw const pipe, 0.03, &raw mut out, &raw mut detail)
                };
                // Then the positioned pipe error leaves the output unchanged.
                assert_eq!(code, 513);
                assert_kind(code, 1, "invalid_input");
                assert_text(detail.field, "pipe");
                assert_text(detail.reason, "open must be 0 or 1");
                assert_eq!(
                    detail,
                    Detail {
                        code,
                        field: detail.field,
                        reason: detail.reason,
                        ..Detail::default()
                    }
                );
                assert_eq!(out.map(<$t>::to_bits), before);
            }
            let mut out: [$t; 2] = [17.0; 2];
            let mut detail = Detail::default();
            // SAFETY: null pipe is rejected before access; outputs are live and disjoint.
            let code = unsafe { capi::$loss(law, ptr::null(), 0.0, &raw mut out, &raw mut detail) };
            assert_eq!(code, 518);
            assert_kind(code, 6, "null_pointer");
            assert_eq!(
                out.map(<$t>::to_bits),
                [<$t>::from(17_u8); 2].map(<$t>::to_bits)
            );
            assert_text(detail.field, "pipe");
            assert_text(detail.reason, "the pointer is null");
            assert_eq!(
                detail,
                Detail {
                    code,
                    field: detail.field,
                    reason: detail.reason,
                    ..Detail::default()
                }
            );
        }
    };
}

boundary_tests!(
    no_value_reason_f64,
    manning_and_open_boundaries_f64,
    f64,
    rm_fluidnetwork_pump_gain,
    rm_fluidnetwork_pipe_loss
);
boundary_tests!(
    no_value_reason_f32,
    manning_and_open_boundaries_f32,
    f32,
    rm_fluidnetwork_pump_gain_f32,
    rm_fluidnetwork_pipe_loss_f32
);

#[test]
fn invalid_law_preserves_outputs_and_reports_first_argument() {
    // Given an unknown law code and an otherwise valid pipe.
    let pipe = capi::RmPipe {
        start: 0,
        end: 1,
        length: 11.0,
        diameter: 0.4,
        roughness: 0.02,
        minor_loss: 0.0,
        open: 1,
    };
    for kind in [-1, 3] {
        let law = capi::RmLaw {
            kind,
            viscosity: 0.0,
        };
        let mut out = [17.0_f64, -19.0];
        let before = out.map(f64::to_bits);
        let mut detail = Detail::default();
        // When called through the exported C function.
        // SAFETY: pipe, outputs and detail are live, aligned and disjoint.
        let code = unsafe {
            capi::rm_fluidnetwork_pipe_loss(
                law,
                &raw const pipe,
                0.0,
                &raw mut out,
                &raw mut detail,
            )
        };
        // Then the positioned law error leaves output bits unchanged.
        assert_eq!(code, 257);
        assert_kind(code, 1, "invalid_input");
        assert_text(detail.field, "law");
        assert_text(detail.reason, "unknown law code");
        assert_eq!(
            detail,
            Detail {
                code,
                field: detail.field,
                reason: detail.reason,
                ..Detail::default()
            }
        );
        assert_eq!(out.map(f64::to_bits), before);
    }
}

fn fields_zero_except(detail: &Detail, set: u32) {
    let (expected, found, index) = (detail.expected, detail.found, detail.index);
    assert_eq!(detail.set, set);
    assert_eq!(expected, 0);
    assert_eq!(detail.expected_value.to_bits(), 0);
    assert_eq!(detail.found_value.to_bits(), 0);
    if set & 2 == 0 {
        assert_eq!(found, 0);
    }
    if set & 4 == 0 {
        assert_eq!(index, 0);
    }
}

#[test]
fn singular_reports_the_junction_index_and_keeps_inputs() {
    // Given a 1 x 1 matrix with a zero pivot.
    let (mut a, mut b) = ([0.0_f64], [1.0_f64]);
    let mut scratch = [0_u8; 256];
    let slice = capi::RmSlice {
        data: scratch.as_mut_ptr(),
        len: scratch.len(),
    };
    let mut detail = Detail::default();
    // When the C function factorises it.
    // SAFETY: all buffers are live, aligned and disjoint.
    let code = unsafe {
        capi::rm_fluidnetwork_ldlt_solve(
            a.as_mut_ptr(),
            1,
            b.as_mut_ptr(),
            1,
            slice,
            &raw mut detail,
        )
    };
    // Then Singular is reported with the junction index and a and b are unchanged.
    let want = fluid::linalg::ldlt_solve(&mut [0.0_f64], &mut [1.0_f64]);
    let Err(Error::Singular { junction }) = want else {
        panic!("core did not fail: {want:?}")
    };
    assert_eq!(code, 2);
    assert_kind(code, 2, "singular");
    assert_eq!(detail.code, code);
    assert_eq!(detail.index, u64::try_from(junction).unwrap_or(u64::MAX));
    assert_text(detail.field, "junction");
    fields_zero_except(&detail, 4);
    assert_eq!((a[0].to_bits(), b[0].to_bits()), (0, 1.0_f64.to_bits()));
}

#[test]
fn parse_reports_the_line_and_leaves_counts_unchanged() {
    // Given text with an unterminated section header.
    let text = b"[JUNCTIONS]\n[PIPES\n";
    let Err(Error::Parse { line, reason }) =
        fluid::inp_counts(core::str::from_utf8(text).unwrap_or(""))
    else {
        panic!("core accepted the text")
    };
    let mut counts = capi::RmInpCounts {
        junctions: 7,
        reservoirs: 8,
        tanks: 9,
        pipes: 10,
    };
    let mut detail = Detail::default();
    // When the C function counts it.
    // SAFETY: text, counts and detail are live, aligned and disjoint.
    let code = unsafe {
        capi::rm_fluidnetwork_inp_counts(
            text.as_ptr(),
            text.len(),
            &raw mut counts,
            &raw mut detail,
        )
    };
    // Then Parse carries the core line and reason, and counts are untouched.
    assert_eq!(code, 5);
    assert_kind(code, 5, "parse");
    assert_eq!(detail.index, u64::try_from(line).unwrap_or(u64::MAX));
    assert_text(detail.field, "line");
    assert_text(detail.reason, reason);
    fields_zero_except(&detail, 4);
    assert_eq!(
        (
            counts.junctions,
            counts.reservoirs,
            counts.tanks,
            counts.pipes
        ),
        (7, 8, 9, 10)
    );
}

#[test]
fn no_convergence_detail_carries_the_iteration_count() {
    // Given the core NoConvergence error, built directly: no cheap reachable C call exists here.
    let fault = capi::fault_of(&Error::NoConvergence { iterations: 30 }, &[&["q"]]);
    // When its detail is built.
    let detail = fault.detail();
    // Then the found count is the iteration number and no other number is set.
    assert_eq!(detail.code, 3);
    assert_kind(detail.code, 3, "no_convergence");
    assert_eq!(detail.found, 30);
    assert_text(detail.field, "iterations");
    assert_text(detail.reason, "iteration did not converge");
    fields_zero_except(&detail, 2);
}

#[test]
fn successful_calls_zero_the_whole_detail_and_null_detail_is_allowed() {
    // Given a detail filled with junk and a valid call.
    let mut detail = Detail {
        code: 99,
        set: 31,
        expected: 5,
        found: 6,
        index: 7,
        expected_value: 1.5,
        found_value: 2.5,
        field: [65; 32],
        reason: [66; 128],
    };
    let mut out = 0.0_f64;
    // When the call succeeds.
    // SAFETY: output and detail are live, aligned and disjoint.
    let code =
        unsafe { capi::rm_fluidnetwork_reynolds(1.0, 1.0, 1.0, &raw mut out, &raw mut detail) };
    // Then every detail field is zero.
    assert_eq!(code, 0);
    assert_eq!(detail, Detail::default());
    // And a failing call with a null detail still returns the code and leaves the output.
    out = 3.0;
    // SAFETY: output is live; detail is null by contract.
    let code = unsafe {
        capi::rm_fluidnetwork_reynolds(f64::NAN, 1.0, 1.0, &raw mut out, ptr::null_mut())
    };
    assert_eq!(code, 257);
    assert_eq!(out.to_bits(), 3.0_f64.to_bits());
}
