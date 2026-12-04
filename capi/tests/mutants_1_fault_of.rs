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
            let core: fluid::Pipe<$t> = fluid::Pipe {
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
                for flow in [-0.03, 0.0, 0.03] {
                    let expected = fluid::pipe_loss(
                        fluid::Law::ChezyManning,
                        &fluid::Pipe { open: open == 1, ..core },
                        flow,
                    );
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
