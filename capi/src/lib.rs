//! Stateless C boundary for fluid network hydraulics.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_fluid_network::Error;

#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic_handler(_: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// Successful call.
pub const RM_FLUIDNETWORK_OK: i32 = 0;
/// Core `InvalidInput` error.
pub const RM_FLUIDNETWORK_INVALID_INPUT: i32 = 1;
/// Core `Singular` error.
pub const RM_FLUIDNETWORK_SINGULAR: i32 = 2;
/// Core `NoConvergence` error.
pub const RM_FLUIDNETWORK_NO_CONVERGENCE: i32 = 3;
/// Core `NoValue` error.
pub const RM_FLUIDNETWORK_NO_VALUE: i32 = 4;
/// Core `Parse` error.
pub const RM_FLUIDNETWORK_PARSE: i32 = 5;
/// Required pointer is null.
pub const RM_FLUIDNETWORK_NULL_POINTER: i32 = 6;
/// Internal panic caught at the C boundary.
pub const RM_FLUIDNETWORK_PANIC: i32 = 7;
/// Unrecognized core error.
pub const RM_FLUIDNETWORK_UNKNOWN_ERROR: i32 = 8;
/// The expected count is set.
pub const RM_FLUIDNETWORK_DETAIL_EXPECTED: u32 = 1;
/// The found count is set.
pub const RM_FLUIDNETWORK_DETAIL_FOUND: u32 = 2;
/// The index is set.
pub const RM_FLUIDNETWORK_DETAIL_INDEX: u32 = 4;
/// The expected numeric value is set.
pub const RM_FLUIDNETWORK_DETAIL_EXPECTED_VALUE: u32 = 8;
/// The found numeric value is set.
pub const RM_FLUIDNETWORK_DETAIL_FOUND_VALUE: u32 = 16;

/// Caller-owned error information; unused fields are zero.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmFluidnetworkErrorDetail {
    /// Full return code.
    pub code: i32,
    /// Bit mask of populated numeric fields.
    pub set: u32,
    /// Expected count, when available.
    pub expected: u64,
    /// Found count (iterations for nonconvergence).
    pub found: u64,
    /// Junction index or one-based parse line.
    pub index: u64,
    /// Expected numeric value, when available.
    pub expected_value: f64,
    /// Found numeric value, when available.
    pub found_value: f64,
    /// Null-terminated UTF-8 core field name.
    pub field: [c_char; 32],
    /// Null-terminated UTF-8 reason.
    pub reason: [c_char; 128],
}

impl Default for RmFluidnetworkErrorDetail {
    fn default() -> Self {
        Self {
            code: 0,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        }
    }
}

/// Stateless error prepared for a caller-owned detail record.
#[derive(Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: (&'static str, u32, u64),
}

fn positioned(kind: i32, position: Option<usize>) -> i32 {
    position
        .and_then(|p| i32::try_from(p).ok())
        .and_then(|p| p.checked_add(1))
        .and_then(|p| p.checked_mul(256))
        .and_then(|p| p.checked_add(kind))
        .unwrap_or(kind)
}

/// Encodes the error kind and the matching zero-based C parameter position.
#[must_use]
pub fn error_code(e: &Error, params: &[&[&str]]) -> i32 {
    let (kind, name) = match e {
        Error::InvalidInput { name, .. } => (RM_FLUIDNETWORK_INVALID_INPUT, Some(*name)),
        Error::Singular { .. } => (RM_FLUIDNETWORK_SINGULAR, None),
        Error::NoConvergence { .. } => (RM_FLUIDNETWORK_NO_CONVERGENCE, None),
        Error::NoValue { .. } => (RM_FLUIDNETWORK_NO_VALUE, None),
        Error::Parse { .. } => (RM_FLUIDNETWORK_PARSE, None),
        _ => (RM_FLUIDNETWORK_UNKNOWN_ERROR, None),
    };
    positioned(
        kind,
        name.and_then(|n| params.iter().position(|p| p.contains(&n))),
    )
}

/// Prepares core error information without storing state or allocating.
#[must_use]
pub fn fault_of(e: &Error, params: &[&[&str]]) -> Fault {
    let (field, reason, set, number) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason, 0, 0),
        Error::Singular { junction } => (
            "junction",
            "junction has no path to a fixed-head node",
            RM_FLUIDNETWORK_DETAIL_INDEX,
            *junction,
        ),
        Error::NoConvergence { iterations } => (
            "iterations",
            "iteration did not converge",
            RM_FLUIDNETWORK_DETAIL_FOUND,
            *iterations,
        ),
        Error::NoValue { reason } => ("", *reason, 0, 0),
        Error::Parse { line, reason } => ("line", *reason, RM_FLUIDNETWORK_DETAIL_INDEX, *line),
        _ => ("", "unknown error", 0, 0),
    };
    Fault {
        code: error_code(e, params),
        field,
        reason: (reason, set, u64::try_from(number).unwrap_or(u64::MAX)),
    }
}

fn text<const N: usize>(value: &str) -> [c_char; N] {
    let mut output = [0; N];
    let limit = N.saturating_sub(1);
    let mut end = value.len().min(limit);
    while !value.is_char_boundary(end) {
        end -= 1;
    }
    for (dst, src) in output.iter_mut().zip(value.bytes().take(end)) {
        *dst = c_char::from_ne_bytes([src]);
    }
    output
}

impl Fault {
    /// Produces the complete detail record, with UTF-8 texts truncated before the terminator.
    #[must_use]
    pub fn detail(&self) -> RmFluidnetworkErrorDetail {
        RmFluidnetworkErrorDetail {
            code: self.code,
            set: self.reason.1,
            found: if self.reason.1 == RM_FLUIDNETWORK_DETAIL_FOUND {
                self.reason.2
            } else {
                0
            },
            index: if self.reason.1 == RM_FLUIDNETWORK_DETAIL_INDEX {
                self.reason.2
            } else {
                0
            },
            field: text(self.field),
            reason: text(self.reason.0),
            ..RmFluidnetworkErrorDetail::default()
        }
    }
}

fn run<T>(
    nulls: &[(&'static str, bool)],
    params: &[&[&str]],
    call: impl FnOnce() -> Result<T, Error>,
) -> Result<T, Fault> {
    if let Some((position, (name, _))) = nulls.iter().enumerate().find(|(_, (_, null))| *null) {
        return Err(Fault {
            code: positioned(RM_FLUIDNETWORK_NULL_POINTER, Some(position)),
            field: name,
            reason: ("the pointer is null", 0, 0),
        });
    }
    #[cfg(feature = "std")]
    let result =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)).map_err(|_| Fault {
            code: RM_FLUIDNETWORK_PANIC,
            field: "",
            reason: ("the library had an internal error", 0, 0),
        })?;
    #[cfg(not(feature = "std"))]
    let result = call();
    result.map_err(|e| fault_of(&e, params))
}

unsafe fn put<T>(result: Result<T, Fault>, out: *mut T) -> Result<(), Fault> {
    let value = result?;
    // SAFETY: the export checked null; the caller provides aligned writable output storage.
    unsafe { out.write(value) };
    Ok(())
}

unsafe fn finish(result: Result<(), Fault>, detail: *mut RmFluidnetworkErrorDetail) -> i32 {
    let value = result.map_or_else(
        |fault| fault.detail(),
        |()| RmFluidnetworkErrorDetail::default(),
    );
    if !detail.is_null() {
        // SAFETY: the caller provides aligned writable storage disjoint from all other arguments.
        unsafe { detail.write(value) };
    }
    value.code
}

macro_rules! abi {
    (scalar, $t:ty) => { $t };
    (out2, $t:ty) => { *mut [$t; 2] };
    (put, scalar, $result:ident, $p:ident) => { $result };
    (put, out2, $result:ident, $p:ident) => {{
        // SAFETY: run checked null; the caller guarantees valid output storage.
        unsafe { put($result, $p) }
    }};
}
#[rustfmt::skip]
macro_rules! null {
    (scalar, $value:ident) => { false };
    (out2, $value:ident) => { $value.is_null() };
}
#[rustfmt::skip]
macro_rules! names {
    ($kind:ident, $value:ident) => { &[stringify!($value)] };
}
macro_rules! export {
    ($doc:literal, $f64:ident, $f32:ident, ($($p:ident: $kind:ident),*), $body:expr) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Non-null pointers must be aligned, valid for their full objects and disjoint.
        /// The output holds two consecutive values. The optional detail may be null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f64($($p: abi!($kind, f64),)* detail: *mut RmFluidnetworkErrorDetail) -> i32 {
            let result = run(&[$((stringify!($p), null!($kind, $p))),*], &[$(names!($kind, $p)),*], || $body);
            $(let result = abi!(put, $kind, result, $p);)*
            // SAFETY: the caller guarantees writable optional detail storage.
            unsafe { finish(result, detail) }
        }
        #[doc = $doc]
        ///
        /// # Safety
        /// Non-null pointers must be aligned, valid for their full objects and disjoint.
        /// The output holds two consecutive values. The optional detail may be null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f32($($p: abi!($kind, f32),)* detail: *mut RmFluidnetworkErrorDetail) -> i32 {
            let result = run(&[$((stringify!($p), null!($kind, $p))),*], &[$(names!($kind, $p)),*], || $body);
            $(let result = abi!(put, $kind, result, $p);)*
            // SAFETY: the caller guarantees writable optional detail storage.
            unsafe { finish(result, detail) }
        }
    };
}

/// Returns the low-byte error kind.
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidnetwork_error_kind(code: i32) -> i32 {
    code & 255
}
/// Returns a static null-terminated kind name.
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidnetwork_error_kind_name(code: i32) -> *const c_char {
    match rm_fluidnetwork_error_kind(code) {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"singular",
        3 => c"no_convergence",
        4 => c"no_value",
        5 => c"parse",
        6 => c"null_pointer",
        7 => c"panic",
        _ => c"unknown",
    }
    .as_ptr()
}
static VERSION: &str = concat!(env!("CARGO_PKG_VERSION"), "\0");
/// Returns the static null-terminated crate version.
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidnetwork_version() -> *const c_char {
    VERSION.as_ptr().cast()
}

export!("Emitter flow in m^3/s and derivative per m of pressure head.", rm_fluidnetwork_emitter_flow, rm_fluidnetwork_emitter_flow_f32, (coefficient: scalar, exponent: scalar, pressure: scalar, out: out2), ricemath_fluid_network::emitter_flow(coefficient, exponent, pressure));

#[cfg(test)]
mod tests {
    use super::*;
    use core::{
        mem::{offset_of, size_of},
        ptr,
    };

    #[rustfmt::skip]
    macro_rules! emitter_test {
        ($test:ident, $t:ty, $call:ident, $fixture:literal) => {
            #[test]
            fn $test() {
                let row = include_str!($fixture).lines().find(|line| line.starts_with("emitter_flow\t") && line.split('\t').nth(2) == Some("-")).unwrap();
                let mut args = row.split('\t').nth(1).unwrap().split(',').skip(1).map(|s| s.parse::<$t>().unwrap());
                let (c, e, p) = (args.next().unwrap(), args.next().unwrap(), args.next().unwrap());
                let expected = ricemath_fluid_network::emitter_flow(c, e, p).unwrap();
                let mut out = [99.0; 2];
                let mut detail = RmFluidnetworkErrorDetail::default();
                // SAFETY: outputs point to live, disjoint writable objects.
                assert_eq!(unsafe { $call(c, e, p, &raw mut out, &raw mut detail) }, 0);
                assert_eq!(out.map(<$t>::to_bits), expected.map(<$t>::to_bits));
                assert_eq!(detail, RmFluidnetworkErrorDetail::default());
                let sentinel = out;
                // SAFETY: outputs point to live, disjoint writable objects.
                let code = unsafe { $call(-1.0, e, p, &raw mut out, &raw mut detail) };
                assert_eq!(code, 257);
                assert_eq!(out.map(<$t>::to_bits), sentinel.map(<$t>::to_bits));
                assert_eq!(detail.code, 257);
                assert_eq!(detail.field, text("coefficient"));
                assert_eq!(detail.reason, text("must be finite and not less than 0"));
                // SAFETY: a null detail is permitted; out points to a live object.
                let code = unsafe { $call(-1.0, e, p, &raw mut out, ptr::null_mut()) };
                assert_eq!(code, 257);
                // SAFETY: null out is checked before the invalid input.
                let code = unsafe { $call(-1.0, e, p, ptr::null_mut(), &raw mut detail) };
                assert_eq!(code, 1030);
                assert_eq!(detail.field, text("out"));
                assert_eq!(detail.reason, text("the pointer is null"));
                // SAFETY: both null pointers are handled by the boundary.
                let code = unsafe { $call(c, e, p, ptr::null_mut(), ptr::null_mut()) };
                assert_eq!(code, 1030);
            }
        };
    }
    emitter_test!(
        emitter_f64,
        f64,
        rm_fluidnetwork_emitter_flow,
        "../../tests/fixtures/values.tsv"
    );
    emitter_test!(
        emitter_f32,
        f32,
        rm_fluidnetwork_emitter_flow_f32,
        "../../tests/fixtures/values_f32.tsv"
    );

    #[test]
    fn detail_layout() {
        type D = RmFluidnetworkErrorDetail;
        assert_eq!(size_of::<D>(), 208);
        assert_eq!(
            [
                offset_of!(D, code),
                offset_of!(D, set),
                offset_of!(D, expected),
                offset_of!(D, found),
                offset_of!(D, index),
                offset_of!(D, expected_value),
                offset_of!(D, found_value),
                offset_of!(D, field),
                offset_of!(D, reason)
            ],
            [0, 4, 8, 16, 24, 32, 40, 48, 80]
        );
    }
    #[test]
    fn codes_details_and_fixed_functions() {
        let invalid = Error::InvalidInput {
            name: "alias",
            reason: "bad",
        };
        assert_eq!(error_code(&invalid, &[&["x"], &["alias", "other"]]), 513);
        assert_eq!(error_code(&invalid, &[]), 1);
        let cases = [
            (Error::Singular { junction: 9 }, 2, 4, 9, 0),
            (Error::NoConvergence { iterations: 7 }, 3, 2, 0, 7),
            (Error::NoValue { reason: "overflow" }, 4, 0, 0, 0),
            (
                Error::Parse {
                    line: 12,
                    reason: "bad text",
                },
                5,
                4,
                12,
                0,
            ),
        ];
        for (error, code, set, index, found) in cases {
            let d = fault_of(&error, &[]).detail();
            assert_eq!((d.code, d.set, d.index, d.found), (code, set, index, found));
            assert_eq!(
                (
                    d.expected,
                    d.expected_value.to_bits(),
                    d.found_value.to_bits()
                ),
                (0, 0, 0)
            );
        }
        assert_eq!(rm_fluidnetwork_error_kind(1030), 6);
        assert_eq!(
            rm_fluidnetwork_error_kind_name(257),
            c"invalid_input".as_ptr()
        );
        assert_eq!(rm_fluidnetwork_error_kind_name(255), c"unknown".as_ptr());
        // SAFETY: the fixed function returns a static null-terminated string.
        let version = unsafe { core::ffi::CStr::from_ptr(rm_fluidnetwork_version()) };
        assert_eq!(
            version.to_bytes(),
            ricemath_fluid_network::VERSION.as_bytes()
        );
        let long = "abcdefghijklmnopqrstuvwxyzabcdéé";
        assert_eq!(
            text::<32>(long),
            text::<32>("abcdefghijklmnopqrstuvwxyzabcd")
        );
        assert_eq!(text::<0>(long), []);
    }
    #[cfg(feature = "std")]
    #[test]
    fn panic_and_first_null() {
        let d = run::<()>(&[], &[], || panic!("test panic"))
            .unwrap_err()
            .detail();
        assert_eq!(d.code, 7);
        assert_eq!(d.reason, text("the library had an internal error"));
        let d = run::<()>(&[("first", true), ("second", true)], &[], || {
            panic!("must not run")
        })
        .unwrap_err()
        .detail();
        assert_eq!((d.code, d.field), (262, text("first")));
    }
}
