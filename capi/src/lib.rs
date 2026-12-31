//! Stateless C boundary for fluid network hydraulics.
#![cfg_attr(not(feature = "std"), no_std)]
use core::ffi::c_char;
#[rustfmt::skip]
macro_rules! part_two_support { ($d:tt) => {
use core::{ffi::c_void, mem::{align_of, size_of}}; use ricemath_fluid_network::{self as fluid, Float};
#[rustfmt::skip]
macro_rules! mirror {
    ($d name:ident $d (<$d t:ident>)? { $d ($d field:ident: $d ty:ty),* }) => {
        #[doc = concat!("C representation of ", stringify!($d name), ". All pointers are caller-owned.")]
        #[repr(C)] #[derive(Clone, Copy, Debug)]
        pub struct $d name $d (<$d t>)? { $d (#[doc = stringify!($d field)] pub $d field: $d ty),* }
    };
}
mirror!(RmSlice<T> { data: *mut T, len: usize });
mirror!(RmJunction<T> { elevation: T, demand: T });
mirror!(RmFixedHead<T> { head: T });
mirror!(RmTank<T> { elevation: T, init_level: T, min_level: T, max_level: T, diameter: T });
mirror!(RmPipe<T> { start: usize, end: usize, length: T, diameter: T, roughness: T, minor_loss: T, open: i32 });
mirror!(RmOptions<T> { tolerance: T, max_iterations: usize });
mirror!(RmStats<T> { iterations: usize, change: T });
mirror!(RmInpCounts { junctions: usize, reservoirs: usize, tanks: usize, pipes: usize });
mirror!(RmInpOptions { units: i32, headloss: i32 });
mirror!(RmInpPump<T> { found: i32, id: RmText, node1: RmText, node2: RmText, curve: RmText, has_power: i32, power: T, speed: T });
mirror!(RmInpValve<T> { found: i32, id: RmText, node1: RmText, node2: RmText, diameter: T, kind: i32, setting: T, minor_loss: T });
mirror!(RmInpTimes<T> { duration: T, hydraulic_step: T, pattern_step: T });
/// Network arrays and byte scratch; scratch must fit core models and staged solve results.
/// For f32/f64, reserve `128 * (junctions.len + fixed.len + pipes.len + 1)` bytes.
/// This includes model conversion, alignment padding and staged solve outputs.
#[repr(C)] #[derive(Clone, Copy, Debug)]
#[rustfmt::skip]
pub struct RmNetwork<T> {
    /// Junctions.
    pub junctions: RmSlice<RmJunction<T>>,
    /// Fixed heads.
    pub fixed: RmSlice<RmFixedHead<T>>,
    /// Pipes.
    pub pipes: RmSlice<RmPipe<T>>,
    /// Disjoint caller-owned byte scratch, aligned internally by the binding.
    pub scratch: RmSlice<u8>,
}
mirror!(RmText { data: *const u8, len: usize });
/// Output arrays and scratch for parsing. IDs borrow the input text.
/// Reserve `128 * (junctions.len + reservoirs.len + tanks.len + pipes.len + 1)` bytes
/// for f32/f64. Outputs change only on success.
#[repr(C)] #[derive(Clone, Copy, Debug)]
#[rustfmt::skip]
pub struct RmInpTables<T> {
    /// Junction IDs.
    pub junction_ids: RmSlice<RmText>,
    /// Junctions.
    pub junctions: RmSlice<RmJunction<T>>,
    /// Reservoir IDs.
    pub reservoir_ids: RmSlice<RmText>,
    /// Reservoirs.
    pub reservoirs: RmSlice<RmFixedHead<T>>,
    /// Tank IDs.
    pub tank_ids: RmSlice<RmText>,
    /// Tanks.
    pub tanks: RmSlice<RmTank<T>>,
    /// Pipe IDs.
    pub pipe_ids: RmSlice<RmText>,
    /// Pipes.
    pub pipes: RmSlice<RmPipe<T>>,
    /// Disjoint byte scratch.
    pub scratch: RmSlice<u8>,
}
#[rustfmt::skip]
macro_rules! conversion {
    ($d c:ident, $d r:ident $d (<$d t:ident>)?; $d ($d field:ident),+) => {
        impl $d (<$d t: Copy>)? From<fluid::$d r $d (<$d t>)?> for $d c $d (<$d t>)? {
            fn from(v: fluid::$d r $d (<$d t>)?) -> Self { Self { $d ($d field: v.$d field),+ } }
        }
    };
}
conversion!(RmJunction, Junction<T>; elevation, demand);
conversion!(RmFixedHead, FixedHead<T>; head);
conversion!(RmTank, Tank<T>; elevation, init_level, min_level, max_level, diameter);
conversion!(RmStats, Stats<T>; iterations, change);
conversion!(RmInpCounts, InpCounts; junctions, reservoirs, tanks, pipes);
impl<T: Copy> From<fluid::Pipe<T>> for RmPipe<T> {
    #[rustfmt::skip]
    fn from(v: fluid::Pipe<T>) -> Self { Self { start: v.start, end: v.end, length: v.length, diameter: v.diameter, roughness: v.roughness, minor_loss: v.minor_loss, open: i32::from(v.open) } }
}
impl From<fluid::InpOptions> for RmInpOptions {
    fn from(v: fluid::InpOptions) -> Self {
        Self { units: unit_codes().iter().position(|u| *u == v.units).and_then(|i| i32::try_from(i).ok()).unwrap_or(0),
            headloss: match v.headloss { fluid::HeadlossFormula::HazenWilliams => 0, fluid::HeadlossFormula::DarcyWeisbach => 1, fluid::HeadlossFormula::ChezyManning => 2 } }
    }
}
fn input_error(name: &'static str, reason: &'static str) -> Error { Error::InvalidInput { name, reason } }
fn unit_codes() -> [fluid::FlowUnits; 10] {
    use fluid::FlowUnits::{Cfs, Gpm, Mgd, Imgd, Afd, Lps, Lpm, Mld, Cmh, Cmd};
    [Cfs, Gpm, Mgd, Imgd, Afd, Lps, Lpm, Mld, Cmh, Cmd]
}
fn unit(code: i32) -> Result<fluid::FlowUnits, Error> {
    usize::try_from(code).ok().and_then(|i| unit_codes().get(i).copied()).ok_or(input_error("units", "unknown flow unit code"))
}
unsafe fn slice<'a, T>(data: *const T, len: usize) -> Result<&'a [T], Error> {
    if len > isize::MAX.unsigned_abs() / size_of::<T>().max(1) { return Err(input_error("length", "slice is too large")); }
    // SAFETY: exports check null; caller guarantees aligned initialized storage for len elements.
    Ok(unsafe { core::slice::from_raw_parts(data, len) })
}
unsafe fn mutable<'a, T>(data: *mut T, len: usize) -> Result<&'a mut [T], Error> {
    if len > isize::MAX.unsigned_abs() / size_of::<T>().max(1) { return Err(input_error("length", "slice is too large")); }
    // SAFETY: exports check null; caller guarantees exclusive aligned storage for len elements.
    Ok(unsafe { core::slice::from_raw_parts_mut(data, len) })
}
struct Arena<'a> { rest: &'a mut [u8] }
impl<'a> Arena<'a> {
    fn take<T: Copy>(&mut self, len: usize, value: T) -> Result<&'a mut [T], Error> {
        let padding = self.rest.as_ptr().align_offset(align_of::<T>());
        let bytes = len.checked_mul(size_of::<T>()).and_then(|b| b.checked_add(padding)).filter(|b| *b <= self.rest.len()).ok_or(input_error("scratch", "insufficient byte scratch"))?;
        let (used, rest) = core::mem::take(&mut self.rest).split_at_mut(bytes);
        self.rest = rest; let data = used.as_mut_ptr().wrapping_add(padding).cast::<T>();
        for i in 0..len {
            // SAFETY: checked byte extent and alignment; each element is disjoint and initialized once.
            unsafe { data.wrapping_add(i).write(value) };
        }
        // SAFETY: initialized aligned range belongs exclusively to this arena allocation.
        Ok(unsafe { core::slice::from_raw_parts_mut(data, len) })
    }
}

unsafe fn network<'a, T: Float>(net: RmNetwork<T>, arena: &mut Arena<'a>) -> Result<fluid::Network<'a, T>, Error> {
    let j = arena.take(net.junctions.len, fluid::Junction { elevation: T::ZERO, demand: T::ZERO })?; let f = arena.take(net.fixed.len, fluid::FixedHead { head: T::ZERO })?; let p = arena.take(net.pipes.len, empty_pipe())?;
    // SAFETY: the export checked every nested pointer; the caller provides valid input arrays.
    let js = unsafe { slice(net.junctions.data, net.junctions.len) }?;
    // SAFETY: the export checked every nested pointer; the caller provides valid input arrays.
    let fs = unsafe { slice(net.fixed.data, net.fixed.len) }?;
    // SAFETY: the export checked every nested pointer; the caller provides valid input arrays.
    let ps = unsafe { slice(net.pipes.data, net.pipes.len) }?;
    for (a, b) in j.iter_mut().zip(js) { *a = fluid::Junction { elevation: b.elevation, demand: b.demand }; }
    for (a, b) in f.iter_mut().zip(fs) { *a = fluid::FixedHead { head: b.head }; }
    for (a, b) in p.iter_mut().zip(ps) {
        if b.open != 0 && b.open != 1 { return Err(input_error("pipes", "open must be 0 or 1")); }
        *a = fluid::Pipe { start: b.start, end: b.end, length: b.length, diameter: b.diameter, roughness: b.roughness, minor_loss: b.minor_loss, open: b.open == 1 };
    }
    Ok(fluid::Network { junctions: j, fixed: f, pipes: p })
}
fn empty_pipe<T: Float>() -> fluid::Pipe<T> {
    fluid::Pipe { start: 0, end: 0, length: T::ZERO, diameter: T::ZERO, roughness: T::ZERO, minor_loss: T::ZERO, open: false }
}
unsafe fn parse<T: Float>(text: &str, tables: RmInpTables<T>) -> Result<RmInpOptions, Error> {
    // SAFETY: nested scratch pointer was checked; caller gives exclusive byte storage.
    let mut arena = Arena { rest: unsafe { mutable(tables.scratch.data, tables.scratch.len) }? };
    let mut t = fluid::InpTables {
        junction_ids: arena.take(tables.junction_ids.len, "")?, junctions: arena.take(tables.junctions.len, fluid::Junction { elevation: T::ZERO, demand: T::ZERO })?,
        reservoir_ids: arena.take(tables.reservoir_ids.len, "")?, reservoirs: arena.take(tables.reservoirs.len, fluid::FixedHead { head: T::ZERO })?,
        tank_ids: arena.take(tables.tank_ids.len, "")?, tanks: arena.take(tables.tanks.len, fluid::Tank { elevation: T::ZERO, init_level: T::ZERO, min_level: T::ZERO, max_level: T::ZERO, diameter: T::ZERO })?,
        pipe_ids: arena.take(tables.pipe_ids.len, "")?, pipes: arena.take(tables.pipes.len, empty_pipe())?,
    };
    let options = fluid::inp_read(text, &mut t)?;
    macro_rules! copy { ($d field:ident, $d convert:expr) => {{
        // SAFETY: output pointer checked by the export and valid for the declared length.
        let dst = unsafe { mutable(tables.$d field.data, tables.$d field.len) }?;
        for (a, b) in dst.iter_mut().zip(t.$d field.iter().copied()) { *a = ($d convert)(b); }
    }}; }
    copy!(junctions, RmJunction::from); copy!(reservoirs, RmFixedHead::from); copy!(tanks, RmTank::from); copy!(pipes, RmPipe::from);
    let id = |s: &str| RmText { data: s.as_ptr(), len: s.len() };
    copy!(junction_ids, id); copy!(reservoir_ids, id); copy!(tank_ids, id); copy!(pipe_ids, id);
    Ok(options.into())
}
}; }
part_two_support!($);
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
    #[rustfmt::skip]
    fn default() -> Self {
        Self { code: 0, set: 0, expected: 0, found: 0, index: 0,
            expected_value: 0.0, found_value: 0.0, field: [0; 32], reason: [0; 128] }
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
#[rustfmt::skip]
pub fn fault_of(e: &Error, params: &[&[&str]]) -> Fault {
    let (field, reason, set, number) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason, 0, 0),
        Error::Singular { junction } => ("junction", "junction has no path to a fixed-head node", RM_FLUIDNETWORK_DETAIL_INDEX, *junction),
        Error::NoConvergence { iterations } => ("iterations", "iteration did not converge", RM_FLUIDNETWORK_DETAIL_FOUND, *iterations),
        Error::NoValue { reason } => ("", *reason, 0, 0),
        Error::Parse { line, reason } => ("line", *reason, RM_FLUIDNETWORK_DETAIL_INDEX, *line),
        _ => ("", "unknown error", 0, 0),
    };
    Fault { code: error_code(e, params), field, reason: (reason, set, u64::try_from(number).unwrap_or(u64::MAX)) }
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
        let mut detail = RmFluidnetworkErrorDetail {
            code: self.code,
            set: self.reason.1,
            field: text(self.field),
            reason: text(self.reason.0),
            ..RmFluidnetworkErrorDetail::default()
        };
        match self.reason.1 {
            RM_FLUIDNETWORK_DETAIL_FOUND => detail.found = self.reason.2,
            RM_FLUIDNETWORK_DETAIL_INDEX => detail.index = self.reason.2,
            _ => {}
        }
        detail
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
    let value = result
        .err()
        .map_or_else(RmFluidnetworkErrorDetail::default, |fault| fault.detail());
    if !detail.is_null() {
        // SAFETY: the caller provides aligned writable storage disjoint from all other arguments.
        unsafe { detail.write(value) };
    }
    value.code
}
/// C ABI rules: f64 is double and T has double/float twins; integer widths are retained.
/// Bool is `int32_t` 0/1. Slices use pointer and `size_t` length, even empty pointers are non-null.
/// Results use repr(C) mirrors and From; Option is value plus `int32_t` flag; Vec uses caller
/// buffer, capacity and written count. Callbacks use a C function pointer and void *ctx.
/// Integer mappings: `u64`/`uint64_t`, `i64`/`int64_t`, `usize`/`size_t`, `u32`/`uint32_t`.
/// Data-free enums use `int32_t` codes. Outputs precede optional caller-owned detail.
#[rustfmt::skip]
macro_rules! abi {
    (scalar, $t:ty) => { $t };
    (out2, $t:ty) => { *mut [$t; 2] };
    (size, $t:ty) => { usize };
    (code, $t:ty) => { i32 };
    (input, $t:ty) => { *const $t };
    (indices, $t:ty) => { *const usize };
    (buffer, $t:ty) => { *mut $t };
    (bytes, $t:ty) => { *const u8 };
    (context, $t:ty) => { *mut c_void };
    (callback, $t:ty) => { Option<unsafe extern "C" fn(usize, $t, *mut $t, *mut c_void)> };
    (net, $t:ty) => { RmNetwork<$t> };
    (tables, $t:ty) => { RmInpTables<$t> };
    (options, $t:ty) => { RmOptions<$t> };
    (scratch, $t:ty) => { RmSlice<u8> };
    (out, $t:ty) => { *mut $t };
    (out3, $t:ty) => { *mut [$t; 3] };
    (law, $t:ty) => { RmLaw<$t> };
    (pipe, $t:ty) => { *const RmPipe<$t> };
    (tank, $t:ty) => { *const RmTank<$t> };
    (curve, $t:ty) => { *const [$t; 3] };
    (points, $t:ty) => { *const [[$t; 2]; 3] };
    (pairs, $t:ty) => { *const [$t; 2] };
    (model, $t:ty) => { RmEpsModel<$t> };
    (buffers, $t:ty) => { RmEpsBuffers<$t> };
    (results, $t:ty) => { RmEpsResults<$t> };
    (curves, $t:ty) => { RmEpsCurves<$t> };
    (count, $t:ty) => { *mut usize };
    (counts, $t:ty) => { *mut RmInpCounts };
    (parsed, $t:ty) => { *mut RmInpOptions };
    (pairs_out, $t:ty) => { *mut [$t; 2] };
    (bytes_out, $t:ty) => { *mut u8 };
    (inp_options, $t:ty) => { RmInpOptions };
    (pump_out, $t:ty) => { *mut RmInpPump<$t> };
    (valve_out, $t:ty) => { *mut RmInpValve<$t> };
    (times_out, $t:ty) => { *mut RmInpTimes<$t> };
    (stats, $t:ty) => { *mut RmStats<$t> };
    (put, out2, $result:ident, $p:ident) => { abi!(write, $result, $p) };
    (write, $result:ident, $p:ident) => {{
        // SAFETY: run checked null; caller supplies valid writable output storage.
        unsafe { put($result, $p) }
    }};
    (put, out, $result:ident, $p:ident) => { abi!(write, $result, $p) };
    (put, out3, $result:ident, $p:ident) => { abi!(write, $result, $p) };
    (put, count, $result:ident, $p:ident) => { abi!(write, $result, $p) };
    (put, counts, $result:ident, $p:ident) => { abi!(write, $result, $p) };
    (put, parsed, $result:ident, $p:ident) => { abi!(write, $result, $p) };
    (put, pump_out, $result:ident, $p:ident) => { abi!(write, $result, $p) };
    (put, valve_out, $result:ident, $p:ident) => { abi!(write, $result, $p) };
    (put, times_out, $result:ident, $p:ident) => { abi!(write, $result, $p) };
    (put, stats, $result:ident, $p:ident) => { abi!(write, $result, $p) };
    (put, $kind:ident, $result:ident, $p:ident) => { $result };
}
#[rustfmt::skip]
macro_rules! null {
    (net, $v:ident) => { $v.junctions.data.is_null() || $v.fixed.data.is_null() || $v.pipes.data.is_null() || $v.scratch.data.is_null() };
    (tables, $v:ident) => { $v.junction_ids.data.is_null() || $v.junctions.data.is_null() || $v.reservoir_ids.data.is_null() || $v.reservoirs.data.is_null() || $v.tank_ids.data.is_null() || $v.tanks.data.is_null() || $v.pipe_ids.data.is_null() || $v.pipes.data.is_null() || $v.scratch.data.is_null() };
    (scratch, $v:ident) => { $v.data.is_null() };
    (callback, $v:ident) => { $v.is_none() };
    (scalar, $v:ident) => { false }; (size, $v:ident) => { false }; (code, $v:ident) => { false };
    (options, $v:ident) => { false }; (inp_options, $v:ident) => { false }; (context, $v:ident) => { false }; (law, $v:ident) => { false };
    (model, $v:ident) => { $v.junctions.data.is_null() || $v.reservoirs.data.is_null() || $v.tanks.data.is_null() || $v.pipes.data.is_null() || $v.pattern.data.is_null() };
    (buffers, $v:ident) => { $v.work.data.is_null() || $v.scratch.data.is_null() };
    (results, $v:ident) => { $v.heads.data.is_null() || $v.flows.data.is_null() || $v.levels.data.is_null() };
    (curves, $v:ident) => { $v.counts.data.is_null() || $v.values.data.is_null() };
    ($kind:ident, $v:ident) => { $v.is_null() };
}
#[rustfmt::skip]
macro_rules! names {
    (net, $v:ident) => { &["net", "junctions", "fixed", "pipes", "scratch"] };
    (pipe, $v:ident) => { &["pipe", "length", "diameter", "roughness", "minor_loss"] };
    (tank, $v:ident) => { &["tank", "elevation", "init_level", "min_level", "max_level", "diameter"] };
    (law, $v:ident) => { &["law", "viscosity"] };
    (model, $v:ident) => { &["model", "junctions", "reservoirs", "tanks", "pipes", "pattern", "pattern_step", "hydraulic_step", "steps"] };
    (buffers, $v:ident) => { &["buffers", "work"] };
    (results, $v:ident) => { &["results", "heads", "flows", "levels"] };
    (curves, $v:ident) => { &["curves", "counts", "values"] };
    ($kind:ident, $value:ident) => { &[stringify!($value)] };
}
macro_rules! export {
    ($doc:literal, $f64:ident, $f32:ident, ($($p:ident: $kind:ident),*), $body:expr) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Non-null pointers must be aligned, valid for their declared lengths and disjoint.
        /// Byte scratch may be modified on failure; all other outputs are unchanged.
        /// The optional detail may be null.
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
        /// Non-null pointers must be aligned, valid for their declared lengths and disjoint.
        /// Byte scratch may be modified on failure; all other outputs are unchanged.
        /// The optional detail may be null.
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
#[rustfmt::skip]
pub extern "C" fn rm_fluidnetwork_error_kind_name(code: i32) -> *const c_char {
    match rm_fluidnetwork_error_kind(code) {
        0 => c"ok", 1 => c"invalid_input", 2 => c"singular", 3 => c"no_convergence",
        4 => c"no_value", 5 => c"parse", 6 => c"null_pointer", 7 => c"panic", _ => c"unknown",
    }.as_ptr()
}
/// Returns a static null-terminated text for an uncertainty note (0 is no report).
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_fluid_network_note_text(note: i32) -> *const c_char {
    if note < 0 { return c"unknown".as_ptr(); }
    match note & 255 {
        0 if note == 0 => c"none", 1 => c"near_limit", 2 => c"unavailable", _ => c"unknown",
    }.as_ptr()
}
pub mod measured;
#[rustfmt::skip]
pub mod forms;
pub mod uncertain;
static VERSION: &str = concat!(env!("CARGO_PKG_VERSION"), "\0");
/// Returns the static null-terminated crate version.
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidnetwork_version() -> *const c_char {
    VERSION.as_ptr().cast()
}
export!("Emitter flow in m^3/s and derivative per m of pressure head.", rm_fluidnetwork_emitter_flow, rm_fluidnetwork_emitter_flow_f32, (coefficient: scalar, exponent: scalar, pressure: scalar, out: out2), ricemath_fluid_network::emitter_flow(coefficient, exponent, pressure));
#[rustfmt::skip]
macro_rules! borrow {
    ($p:ident, $n:expr) => {{
        // SAFETY: export checked null; caller provides valid initialized input storage.
        unsafe { slice($p, $n) }?
    }};
    (mut $p:expr, $n:expr) => {{
        // SAFETY: export checked null; caller provides exclusive valid storage.
        unsafe { mutable($p, $n) }?
    }};
}
export!("Pressure demand and derivative.", rm_fluidnetwork_pressure_demand, rm_fluidnetwork_pressure_demand_f32, (required: scalar, p_min: scalar, p_required: scalar, pressure: scalar, exponent: scalar, out: out2), fluid::pressure_demand(required, p_min, p_required, pressure, exponent));
export!("Reynolds number.", rm_fluidnetwork_reynolds, rm_fluidnetwork_reynolds_f32, (q: scalar, diameter: scalar, viscosity: scalar, out: out), fluid::reynolds(q, diameter, viscosity));
export!("Darcy friction factor.", rm_fluidnetwork_darcy_friction_factor, rm_fluidnetwork_darcy_friction_factor_f32, (re: scalar, rel_roughness: scalar, out: out), fluid::darcy_friction_factor(re, rel_roughness));
export!("Darcy-Weisbach loss and derivative.", rm_fluidnetwork_darcy_weisbach_loss, rm_fluidnetwork_darcy_weisbach_loss_f32, (q: scalar, length: scalar, diameter: scalar, roughness: scalar, viscosity: scalar, out: out2), fluid::darcy_weisbach_loss(q, length, diameter, roughness, viscosity));
export!("Colebrook factor and derivative.", rm_fluidnetwork_colebrook_friction_factor, rm_fluidnetwork_colebrook_friction_factor_f32, (re: scalar, rel_roughness: scalar, out: out2), fluid::darcy::colebrook_friction_factor(re, rel_roughness));
export!("Churchill friction factor.", rm_fluidnetwork_churchill_friction_factor, rm_fluidnetwork_churchill_friction_factor_f32, (re: scalar, rel_roughness: scalar, out: out), fluid::darcy::churchill_friction_factor(re, rel_roughness));
export!("Haaland friction factor.", rm_fluidnetwork_haaland_friction_factor, rm_fluidnetwork_haaland_friction_factor_f32, (re: scalar, rel_roughness: scalar, out: out), fluid::darcy::haaland_friction_factor(re, rel_roughness));
export!("Hazen-Williams resistance.", rm_fluidnetwork_hazen_williams_resistance, rm_fluidnetwork_hazen_williams_resistance_f32, (length: scalar, diameter: scalar, c: scalar, out: out), fluid::hazen_williams_resistance(length, diameter, c));
export!("Hazen-Williams loss and derivative.", rm_fluidnetwork_hazen_williams_loss, rm_fluidnetwork_hazen_williams_loss_f32, (q: scalar, length: scalar, diameter: scalar, c: scalar, out: out2), fluid::hazen_williams_loss(q, length, diameter, c));
export!("Core solve scratch length; rejects count overflow.", rm_fluidnetwork_work_len, rm_fluidnetwork_work_len_f32, (junctions: size, pipes: size, out: count), {
    junctions.checked_add(1).and_then(|n| junctions.checked_mul(n)).and_then(|n| pipes.checked_mul(2).and_then(|p| n.checked_add(p))).ok_or(input_error("junctions", "work length overflows"))?;
    Ok(fluid::work_len(junctions, pipes))
});
export!("Validate solve slices; net scratch stores converted core models.", rm_fluidnetwork_check_slices, rm_fluidnetwork_check_slices_f32, (net: net, work: input, work_len: size, heads: input, heads_len: size, flows: input, flows_len: size), {
    let mut arena = Arena { rest: borrow!(mut net.scratch.data, net.scratch.len) };
    // SAFETY: nested pointers checked by export; scratch is disjoint caller storage.
    let net = unsafe { network(net, &mut arena) }?;
    fluid::check_slices(&net, borrow!(work, work_len), borrow!(heads, heads_len), borrow!(flows, flows_len))
});
export!("LDLT solve; scratch stages a and b, which change only on success.", rm_fluidnetwork_ldlt_solve, rm_fluidnetwork_ldlt_solve_f32, (a: buffer, a_len: size, b: buffer, b_len: size, scratch: scratch), {
    let mut arena = Arena { rest: borrow!(mut scratch.data, scratch.len) };
    let a_dst = borrow!(mut a, a_len); let b_dst = borrow!(mut b, b_len);
    let zero = Float::ZERO;
    let aa = arena.take(a_len, zero)?; let bb = arena.take(b_len, zero)?;
    aa.copy_from_slice(a_dst); bb.copy_from_slice(b_dst);
    fluid::linalg::ldlt_solve(aa, bb)?; a_dst.copy_from_slice(aa); b_dst.copy_from_slice(bb); Ok(())
});
export!("GGA solve; callback writes two values, NaN is an input error named loss.", rm_fluidnetwork_gga_solve, rm_fluidnetwork_gga_solve_f32, (net: net, loss: callback, ctx: context, options: options, work: buffer, work_len: size, heads: buffer, heads_len: size, flows: buffer, flows_len: size, out: stats), {
    let mut arena = Arena { rest: borrow!(mut net.scratch.data, net.scratch.len) };
    // SAFETY: all nested pointers checked; scratch is disjoint caller storage.
    let net = unsafe { network(net, &mut arena) }?;
    let h_dst = borrow!(mut heads, heads_len); let q_dst = borrow!(mut flows, flows_len);
    let hs = arena.take(heads_len, Float::ZERO)?; let qs = arena.take(flows_len, Float::ZERO)?;
    let callback = loss.ok_or(input_error("loss", "missing callback"))?;
    let stats = fluid::gga_solve(&net, |k, q| {
        let mut pair = [q; 2];
        // SAFETY: caller supplies a C callback writing two values without unwinding, with valid ctx.
        unsafe { callback(k, q, pair.as_mut_ptr(), ctx) };
        if pair.iter().all(|v| v.is_finite()) { Ok(pair) } else { Err(input_error("loss", "callback values must be finite")) }
    }, &fluid::Options { tolerance: options.tolerance, max_iterations: options.max_iterations }, borrow!(mut work, work_len), hs, qs)?;
    h_dst.copy_from_slice(hs); q_dst.copy_from_slice(qs); Ok(stats.into())
});
export!("Count input sections; text is UTF-8 bytes and length.", rm_fluidnetwork_inp_counts, rm_fluidnetwork_inp_counts_f32, (text: bytes, text_len: size, out: counts), {
    let text = core::str::from_utf8(borrow!(text, text_len)).map_err(|_| input_error("text", "must be UTF-8"))?;
    fluid::inp_counts(text).map(RmInpCounts::from)
});
export!("Parse input into caller tables; all tables and out change only on success.", rm_fluidnetwork_inp_read, rm_fluidnetwork_inp_read_f32, (text: bytes, text_len: size, tables: tables, out: parsed), {
    let text = core::str::from_utf8(borrow!(text, text_len)).map_err(|_| input_error("text", "must be UTF-8"))?;
    // SAFETY: all nested pointers checked; caller arrays and scratch are valid and disjoint.
    unsafe { parse(text, tables) }
});
export!("Flow unit factor in m^3/s per file unit; codes 0 through 9 follow `FlowUnits`.", rm_fluidnetwork_flow_unit_factor, rm_fluidnetwork_flow_unit_factor_f32, (units: code, out: out), Ok(fluid::flow_unit_factor(unit(units)?)));
#[rustfmt::skip]
mod part_three {
use super::{RmSlice, RmJunction, RmFixedHead, RmTank, RmPipe, fluid, Error, input_error, Float, Arena, empty_pipe, slice, RmFluidnetworkErrorDetail, run, put, finish, RmOptions, mutable};
mirror!(RmLaw<T> { kind: i32, viscosity: T });
mirror!(RmEpsModel<T> { junctions: RmSlice<RmJunction<T>>, reservoirs: RmSlice<RmFixedHead<T>>, tanks: RmSlice<RmTank<T>>, pipes: RmSlice<RmPipe<T>>, law: RmLaw<T>, pattern: RmSlice<T>, pattern_step: T, hydraulic_step: T, steps: usize });
mirror!(RmEpsBuffers<T> { work: RmSlice<T>, scratch: RmSlice<u8> });
mirror!(RmEpsResults<T> { heads: RmSlice<T>, flows: RmSlice<T>, levels: RmSlice<T> });
// One curve for each tank: `counts[i]` is the number of points of tank i (0 means a round tank); `values` holds all points as level, volume pairs, in tank order.
mirror!(RmEpsCurves<T> { counts: RmSlice<usize>, values: RmSlice<T> });
unsafe fn value<T: Copy>(p: *const T) -> T {
    // SAFETY: the export checked null; the caller provides aligned initialized storage.
    unsafe { p.read() }
}
macro_rules! get { ($p:ident) => {{
    // SAFETY: export checked null; caller provides aligned initialized storage.
    unsafe { value($p) }
}}; }
fn law_of<T>(l: RmLaw<T>) -> Result<fluid::Law<T>, Error> {
    match l.kind {
        0 => Ok(fluid::Law::HazenWilliams), 1 => Ok(fluid::Law::DarcyWeisbach { viscosity: l.viscosity }),
        2 => Ok(fluid::Law::ChezyManning), _ => Err(input_error("law", "unknown law code")),
    }
}
fn pipe_of<T: Float>(b: &RmPipe<T>, name: &'static str) -> Result<fluid::Pipe<T>, Error> {
    if b.open != 0 && b.open != 1 { return Err(input_error(name, "open must be 0 or 1")); }
    Ok(fluid::Pipe { start: b.start, end: b.end, length: b.length, diameter: b.diameter, roughness: b.roughness, minor_loss: b.minor_loss, open: b.open == 1 })
}
fn tank_of<T: Copy>(t: RmTank<T>) -> fluid::Tank<T> {
    fluid::Tank { elevation: t.elevation, init_level: t.init_level, min_level: t.min_level, max_level: t.max_level, diameter: t.diameter }
}
unsafe fn eps_model<'a, T: Float>(m: RmEpsModel<T>, arena: &mut Arena<'a>) -> Result<fluid::EpsModel<'a, T>, Error> {
    let j = arena.take(m.junctions.len, fluid::Junction { elevation: T::ZERO, demand: T::ZERO })?;
    let r = arena.take(m.reservoirs.len, fluid::FixedHead { head: T::ZERO })?;
    let t = arena.take(m.tanks.len, tank_of(RmTank { elevation: T::ZERO, init_level: T::ZERO, min_level: T::ZERO, max_level: T::ZERO, diameter: T::ZERO }))?;
    let p = arena.take(m.pipes.len, empty_pipe())?; let pat = arena.take(m.pattern.len, T::ZERO)?;
    // SAFETY: the export checked every nested pointer; the caller provides valid input arrays.
    let js = unsafe { slice(m.junctions.data, m.junctions.len) }?;
    // SAFETY: the export checked every nested pointer; the caller provides valid input arrays.
    let rs = unsafe { slice(m.reservoirs.data, m.reservoirs.len) }?;
    // SAFETY: the export checked every nested pointer; the caller provides valid input arrays.
    let ts = unsafe { slice(m.tanks.data, m.tanks.len) }?;
    // SAFETY: the export checked every nested pointer; the caller provides valid input arrays.
    let ps = unsafe { slice(m.pipes.data, m.pipes.len) }?;
    // SAFETY: the export checked every nested pointer; the caller provides valid input arrays.
    pat.copy_from_slice(unsafe { slice(m.pattern.data, m.pattern.len) }?);
    for (a, b) in j.iter_mut().zip(js) { *a = fluid::Junction { elevation: b.elevation, demand: b.demand }; }
    for (a, b) in r.iter_mut().zip(rs) { *a = fluid::FixedHead { head: b.head }; }
    for (a, b) in t.iter_mut().zip(ts) { *a = tank_of(*b); }
    for (a, b) in p.iter_mut().zip(ps) { *a = pipe_of(b, "pipes")?; }
    Ok(fluid::EpsModel { junctions: j, reservoirs: r, tanks: t, pipes: p, law: law_of(m.law)?, pattern: pat, pattern_step: m.pattern_step, hydraulic_step: m.hydraulic_step, steps: m.steps })
}
export!("Manning loss and derivative.", rm_fluidnetwork_manning_loss, rm_fluidnetwork_manning_loss_f32, (q: scalar, length: scalar, diameter: scalar, n: scalar, out: out2), fluid::manning_loss(q, length, diameter, n));
export!("Minor loss and derivative.", rm_fluidnetwork_minor_loss, rm_fluidnetwork_minor_loss_f32, (q: scalar, diameter: scalar, k: scalar, out: out2), fluid::minor_loss(q, diameter, k));
export!("Pipe loss and derivative; law codes 0 Hazen-Williams, 1 Darcy-Weisbach, 2 Manning.", rm_fluidnetwork_pipe_loss, rm_fluidnetwork_pipe_loss_f32, (law: law, pipe: pipe, q: scalar, out: out2), fluid::pipe_loss(law_of(law)?, &pipe_of(&get!(pipe), "pipe")?, q));
export!("Pump curve `[h0, r, c]` from one point.", rm_fluidnetwork_pump_curve_one_point, rm_fluidnetwork_pump_curve_one_point_f32, (flow: scalar, head: scalar, out: out3), fluid::pump_curve_one_point(flow, head));
export!("Pump curve `[h0, r, c]` from three `[flow, head]` points.", rm_fluidnetwork_pump_curve_three_points, rm_fluidnetwork_pump_curve_three_points_f32, (points: points, out: out3), fluid::pump_curve_three_points(get!(points)));
export!("Pump gain and derivative.", rm_fluidnetwork_pump_gain, rm_fluidnetwork_pump_gain_f32, (curve: curve, speed: scalar, q: scalar, out: out2), fluid::pump_gain(get!(curve), speed, q));
export!("Pump flow at a head and derivative.", rm_fluidnetwork_pump_flow_at_head, rm_fluidnetwork_pump_flow_at_head_f32, (curve: curve, speed: scalar, head: scalar, out: out2), fluid::pump::pump_flow_at_head(get!(curve), speed, head));
export!("Tank area.", rm_fluidnetwork_tank_area, rm_fluidnetwork_tank_area_f32, (tank: tank, out: out), fluid::tank_area(&tank_of(get!(tank))));
export!("Tank volume.", rm_fluidnetwork_tank_volume, rm_fluidnetwork_tank_volume_f32, (tank: tank, level: scalar, out: out), fluid::tank_volume(&tank_of(get!(tank)), level));
export!("Tank level after one step.", rm_fluidnetwork_tank_step, rm_fluidnetwork_tank_step_f32, (tank: tank, level: scalar, inflow: scalar, dt: scalar, out: out), fluid::tank_step(&tank_of(get!(tank)), level, inflow, dt));
export!("Pattern factor; factors are a pointer and a length.", rm_fluidnetwork_pattern_factor, rm_fluidnetwork_pattern_factor_f32, (factors: input, factors_len: size, step: scalar, time: scalar, out: out), fluid::pattern_factor(borrow!(factors, factors_len), step, time));
export!("Volume of a curve tank; the curve is `[level, volume]` pairs.", rm_fluidnetwork_curve_tank_volume, rm_fluidnetwork_curve_tank_volume_f32, (curve: pairs, curve_len: size, level: scalar, out: out), fluid::tank::curve_tank_volume(borrow!(curve, curve_len), level));
export!("Level of a curve tank; the curve is `[level, volume]` pairs.", rm_fluidnetwork_curve_tank_level, rm_fluidnetwork_curve_tank_level_f32, (curve: pairs, curve_len: size, volume: scalar, out: out), fluid::tank::curve_tank_level(borrow!(curve, curve_len), volume));
export!("Tank fill time.", rm_fluidnetwork_tank_fill_time, rm_fluidnetwork_tank_fill_time_f32, (tank: tank, level: scalar, inflow: scalar, out: out), fluid::tank::tank_fill_time(&tank_of(get!(tank)), level, inflow));
export!("Curve tank fill time.", rm_fluidnetwork_curve_tank_fill_time, rm_fluidnetwork_curve_tank_fill_time_f32, (curve: pairs, curve_len: size, level: scalar, inflow: scalar, out: out), fluid::tank::curve_tank_fill_time(borrow!(curve, curve_len), level, inflow));
export!("Curve tank level after one step.", rm_fluidnetwork_curve_tank_step, rm_fluidnetwork_curve_tank_step_f32, (curve: pairs, curve_len: size, level: scalar, inflow: scalar, dt: scalar, out: out), fluid::tank::curve_tank_step(borrow!(curve, curve_len), level, inflow, dt));
export!("Extended-period run; scratch holds model copies, staged results and the junction and fixed buffers; results change only on success, work may change on failure.", rm_fluidnetwork_eps_run, rm_fluidnetwork_eps_run_f32, (model: model, options: options, buffers: buffers, results: results), {
    let mut arena = Arena { rest: borrow!(mut buffers.scratch.data, buffers.scratch.len) };
    // SAFETY: nested pointers checked by the export; scratch is disjoint caller storage.
    let core = unsafe { eps_model(model, &mut arena) }?;
    let j = arena.take(core.junctions.len(), fluid::Junction { elevation: Float::ZERO, demand: Float::ZERO })?;
    let f = arena.take(core.reservoirs.len().saturating_add(core.tanks.len()), fluid::FixedHead { head: Float::ZERO })?;
    let hs = arena.take(results.heads.len, Float::ZERO)?; let qs = arena.take(results.flows.len, Float::ZERO)?; let ls = arena.take(results.levels.len, Float::ZERO)?;
    let work = borrow!(mut buffers.work.data, buffers.work.len);
    fluid::eps_run(&core, &fluid::Options { tolerance: options.tolerance, max_iterations: options.max_iterations }, fluid::EpsBuffers { work, junctions: j, fixed: f }, fluid::EpsResults { heads: hs, flows: qs, levels: ls })?;
    borrow!(mut results.heads.data, results.heads.len).copy_from_slice(hs);
    borrow!(mut results.flows.data, results.flows.len).copy_from_slice(qs);
    borrow!(mut results.levels.data, results.levels.len).copy_from_slice(ls);
    Ok(())
});
export!("Extended-period run with tank volume curves and explicit Euler level steps; curves holds one point count for each tank and all level, volume pairs; scratch also holds the curve copies; results change only on success, work may change on failure.", rm_fluidnetwork_eps_run_curve_euler, rm_fluidnetwork_eps_run_curve_euler_f32, (model: model, curves: curves, options: options, buffers: buffers, results: results), {
    let mut arena = Arena { rest: borrow!(mut buffers.scratch.data, buffers.scratch.len) };
    // SAFETY: nested pointers checked by the export; scratch is disjoint caller storage.
    let core = unsafe { eps_model(model, &mut arena) }?;
    let j = arena.take(core.junctions.len(), fluid::Junction { elevation: Float::ZERO, demand: Float::ZERO })?;
    let f = arena.take(core.reservoirs.len().saturating_add(core.tanks.len()), fluid::FixedHead { head: Float::ZERO })?;
    let hs = arena.take(results.heads.len, Float::ZERO)?; let qs = arena.take(results.flows.len, Float::ZERO)?; let ls = arena.take(results.levels.len, Float::ZERO)?;
    let (cp, cl, vp, vl) = (curves.counts.data.cast_const(), curves.counts.len, curves.values.data.cast_const(), curves.values.len);
    let counts = borrow!(cp, cl);
    let values = borrow!(vp, vl);
    let total = counts.iter().try_fold(0_usize, |a, c| a.checked_add(*c)).filter(|n| n.checked_mul(2) == Some(values.len())).ok_or(input_error("curves", "counts must add up to half the values"))?;
    let pairs = arena.take(total, [Float::ZERO; 2])?;
    for (pair, v) in pairs.iter_mut().zip(values.chunks_exact(2)) { if let [x, y] = v { *pair = [*x, *y]; } }
    let empty: &[[_; 2]] = &[];
    let table = arena.take(counts.len(), empty)?;
    let mut rest: &[[_; 2]] = pairs;
    for (slot, count) in table.iter_mut().zip(counts) {
        let (head, tail) = rest.split_at_checked(*count).ok_or(input_error("curves", "counts must add up to half the values"))?;
        *slot = head;
        rest = tail;
    }
    let work = borrow!(mut buffers.work.data, buffers.work.len);
    fluid::eps_curve::eps_run_curve_euler(&core, table, &fluid::Options { tolerance: options.tolerance, max_iterations: options.max_iterations }, fluid::EpsBuffers { work, junctions: j, fixed: f }, fluid::EpsResults { heads: hs, flows: qs, levels: ls })?;
    borrow!(mut results.heads.data, results.heads.len).copy_from_slice(hs);
    borrow!(mut results.flows.data, results.flows.len).copy_from_slice(qs);
    borrow!(mut results.levels.data, results.levels.len).copy_from_slice(ls);
    Ok(())
});
export!("Extended-period run with tank volume curves and trapezoidal level steps; arguments as the Euler run; work needs the extra junction and pipe values.", rm_fluidnetwork_eps_run_curve_trap, rm_fluidnetwork_eps_run_curve_trap_f32, (model: model, curves: curves, options: options, buffers: buffers, results: results), {
    let mut arena = Arena { rest: borrow!(mut buffers.scratch.data, buffers.scratch.len) };
    // SAFETY: nested pointers checked by the export; scratch is disjoint caller storage.
    let core = unsafe { eps_model(model, &mut arena) }?;
    let j = arena.take(core.junctions.len(), fluid::Junction { elevation: Float::ZERO, demand: Float::ZERO })?;
    let f = arena.take(core.reservoirs.len().saturating_add(core.tanks.len()), fluid::FixedHead { head: Float::ZERO })?;
    let hs = arena.take(results.heads.len, Float::ZERO)?; let qs = arena.take(results.flows.len, Float::ZERO)?; let ls = arena.take(results.levels.len, Float::ZERO)?;
    let (cp, cl, vp, vl) = (curves.counts.data.cast_const(), curves.counts.len, curves.values.data.cast_const(), curves.values.len);
    let counts = borrow!(cp, cl);
    let values = borrow!(vp, vl);
    let total = counts.iter().try_fold(0_usize, |a, c| a.checked_add(*c)).filter(|n| n.checked_mul(2) == Some(values.len())).ok_or(input_error("curves", "counts must add up to half the values"))?;
    let pairs = arena.take(total, [Float::ZERO; 2])?;
    for (pair, v) in pairs.iter_mut().zip(values.chunks_exact(2)) { if let [x, y] = v { *pair = [*x, *y]; } }
    let empty: &[[_; 2]] = &[];
    let table = arena.take(counts.len(), empty)?;
    let mut rest: &[[_; 2]] = pairs;
    for (slot, count) in table.iter_mut().zip(counts) {
        let (head, tail) = rest.split_at_checked(*count).ok_or(input_error("curves", "counts must add up to half the values"))?;
        *slot = head;
        rest = tail;
    }
    let work = borrow!(mut buffers.work.data, buffers.work.len);
    fluid::eps_curve::eps_run_curve_trap(&core, table, &fluid::Options { tolerance: options.tolerance, max_iterations: options.max_iterations }, fluid::EpsBuffers { work, junctions: j, fixed: f }, fluid::EpsResults { heads: hs, flows: qs, levels: ls })?;
    borrow!(mut results.heads.data, results.heads.len).copy_from_slice(hs);
    borrow!(mut results.flows.data, results.flows.len).copy_from_slice(qs);
    borrow!(mut results.levels.data, results.levels.len).copy_from_slice(ls);
    Ok(())
});
}
pub use part_three::*;
/// Controls: flat numeric tagged records, see docs/expansion/x30-pumps-and-valves-in-the-solv.md.
/// Every count is a number of values, not of records; `Controls::solve` has no C export.
#[rustfmt::skip]
mod part_four {
use super::{fluid, Error, input_error, Float, Arena, RmFluidnetworkErrorDetail, run, put, finish, RmSlice, slice, mutable};
fn bad(name: &'static str) -> Error { input_error(name, "record is malformed") }
fn index<T: Float>(v: T, name: &'static str) -> Result<usize, Error> {
    let x = v.to_f64();
    if !x.is_finite() || !(0.0..=16_777_216.0).contains(&x) { return Err(bad(name)); }
    let (mut rest, mut bit, mut n) = (x, 16_777_216_u32, 0_u32);
    while bit > 0 { if rest >= f64::from(bit) { rest -= f64::from(bit); n |= bit; } bit >>= 1; }
    if rest != 0.0 { return Err(bad(name)); }
    usize::try_from(n).map_err(|_| bad(name))
}
fn flag<T: Float>(v: T, name: &'static str) -> Result<bool, Error> { match index(v, name)? { 0 => Ok(false), 1 => Ok(true), _ => Err(bad(name)) } }
fn cmp_of<T: Float>(v: T, name: &'static str) -> Result<fluid::Cmp, Error> { match index(v, name)? { 0 => Ok(fluid::Cmp::Above), 1 => Ok(fluid::Cmp::Below), _ => Err(bad(name)) } }
fn rec<const N: usize, T: Float>(s: &[T], name: &'static str) -> Result<[T; N], Error> { s.get(..N).and_then(|x| <[T; N]>::try_from(x).ok()).ok_or(bad(name)) }
fn action<T: Float>(s: &[T], name: &'static str) -> Result<fluid::LinkAction<T>, Error> {
    let [link, command, value] = rec::<3, T>(s, name)?;
    let command = match index(command, name)? { 0 => fluid::LinkCommand::Open, 1 => fluid::LinkCommand::Close, 2 => fluid::LinkCommand::Setting(value), _ => return Err(bad(name)) };
    Ok(fluid::LinkAction { link: index(link, name)?, command })
}
fn simple_of<T: Float>(s: &[T]) -> Result<fluid::SimpleControl<T>, Error> {
    let [_, _, _, kind, node, cmp, value] = rec::<7, T>(s, "simple")?;
    let (node, cmp) = (index(node, "simple")?, cmp_of(cmp, "simple")?);
    let trigger = match index(kind, "simple")? { 0 => fluid::Trigger::Pressure { node, cmp, value }, 1 => fluid::Trigger::Head { node, cmp, value }, 2 => fluid::Trigger::AtTime(value), _ => return Err(bad("simple")) };
    Ok(fluid::SimpleControl { action: action(s, "simple")?, trigger })
}
fn premise_of<T: Float>(s: &[T]) -> Result<fluid::Premise<T>, Error> {
    let [join, kind, at, how, value] = rec::<5, T>(s, "rules")?;
    let join = if flag(join, "rules")? { fluid::Join::Or } else { fluid::Join::And };
    let at = index(at, "rules")?;
    let condition = match index(kind, "rules")? {
        0 => fluid::Condition::Pressure { node: at, cmp: cmp_of(how, "rules")?, value }, 1 => fluid::Condition::Head { node: at, cmp: cmp_of(how, "rules")?, value },
        2 => fluid::Condition::Time { cmp: cmp_of(how, "rules")?, value }, 3 => fluid::Condition::Status { link: at, open: flag(how, "rules")? },
        4 => fluid::Condition::Setting { link: at, cmp: cmp_of(how, "rules")?, value }, _ => return Err(bad("rules")),
    };
    Ok(fluid::Premise { join, condition })
}
/// Walks the rule stream: a rule count, then per rule `priority, np, nt, ne`, np premises of 5, nt and ne actions of 3.
fn walk<'s, T: Float>(rules: &'s [T], mut visit: impl FnMut(T, &'s [T], &'s [T], &'s [T]) -> Result<(), Error>) -> Result<(), Error> {
    let Some((count, mut rest)) = rules.split_first() else { return Ok(()) };
    for _ in 0..index(*count, "rules")? {
        let [priority, np, nt, ne] = rec::<4, T>(rest, "rules")?;
        let (np, nt, ne) = (index(np, "rules")?.saturating_mul(5), index(nt, "rules")?.saturating_mul(3), index(ne, "rules")?.saturating_mul(3));
        let body = rest.get(4..).ok_or(bad("rules"))?;
        let (p, body) = (body.get(..np).ok_or(bad("rules"))?, body.get(np..).ok_or(bad("rules"))?);
        let (t, body) = (body.get(..nt).ok_or(bad("rules"))?, body.get(nt..).ok_or(bad("rules"))?);
        let (e, body) = (body.get(..ne).ok_or(bad("rules"))?, body.get(ne..).ok_or(bad("rules"))?);
        visit(priority, p, t, e)?; rest = body;
    }
    if rest.is_empty() { Ok(()) } else { Err(bad("rules")) }
}
fn priority_of<T: Float>(v: T) -> Result<Option<u32>, Error> {
    if (v.to_f64() + 1.0).abs() < 0.5 { return Ok(None); }
    u32::try_from(index(v, "rules")?).map(Some).map_err(|_| bad("rules"))
}
fn controls<'a, T: Float>(arena: &mut Arena<'a>, elevations: &[T], fixed: &[T], links: usize, simple: &[T], rules: &[T]) -> Result<fluid::Controls<'a, T>, Error> {
    let j = arena.take(elevations.len(), fluid::Junction { elevation: T::ZERO, demand: T::ZERO })?;
    for (a, b) in j.iter_mut().zip(elevations) { a.elevation = *b; }
    let f = arena.take(fixed.len(), fluid::FixedHead { head: T::ZERO })?;
    for (a, b) in f.iter_mut().zip(fixed) { a.head = *b; }
    if simple.len() % 7 != 0 { return Err(bad("simple")); }
    let blank = fluid::LinkAction { link: 0, command: fluid::LinkCommand::Open };
    let s = arena.take(simple.len() / 7, fluid::SimpleControl { action: blank, trigger: fluid::Trigger::AtTime(T::ZERO) })?;
    for (a, c) in s.iter_mut().zip(simple.chunks_exact(7)) { *a = simple_of(c)?; }
    let (mut np, mut nt, mut ne, mut nr) = (0_usize, 0_usize, 0_usize, 0_usize);
    walk(rules, |_, p, t, e| { nr += 1; np += p.len() / 5; nt += t.len() / 3; ne += e.len() / 3; Ok(()) })?;
    let prem = arena.take(np, fluid::Premise { join: fluid::Join::And, condition: fluid::Condition::Time { cmp: fluid::Cmp::Above, value: T::ZERO } })?;
    let then = arena.take(nt, blank)?; let other = arena.take(ne, blank)?;
    let rs = arena.take(nr, fluid::Rule { premises: &[], then_actions: &[], else_actions: &[], priority: None })?;
    let (mut po, mut to, mut eo) = (0_usize, 0_usize, 0_usize);
    walk(rules, |_, p, t, e| {
        for c in p.chunks_exact(5) { *prem.get_mut(po).ok_or(bad("rules"))? = premise_of(c)?; po += 1; }
        for c in t.chunks_exact(3) { *then.get_mut(to).ok_or(bad("rules"))? = action(c, "rules")?; to += 1; }
        for c in e.chunks_exact(3) { *other.get_mut(eo).ok_or(bad("rules"))? = action(c, "rules")?; eo += 1; }
        Ok(())
    })?;
    let (prem, then, other): (&'a [_], &'a [_], &'a [_]) = (prem, then, other);
    let (mut po, mut to, mut eo, mut ri) = (0_usize, 0_usize, 0_usize, 0_usize);
    walk(rules, |priority, p, t, e| {
        let (p, t, e) = (p.len() / 5, t.len() / 3, e.len() / 3);
        *rs.get_mut(ri).ok_or(bad("rules"))? = fluid::Rule { premises: prem.get(po..po + p).ok_or(bad("rules"))?, then_actions: then.get(to..to + t).ok_or(bad("rules"))?, else_actions: other.get(eo..eo + e).ok_or(bad("rules"))?, priority: priority_of(priority)? };
        (po, to, eo, ri) = (po + p, to + t, eo + e, ri + 1); Ok(())
    })?;
    let rs: &'a [_] = rs;
    fluid::Controls::new(j, f, links, s, rs)
}
fn states<'a, T: Float>(arena: &mut Arena<'a>, raw: &[T], links: usize) -> Result<&'a mut [fluid::LinkState<T>], Error> {
    if links.checked_mul(2) != Some(raw.len()) { return Err(input_error("links", "needs two values per link")); }
    let out = arena.take(links, fluid::LinkState { open: true, setting: T::ZERO })?;
    for (a, c) in out.iter_mut().zip(raw.chunks_exact(2)) { let [open, setting] = rec::<2, T>(c, "links")?; *a = fluid::LinkState { open: flag(open, "links")?, setting }; }
    Ok(out)
}
fn write_states<T: Float>(dst: &mut [T], states: &[fluid::LinkState<T>]) {
    for (c, s) in dst.chunks_exact_mut(2).zip(states) { if let [open, setting] = c { *open = if s.open { T::ONE } else { T::ZERO }; *setting = s.setting; } }
}
fn pair_len(links: usize) -> Result<usize, Error> { links.checked_mul(2).ok_or(input_error("links", "length overflows")) }
export!("Controls `apply_time`; previous is used when `has_previous` is 1; links hold open, setting pairs and change only on success; returns the changed flag 0 or 1.", rm_fluidnetwork_controls_apply_time, rm_fluidnetwork_controls_apply_time_f32, (elevations: input, elevations_len: size, fixed: input, fixed_len: size, simple: input, simple_len: size, rules: input, rules_len: size, previous: scalar, has_previous: code, time: scalar, links: buffer, links_len: size, scratch: scratch, out: count), {
    let mut arena = Arena { rest: borrow!(mut scratch.data, scratch.len) };
    let set = controls(&mut arena, borrow!(elevations, elevations_len), borrow!(fixed, fixed_len), links_len, borrow!(simple, simple_len), borrow!(rules, rules_len))?;
    let dst = borrow!(mut links, pair_len(links_len)?); let state = states(&mut arena, dst, links_len)?;
    let previous = match has_previous { 0 => None, 1 => Some(previous), _ => return Err(input_error("has_previous", "must be 0 or 1")) };
    let changed = set.apply_time(previous, time, state)?; write_states(dst, state); Ok(usize::from(changed))
});
export!("Controls `apply_pressure`; heads are the junction heads; links hold open, setting pairs and change only on success; returns the changed flag 0 or 1.", rm_fluidnetwork_controls_apply_pressure, rm_fluidnetwork_controls_apply_pressure_f32, (elevations: input, elevations_len: size, fixed: input, fixed_len: size, simple: input, simple_len: size, rules: input, rules_len: size, heads: input, heads_len: size, links: buffer, links_len: size, scratch: scratch, out: count), {
    let mut arena = Arena { rest: borrow!(mut scratch.data, scratch.len) };
    let set = controls(&mut arena, borrow!(elevations, elevations_len), borrow!(fixed, fixed_len), links_len, borrow!(simple, simple_len), borrow!(rules, rules_len))?;
    let dst = borrow!(mut links, pair_len(links_len)?); let state = states(&mut arena, dst, links_len)?;
    let changed = set.apply_pressure(borrow!(heads, heads_len), state)?; write_states(dst, state); Ok(usize::from(changed))
});
export!("Controls `apply_rules`; links are read, next receives the new open, setting pairs only on success; returns the changed flag 0 or 1.", rm_fluidnetwork_controls_apply_rules, rm_fluidnetwork_controls_apply_rules_f32, (elevations: input, elevations_len: size, fixed: input, fixed_len: size, simple: input, simple_len: size, rules: input, rules_len: size, heads: input, heads_len: size, time: scalar, links: input, next: buffer, links_len: size, scratch: scratch, out: count), {
    let mut arena = Arena { rest: borrow!(mut scratch.data, scratch.len) };
    let set = controls(&mut arena, borrow!(elevations, elevations_len), borrow!(fixed, fixed_len), links_len, borrow!(simple, simple_len), borrow!(rules, rules_len))?;
    let current = states(&mut arena, borrow!(links, pair_len(links_len)?), links_len)?;
    let dst = borrow!(mut next, pair_len(links_len)?); let target = states(&mut arena, dst, links_len)?;
    let changed = set.apply_rules(borrow!(heads, heads_len), time, current, target)?; write_states(dst, target); Ok(usize::from(changed))
});
}
pub use part_four::*;
/// Water quality and tank events, see docs/expansion/x31-water-quality-tank-events-in.md.
#[rustfmt::skip]
mod part_five {
use super::{fluid, Float, RmFluidnetworkErrorDetail, run, put, finish, RmTank, slice};
fn tank_of<T: Copy>(t: RmTank<T>) -> fluid::Tank<T> {
    fluid::Tank { elevation: t.elevation, init_level: t.init_level, min_level: t.min_level, max_level: t.max_level, diameter: t.diameter }
}
macro_rules! get { ($p:ident) => {{
    // SAFETY: export checked null; caller provides aligned initialized storage.
    unsafe { $p.read() }
}}; }
fn event_pair<T: Float>(v: Option<T>) -> [T; 2] { v.map_or([T::ZERO, T::ZERO], |t| [t, T::ONE]) }
export!("Water quality: first-order bulk decay, mg/L.", rm_fluidnetwork_bulk_decay, rm_fluidnetwork_bulk_decay_f32, (c0: scalar, k: scalar, time: scalar, out: out), fluid::quality::bulk_decay(c0, k, time));
export!("Water quality: first-order wall rate with mass transfer, 1/s.", rm_fluidnetwork_wall_rate_first_order, rm_fluidnetwork_wall_rate_first_order_f32, (kw: scalar, kf: scalar, radius: scalar, out: out), fluid::quality::wall_rate_first_order(kw, kf, radius));
export!("Water quality: flow-weighted concentration at a node; flows and concs share one length.", rm_fluidnetwork_node_mix, rm_fluidnetwork_node_mix_f32, (flows: input, concs: input, len: size, out: out), fluid::quality::node_mix(borrow!(flows, len), borrow!(concs, len)));
export!("Water quality: pipe travel time in s.", rm_fluidnetwork_pipe_travel_time, rm_fluidnetwork_pipe_travel_time_f32, (length: scalar, diameter: scalar, flow: scalar, out: out), fluid::quality::pipe_travel_time(length, diameter, flow));
export!("Water quality: pipe outlet concentration after a step change, LAG.", rm_fluidnetwork_pipe_step_outlet_lag, rm_fluidnetwork_pipe_step_outlet_lag_f32, (c_old: scalar, c_new: scalar, k: scalar, travel_time: scalar, time: scalar, out: out), fluid::quality::pipe_step_outlet_lag(c_old, c_new, k, travel_time, time));
export!("Water quality: complete-mix tank step, exact.", rm_fluidnetwork_tank_cmix_step, rm_fluidnetwork_tank_cmix_step_f32, (volume: scalar, conc: scalar, c_in: scalar, inflow: scalar, outflow: scalar, dt: scalar, out: out), fluid::quality::tank_cmix_step(volume, conc, c_in, inflow, outflow, dt));
export!("Water quality: FIFO tank outflow concentration; volumes and concs share one length.", rm_fluidnetwork_tank_fifo_outflow, rm_fluidnetwork_tank_fifo_outflow_f32, (volumes: input, concs: input, len: size, out_volume: scalar, out: out), fluid::quality::tank_fifo_outflow(borrow!(volumes, len), borrow!(concs, len), out_volume));
export!("Water quality: LIFO tank outflow concentration; volumes and concs share one length.", rm_fluidnetwork_tank_lifo_outflow, rm_fluidnetwork_tank_lifo_outflow_f32, (volumes: input, concs: input, len: size, out_volume: scalar, out: out), fluid::quality::tank_lifo_outflow(borrow!(volumes, len), borrow!(concs, len), out_volume));
export!("Time to a level in a tank, LIN. `out[0]` is the time, `out[1]` is 1 when an event exists, else 0 and `out[0]` is 0.", rm_fluidnetwork_tank_event_time_lin, rm_fluidnetwork_tank_event_time_lin_f32, (tank: tank, level: scalar, target: scalar, inflow: scalar, out: out2), fluid::tank_event::tank_event_time_lin(&tank_of(get!(tank)), level, target, inflow).map(event_pair));
export!("Time to a level in a curve tank, LIN. `out[0]` is the time, `out[1]` is 1 when an event exists, else 0 and `out[0]` is 0.", rm_fluidnetwork_curve_tank_event_time_lin, rm_fluidnetwork_curve_tank_event_time_lin_f32, (curve: pairs, curve_len: size, level: scalar, target: scalar, inflow: scalar, out: out2), fluid::tank_event::curve_tank_event_time_lin(borrow!(curve, curve_len), level, target, inflow).map(event_pair));
export!("Shortened step; `has_event` is 0 or 1 and event is ignored when 0.", rm_fluidnetwork_event_step, rm_fluidnetwork_event_step_f32, (dt: scalar, event: scalar, has_event: code, out: out), fluid::tank_event::event_step(dt, (has_event != 0).then_some(event)));
}
pub use part_five::*;
/// Remaining `.inp` sections, unit factors, conversion and writer; see docs/expansion/x32-remaining-inp-sections-pumps.md.
#[rustfmt::skip]
mod part_six {
use super::{fluid, Float, Error, input_error, Arena, mutable, slice, unit, RmFluidnetworkErrorDetail, run, put, finish, RmText, RmSlice, RmInpTables, RmInpOptions, RmInpPump, RmInpValve, RmInpTimes, RmJunction, RmFixedHead, RmTank, RmPipe, empty_pipe};
use fluid::inp_sections as sec;
fn utf8<'a>(bytes: &'a [u8], name: &'static str) -> Result<&'a str, Error> { core::str::from_utf8(bytes).map_err(|_| input_error(name, "must be UTF-8")) }
fn rt(s: &str) -> RmText { RmText { data: s.as_ptr(), len: s.len() } }
fn none() -> RmText { RmText { data: core::ptr::null(), len: 0 } }
fn pump_of<T: Float>(p: Option<sec::InpPump<'_, T>>) -> RmInpPump<T> {
    p.map_or(RmInpPump { found: 0, id: none(), node1: none(), node2: none(), curve: none(), has_power: 0, power: T::ZERO, speed: T::ZERO },
        |p| RmInpPump { found: 1, id: rt(p.id), node1: rt(p.node1), node2: rt(p.node2), curve: p.curve.map_or_else(none, rt), has_power: i32::from(p.power.is_some()), power: p.power.unwrap_or(T::ZERO), speed: p.speed })
}
fn valve_of<T: Float>(v: Option<sec::InpValve<'_, T>>) -> RmInpValve<T> {
    use sec::ValveKind::{Prv, Psv, Pbv, Fcv, Tcv, Gpv};
    v.map_or(RmInpValve { found: 0, id: none(), node1: none(), node2: none(), diameter: T::ZERO, kind: 0, setting: T::ZERO, minor_loss: T::ZERO },
        |v| RmInpValve { found: 1, id: rt(v.id), node1: rt(v.node1), node2: rt(v.node2), diameter: v.diameter,
            kind: match v.kind { Prv => 0, Psv => 1, Pbv => 2, Fcv => 3, Tcv => 4, Gpv => 5 }, setting: v.setting, minor_loss: v.minor_loss })
}
unsafe fn ids<'a>(src: RmSlice<RmText>, arena: &mut Arena<'a>) -> Result<&'a mut [&'a str], Error> {
    let dst = arena.take(src.len, "")?;
    // SAFETY: the export checked the pointer; the caller provides valid text records.
    let from = unsafe { slice(src.data.cast_const(), src.len) }?;
    for (a, b) in dst.iter_mut().zip(from) {
        // SAFETY: each record points to valid bytes of its length.
        *a = utf8(unsafe { slice(b.data, b.len) }?, "ids")?;
    }
    Ok(dst)
}
unsafe fn load<'a, T: Float>(t: RmInpTables<T>, arena: &mut Arena<'a>) -> Result<fluid::InpTables<'a, 'a, T>, Error> {
    macro_rules! copy { ($f:ident, $zero:expr, $conv:expr) => {{
        let dst = arena.take(t.$f.len, $zero)?;
        // SAFETY: the export checked the pointer; the caller provides valid arrays.
        let from = unsafe { slice(t.$f.data.cast_const(), t.$f.len) }?;
        for (a, b) in dst.iter_mut().zip(from) { *a = $conv(b)?; }
        dst
    }}; }
    // SAFETY: nested id arrays are valid for their lengths.
    let ji = unsafe { ids(t.junction_ids, arena) }?;
    // SAFETY: nested id arrays are valid for their lengths.
    let ri = unsafe { ids(t.reservoir_ids, arena) }?;
    // SAFETY: nested id arrays are valid for their lengths.
    let ti = unsafe { ids(t.tank_ids, arena) }?;
    // SAFETY: nested id arrays are valid for their lengths.
    let pi = unsafe { ids(t.pipe_ids, arena) }?;
    Ok(fluid::InpTables {
        junction_ids: ji, junctions: copy!(junctions, fluid::Junction { elevation: T::ZERO, demand: T::ZERO }, |b: &RmJunction<T>| Ok::<_, Error>(fluid::Junction { elevation: b.elevation, demand: b.demand })),
        reservoir_ids: ri, reservoirs: copy!(reservoirs, fluid::FixedHead { head: T::ZERO }, |b: &RmFixedHead<T>| Ok::<_, Error>(fluid::FixedHead { head: b.head })),
        tank_ids: ti, tanks: copy!(tanks, fluid::Tank { elevation: T::ZERO, init_level: T::ZERO, min_level: T::ZERO, max_level: T::ZERO, diameter: T::ZERO }, |b: &RmTank<T>| Ok::<_, Error>(fluid::Tank { elevation: b.elevation, init_level: b.init_level, min_level: b.min_level, max_level: b.max_level, diameter: b.diameter })),
        pipe_ids: pi, pipes: copy!(pipes, empty_pipe(), |b: &RmPipe<T>| if b.open != 0 && b.open != 1 { Err(input_error("pipes", "open must be 0 or 1")) } else {
            Ok(fluid::Pipe { start: b.start, end: b.end, length: b.length, diameter: b.diameter, roughness: b.roughness, minor_loss: b.minor_loss, open: b.open == 1 }) }),
    })
}
unsafe fn convert<T: Float>(units: i32, tables: RmInpTables<T>) -> Result<(), Error> {
    let units = unit(units)?;
    // SAFETY: the export checked the scratch pointer; the caller gives exclusive bytes.
    let mut arena = Arena { rest: unsafe { mutable(tables.scratch.data, tables.scratch.len) }? };
    // SAFETY: the export checked every nested pointer.
    let mut t = unsafe { load(tables, &mut arena) }?;
    sec::inp_convert_si(units, &mut t)?;
    macro_rules! back { ($f:ident, $conv:expr) => {{
        // SAFETY: output pointer checked by the export and valid for its length.
        let dst = unsafe { mutable(tables.$f.data, tables.$f.len) }?;
        for (a, b) in dst.iter_mut().zip(t.$f.iter().copied()) { *a = $conv(b); }
    }}; }
    back!(junctions, RmJunction::from); back!(reservoirs, RmFixedHead::from); back!(tanks, RmTank::from); back!(pipes, RmPipe::from);
    Ok(())
}
unsafe fn write<T: Float>(options: RmInpOptions, tables: RmInpTables<T>, out: &mut [u8]) -> Result<usize, Error> {
    let units = unit(options.units)?;
    let headloss = match options.headloss { 0 => fluid::HeadlossFormula::HazenWilliams, 1 => fluid::HeadlossFormula::DarcyWeisbach, 2 => fluid::HeadlossFormula::ChezyManning, _ => return Err(input_error("headloss", "unknown headloss code")) };
    // SAFETY: the export checked the scratch pointer; the caller gives exclusive bytes.
    let mut arena = Arena { rest: unsafe { mutable(tables.scratch.data, tables.scratch.len) }? };
    // SAFETY: the export checked every nested pointer.
    let t = unsafe { load(tables, &mut arena) }?;
    sec::inp_write(fluid::InpOptions { units, headloss }, &t, out)
}
export!("Read pattern `id` into `out` (capacity `out_len`); `count` gets the number of multipliers.", rm_fluidnetwork_inp_pattern_read, rm_fluidnetwork_inp_pattern_read_f32, (text: bytes, text_len: size, id: bytes, id_len: size, out: buffer, out_len: size, count: count), {
    sec::inp_pattern_read(utf8(borrow!(text, text_len), "text")?, utf8(borrow!(id, id_len), "id")?, borrow!(mut out, out_len))
});
export!("Read curve `id` into `out` pairs (capacity `out_len`); `count` gets the number of points.", rm_fluidnetwork_inp_curve_read, rm_fluidnetwork_inp_curve_read_f32, (text: bytes, text_len: size, id: bytes, id_len: size, out: pairs_out, out_len: size, count: count), {
    sec::inp_curve_read(utf8(borrow!(text, text_len), "text")?, utf8(borrow!(id, id_len), "id")?, borrow!(mut out, out_len))
});
export!("Read pump `index` of PUMPS; `out.found` is 0 when absent. Text fields point into the input.", rm_fluidnetwork_inp_pump_read, rm_fluidnetwork_inp_pump_read_f32, (text: bytes, text_len: size, index: size, out: pump_out), {
    sec::inp_pump_read(utf8(borrow!(text, text_len), "text")?, index).map(pump_of)
});
export!("Read valve `index` of VALVES; kind codes 0 PRV, 1 PSV, 2 PBV, 3 FCV, 4 TCV, 5 GPV.", rm_fluidnetwork_inp_valve_read, rm_fluidnetwork_inp_valve_read_f32, (text: bytes, text_len: size, index: size, out: valve_out), {
    sec::inp_valve_read(utf8(borrow!(text, text_len), "text")?, index).map(valve_of)
});
export!("Read TIMES in seconds.", rm_fluidnetwork_inp_times_read, rm_fluidnetwork_inp_times_read_f32, (text: bytes, text_len: size, out: times_out), {
    sec::inp_times_read(utf8(borrow!(text, text_len), "text")?).map(|t| RmInpTimes { duration: t.duration, hydraulic_step: t.hydraulic_step, pattern_step: t.pattern_step })
});
export!("Length factor in m per file length unit; flow unit codes 0 through 9.", rm_fluidnetwork_inp_length_factor, rm_fluidnetwork_inp_length_factor_f32, (units: code, out: out), Ok(sec::inp_length_factor(unit(units)?)));
export!("Pipe diameter factor in m per file diameter unit; flow unit codes 0 through 9.", rm_fluidnetwork_inp_diameter_factor, rm_fluidnetwork_inp_diameter_factor_f32, (units: code, out: out), Ok(sec::inp_diameter_factor(unit(units)?)));
export!("Convert whole tables to SI in place; scratch is as for `inp_read`.", rm_fluidnetwork_inp_convert_si, rm_fluidnetwork_inp_convert_si_f32, (units: code, tables: tables), {
    // SAFETY: all nested pointers checked; caller arrays and scratch are valid and disjoint.
    unsafe { convert(units, tables) }
});
export!("Write the six core sections as text; `written` gets the byte count.", rm_fluidnetwork_inp_write, rm_fluidnetwork_inp_write_f32, (options: inp_options, tables: tables, out: bytes_out, out_len: size, written: count), {
    let buf = borrow!(mut out, out_len);
    // SAFETY: all nested pointers checked; caller arrays and scratch are valid and disjoint.
    unsafe { write(options, tables, buf) }
});
}
pub use part_six::*;
/// Sparse solver, rounded Hazen-Williams and Colebrook-White loss; see docs/expansion/x33-sparse-solver-rounded-hazen.md.
#[rustfmt::skip]
mod part_seven {
use super::{fluid, RmFluidnetworkErrorDetail, run, put, finish, mutable, slice};
export!("Hazen-Williams loss in the rounded form and derivative.", rm_fluidnetwork_hazen_williams_loss_rhw, rm_fluidnetwork_hazen_williams_loss_rhw_f32, (q: scalar, length: scalar, diameter: scalar, c: scalar, out: out2), fluid::law_variants::hazen_williams_loss_rhw(q, length, diameter, c));
export!("Darcy-Weisbach loss with Colebrook-White and derivative.", rm_fluidnetwork_darcy_weisbach_loss_cw, rm_fluidnetwork_darcy_weisbach_loss_cw_f32, (q: scalar, length: scalar, diameter: scalar, roughness: scalar, viscosity: scalar, out: out2), fluid::law_variants::darcy_weisbach_loss_cw(q, length, diameter, roughness, viscosity));
export!("Sparse PCG solve of A x = b (CSR, SPD, Jacobi); n is the length of b and x; work holds 4 n values at least; x and work may change on failure; out gets the iterations.", rm_fluidnetwork_sparse_pcg_solve, rm_fluidnetwork_sparse_pcg_solve_f32, (row_ptr: indices, row_ptr_len: size, col: indices, val: input, nnz: size, b: input, n: size, x: buffer, work: buffer, work_len: size, tol: scalar, max_iter: size, out: count), {
    let stop = fluid::sparse::PcgStop { tol, max_iter };
    fluid::sparse::sparse_pcg_solve(borrow!(row_ptr, row_ptr_len), borrow!(col, nnz), borrow!(val, nnz), borrow!(b, n), borrow!(mut x, n), borrow!(mut work, work_len), stop)
});
}
pub use part_seven::*;
#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    use core::{mem::{offset_of, size_of}, ptr};
    #[test]
    fn text_exact_capacity_and_utf8_truncation() {
        // Given empty, exact-capacity and split-codepoint inputs, when copied,
        // then the bytes before and at the final nul match independent literals.
        assert_eq!(text::<0>("é"), []);
        assert_eq!(text::<1>("é"), [0]);
        assert_eq!(text::<4>("abc").map(|c| c.to_ne_bytes()[0]), *b"abc\0");
        assert_eq!(text::<4>("abcd").map(|c| c.to_ne_bytes()[0]), *b"abc\0");
        assert_eq!(text::<4>("aé").map(|c| c.to_ne_bytes()[0]), *b"a\xc3\xa9\0");
        assert_eq!(text::<3>("aé").map(|c| c.to_ne_bytes()[0]), *b"a\0\0");
        assert_eq!(text::<3>("€").map(|c| c.to_ne_bytes()[0]), [0; 3]);
    }
    macro_rules! emitter_test {
        ($test:ident, $t:ty, $call:ident, $fixture:literal) => {
            #[test]
            fn $test() {
                let (c, e, p) = include_str!($fixture).lines()
                    .filter(|line| line.starts_with("emitter_flow\t") && line.split('\t').nth(2) == Some("-"))
                    .map(|line| {
                        let mut args = line.split('\t').nth(1).unwrap().split(',').skip(1).map(|s| s.parse::<$t>().unwrap());
                        (args.next().unwrap(), args.next().unwrap(), args.next().unwrap())
                    }).find(|(c, _, p)| *c > 0.0 && *p > 0.0).unwrap();
                let expected = ricemath_fluid_network::emitter_flow(c, e, p).unwrap();
                let mut out = [99.0; 2];
                let mut detail = fault_of(&Error::Parse { line: 1, reason: "old" }, &[]).detail();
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
                assert_eq!(out.map(<$t>::to_bits), sentinel.map(<$t>::to_bits));
            }
        };
    }
    emitter_test!(emitter_f64, f64, rm_fluidnetwork_emitter_flow, "../../tests/fixtures/values.tsv");
    emitter_test!(emitter_f32, f32, rm_fluidnetwork_emitter_flow_f32, "../../tests/fixtures/values_f32.tsv");
    macro_rules! precision_tests {
        ($test:ident, $t:ty, $values:literal, $explicit:literal, $colebrook:literal, $d:tt, $($alias:ident = $name:ident),+) => {
            mod $test {
                use super::*;
                unsafe extern "C" fn loss(_:usize,q:$t,out:*mut $t,_:*mut c_void) {
                    // SAFETY: the solver supplies storage for two callback values.
                    unsafe { out.cast::<[$t;2]>().write([q,1.0]) };
                }
                unsafe extern "C" fn bad_loss(_:usize,_:$t,out:*mut $t,_:*mut c_void) {
                    // SAFETY: solver provides writable storage for two values.
                    unsafe { out.cast::<[$t;2]>().write([<$t>::NAN,1.0]) };
                }
                fn args(source: &str, name: &str, skip: usize) -> [$t; 7] {
                    let line = source.lines().find(|s| s.split('\t').next() == Some(name) && s.split('\t').nth(2) == Some("-")).unwrap();
                    let mut out = [0.0; 7];
                    for (v, s) in out.iter_mut().zip(line.split('\t').nth(1).unwrap().split(',').skip(skip)) { *v = s.parse().unwrap(); } out
                }
                #[test]
                fn calls() {
                $(use super::$name as $alias;)+
                let mut detail = RmFluidnetworkErrorDetail::default();
                macro_rules! check {
                    ($d f:ident, $d expected:expr, [$d($d a:expr),*], $d init:expr, $d bits:expr) => {{
                        let mut out = $d init;
                        // SAFETY: live disjoint output and optional detail storage.
                        assert_eq!(unsafe { $d f($d($d a,)* &raw mut out, &raw mut detail) }, 0);
                        assert_eq!(($d bits)(out), ($d bits)($d expected)); assert_eq!(detail, RmFluidnetworkErrorDetail::default());
                        // SAFETY: null output is rejected before computation.
                        let code = unsafe { $d f($d($d a,)* ptr::null_mut(), &raw mut detail) };
                        assert_eq!(code,6+256*i32::try_from([$d(stringify!($d a)),*].len()+1).unwrap()); assert_eq!(detail.field, text("out")); assert_eq!(detail.reason,text("the pointer is null"));
                        // SAFETY: null output and null optional detail are checked without dereferencing.
                        assert_eq!(unsafe { $d f($d($d a,)* ptr::null_mut(),ptr::null_mut()) },code);
                        // SAFETY: a null detail is supported.
                        assert_eq!(unsafe { $d f($d($d a,)* &raw mut out, ptr::null_mut()) }, 0);
                    }};
                }
                let vector = |v: [$t; 2]| v.map(<$t>::to_bits); let scalar = <$t>::to_bits;
                let a = args(include_str!($values), "pressure_demand", 1); check!(pressure, fluid::pressure_demand(a[0],a[1],a[2],a[3],a[4]).unwrap(), [a[0],a[1],a[2],a[3],a[4]], [99.0;2], vector);
                let a = args(include_str!($values), "reynolds", 0); check!(reynolds, fluid::reynolds(a[0],a[1],a[2]).unwrap(), [a[0],a[1],a[2]], 99.0, scalar);
                let a = args(include_str!($values), "darcy_friction_factor", 0); check!(friction, fluid::darcy_friction_factor(a[0],a[1]).unwrap(), [a[0],a[1]], 99.0, scalar);
                let a = args(include_str!($values), "darcy_weisbach_loss", 1); check!(darcy, fluid::darcy_weisbach_loss(a[0],a[1],a[2],a[3],a[4]).unwrap(), [a[0],a[1],a[2],a[3],a[4]], [99.0;2], vector);
                let a = args(include_str!($colebrook), "colebrook_friction_factor", 1); check!(colebrook, fluid::darcy::colebrook_friction_factor(a[0],a[1]).unwrap(), [a[0],a[1]], [99.0;2], vector);
                let a = args(include_str!($explicit), "churchill_friction_factor", 0); check!(churchill, fluid::darcy::churchill_friction_factor(a[0],a[1]).unwrap(), [a[0],a[1]], 99.0, scalar);
                let a = args(include_str!($explicit), "haaland_friction_factor", 0); check!(haaland, fluid::darcy::haaland_friction_factor(a[0],a[1]).unwrap(), [a[0],a[1]], 99.0, scalar);
                let a = args(include_str!($values), "hazen_williams_resistance", 0); check!(resistance, fluid::hazen_williams_resistance(a[0],a[1],a[2]).unwrap(), [a[0],a[1],a[2]], 99.0, scalar);
                let a = args(include_str!($values), "hazen_williams_loss", 1); check!(hazen, fluid::hazen_williams_loss(a[0],a[1],a[2],a[3]).unwrap(), [a[0],a[1],a[2],a[3]], [99.0;2], vector);
                for (code, u) in (0_i32..).zip(unit_codes()) { check!(factor, fluid::flow_unit_factor::<$t>(u), [code], 99.0, scalar); }
                check!(length, fluid::work_len(1,1), [1,1], 99_usize, |v:usize| v);
                macro_rules! failure {
                    ($d f:ident, [$d($d a:expr),*], $d init:expr, $d error:expr, $d params:expr) => {{
                        let expected = fault_of(&$d error, $d params).detail(); let mut out = $d init; let before = out;
                        // SAFETY: live disjoint outputs, checked error input.
                        assert_eq!(unsafe { $d f($d($d a,)* &raw mut out, &raw mut detail) }, expected.code);
                        assert_eq!(detail, expected); assert_eq!(out, before);
                        // SAFETY: null optional detail is valid.
                        assert_eq!(unsafe { $d f($d($d a,)* &raw mut out, ptr::null_mut()) }, expected.code); assert_eq!(out, before);
                    }};
                }
                failure!(pressure, [-1.0,0.0,1.0,0.5,0.5], [99.0;2], fluid::pressure_demand::<$t>(-1.0,0.0,1.0,0.5,0.5).unwrap_err(), &[&["required"]]);
                failure!(reynolds, [0.0,0.0,1.0], 99.0, fluid::reynolds::<$t>(0.0,0.0,1.0).unwrap_err(), &[&["q"],&["diameter"]]);
                failure!(hazen, [0.0,-1.0,1.0,1.0], [99.0;2], fluid::hazen_williams_loss::<$t>(0.0,-1.0,1.0,1.0).unwrap_err(), &[&["q"],&["length"]]);
                failure!(factor, [-1], 99.0, input_error("units","unknown flow unit code"), &[&["units"]]);
                let text = include_str!("../../tests/fixtures/net_1.inp"); let counts = fluid::inp_counts(text).unwrap();
                check!(count, RmInpCounts::from(counts), [text.as_ptr(),text.len()], RmInpCounts::from(counts), |v:RmInpCounts| (v.junctions,v.reservoirs,v.tanks,v.pipes));
                let fixture_text=include_str!("../../tests/fixtures/net_2.inp"); let (mut cji,mut cfi,mut cpi)=(["";1],["";1],["";1]);
                let mut cj=[fluid::Junction {elevation:0.0,demand:0.0}]; let mut cf=[fluid::FixedHead {head:0.0}]; let mut cp=[empty_pipe::<$t>()];
                let expected_options=fluid::inp_read(fixture_text,&mut fluid::InpTables {junction_ids:&mut cji,junctions:&mut cj,reservoir_ids:&mut cfi,reservoirs:&mut cf,tank_ids:&mut [],tanks:&mut [],pipe_ids:&mut cpi,pipes:&mut cp}).unwrap();
                let mut scratch_bytes = [0_u8;8192]; let scratch = RmSlice { data:scratch_bytes.as_mut_ptr(),len:scratch_bytes.len() };
                let mut a = [cp[0].length]; let mut b = [cf[0].head]; let (mut aa,mut bb)=(a,b); fluid::linalg::ldlt_solve(&mut aa,&mut bb).unwrap();
                // SAFETY: disjoint valid arrays and scratch.
                assert_eq!(unsafe { ldlt(a.as_mut_ptr(),a.len(),b.as_mut_ptr(),b.len(),scratch,&raw mut detail) },0); assert_eq!(a.map(scalar),aa.map(scalar)); assert_eq!(b.map(scalar),bb.map(scalar));
                a.fill(-1.0); let before=(a,b);
                // SAFETY: disjoint valid arrays and scratch; singular input is checked.
                assert_eq!(unsafe { ldlt(a.as_mut_ptr(),a.len(),b.as_mut_ptr(),b.len(),scratch,&raw mut detail) },2); assert_eq!((a,b),before); assert_eq!(detail,fault_of(&Error::Singular {junction:0},&[]).detail());
                let mut j=cj.map(RmJunction::from); let mut f=cf.map(RmFixedHead::from); let mut p=cp.map(RmPipe::from);
                let net=RmNetwork {junctions:RmSlice {data:j.as_mut_ptr(),len:1},fixed:RmSlice {data:f.as_mut_ptr(),len:1},pipes:RmSlice {data:p.as_mut_ptr(),len:1},scratch};
                let (mut work,mut heads,mut flows)=([0.0;4],[99.0],[99.0]); let options=RmOptions {tolerance:Float::sqrt(<$t as Float>::EPSILON),max_iterations:100};
                let mut stats=RmStats {iterations:0,change:99.0};
                // SAFETY: callback and all disjoint input/output buffers meet the ABI contract.
                assert_eq!(unsafe { solve(net,Some(loss),ptr::null_mut(),options,work.as_mut_ptr(),4,heads.as_mut_ptr(),1,flows.as_mut_ptr(),1,&raw mut stats,&raw mut detail) },0);
                let core=fluid::Network {junctions:&cj,fixed:&cf,pipes:&cp}; let (mut w,mut h,mut q)=([0.0;4],[0.0],[0.0]); let want=fluid::gga_solve(&core,|_,q| Ok([q,1.0]),&fluid::Options::standard(),&mut w,&mut h,&mut q).unwrap();
                assert_eq!((heads.map(scalar),flows.map(scalar),stats.iterations,scalar(stats.change)),(h.map(scalar),q.map(scalar),want.iterations,scalar(want.change)));
                // SAFETY: all pointers are valid and disjoint.
                assert_eq!(unsafe { slices(net,work.as_ptr(),4,heads.as_ptr(),1,flows.as_ptr(),1,&raw mut detail) },0);
                // SAFETY: shortened work is a checked error.
                assert_eq!(unsafe { slices(net,work.as_ptr(),0,heads.as_ptr(),1,flows.as_ptr(),1,&raw mut detail) },513); assert_eq!(detail.field,super::text("work")); assert_eq!(detail.reason,super::text("must hold at least work_len values"));
                let before=(heads,flows,stats.iterations,stats.change.to_bits());
                // SAFETY: callback deliberately returns NaN; all storage remains valid.
                assert_eq!(unsafe { solve(net,Some(bad_loss),ptr::null_mut(),options,work.as_mut_ptr(),4,heads.as_mut_ptr(),1,flows.as_mut_ptr(),1,&raw mut stats,&raw mut detail) },513);
                assert_eq!(detail,fault_of(&input_error("loss","callback values must be finite"),&[&["net"],&["loss"]]).detail()); assert_eq!((heads,flows,stats.iterations,stats.change.to_bits()),before);
                // SAFETY: null out is rejected at its C argument position.
                assert_eq!(unsafe { solve(net,Some(loss),ptr::null_mut(),options,work.as_mut_ptr(),4,heads.as_mut_ptr(),1,flows.as_mut_ptr(),1,ptr::null_mut(),ptr::null_mut()) },2822);
                // SAFETY: null work is checked before any buffers are borrowed.
                assert_eq!(unsafe { slices(net,ptr::null(),4,heads.as_ptr(),1,flows.as_ptr(),1,ptr::null_mut()) },518);
                // SAFETY: null matrix is checked before any buffers are borrowed.
                assert_eq!(unsafe { ldlt(ptr::null_mut(),1,b.as_mut_ptr(),1,scratch,ptr::null_mut()) },262);
                let mut ji=[RmText {data:ptr::null(),len:0};1]; let mut ri=ji; let mut ti=[RmText {data:ptr::null(),len:0};0]; let mut pi=ji; let mut tanks=[RmTank {elevation:0.0,init_level:0.0,min_level:0.0,max_level:0.0,diameter:1.0};0];
                let tables=RmInpTables {junction_ids:RmSlice {data:ji.as_mut_ptr(),len:1},junctions:net.junctions,reservoir_ids:RmSlice {data:ri.as_mut_ptr(),len:1},reservoirs:net.fixed,tank_ids:RmSlice {data:ti.as_mut_ptr(),len:0},tanks:RmSlice {data:tanks.as_mut_ptr(),len:0},pipe_ids:RmSlice {data:pi.as_mut_ptr(),len:1},pipes:net.pipes,scratch};
                let text=fixture_text; let mut parsed=RmInpOptions {units:-1,headloss:-1};
                // SAFETY: tables are disjoint with scratch and text.
                assert_eq!(unsafe { read(text.as_ptr(),text.len(),tables,&raw mut parsed,&raw mut detail) },0); let want=RmInpOptions::from(expected_options); assert_eq!((parsed.units,parsed.headloss),(want.units,want.headloss)); assert_eq!([j[0].elevation,j[0].demand,f[0].head,p[0].length,p[0].diameter,p[0].roughness,p[0].minor_loss].map(scalar),[cj[0].elevation,cj[0].demand,cf[0].head,cp[0].length,cp[0].diameter,cp[0].roughness,cp[0].minor_loss].map(scalar)); assert_eq!((p[0].start,p[0].end,p[0].open),(cp[0].start,cp[0].end,i32::from(cp[0].open))); assert_eq!((ji[0].data,ji[0].len,ri[0].data,ri[0].len,pi[0].data,pi[0].len),(cji[0].as_ptr(),cji[0].len(),cfi[0].as_ptr(),cfi[0].len(),cpi[0].as_ptr(),cpi[0].len()));
                // SAFETY: null result and optional detail are handled before parsing or table writes.
                assert_eq!(unsafe { read(text.as_ptr(),text.len(),tables,ptr::null_mut(),ptr::null_mut()) },1030);
                let before=(j[0].demand.to_bits(),p[0].length.to_bits(),parsed.units,parsed.headloss); let invalid="[JUNCTIONS]\nJ bad\n[RESERVOIRS]\nR 1\n[PIPES]\nP R J 1 1 1\n";
                // SAFETY: invalid text is checked; all outputs and scratch remain valid.
                assert_eq!(unsafe { read(invalid.as_ptr(),invalid.len(),tables,&raw mut parsed,&raw mut detail) },5); assert_eq!(detail,fault_of(&Error::Parse {line:2,reason:"bad number"},&[]).detail()); assert_eq!((j[0].demand.to_bits(),p[0].length.to_bits(),parsed.units,parsed.headloss),before);
                // SAFETY: null optional detail is supported on failure.
                assert_eq!(unsafe { read(invalid.as_ptr(),invalid.len(),tables,&raw mut parsed,ptr::null_mut()) },5);
                }
                #[test]
                fn layouts() {
                assert_eq!((size_of::<RmJunction<$t>>(),offset_of!(RmJunction<$t>,demand)),(2*size_of::<$t>(),size_of::<$t>())); assert_eq!((size_of::<RmFixedHead<$t>>(),offset_of!(RmFixedHead<$t>,head)),(size_of::<$t>(),0));
                assert_eq!(size_of::<RmTank<$t>>(),5*size_of::<$t>()); assert_eq!([offset_of!(RmTank<$t>,elevation),offset_of!(RmTank<$t>,init_level),offset_of!(RmTank<$t>,min_level),offset_of!(RmTank<$t>,max_level),offset_of!(RmTank<$t>,diameter)],[0,size_of::<$t>(),2*size_of::<$t>(),3*size_of::<$t>(),4*size_of::<$t>()]);
                assert_eq!([offset_of!(RmPipe<$t>,start),offset_of!(RmPipe<$t>,end),offset_of!(RmPipe<$t>,length),offset_of!(RmPipe<$t>,diameter),offset_of!(RmPipe<$t>,roughness),offset_of!(RmPipe<$t>,minor_loss),offset_of!(RmPipe<$t>,open)],[0,size_of::<usize>(),2*size_of::<usize>(),2*size_of::<usize>()+size_of::<$t>(),2*size_of::<usize>()+2*size_of::<$t>(),2*size_of::<usize>()+3*size_of::<$t>(),2*size_of::<usize>()+4*size_of::<$t>()]); assert_eq!(size_of::<RmPipe<$t>>(),(2*size_of::<usize>()+4*size_of::<$t>()+4).next_multiple_of(core::mem::align_of::<RmPipe<$t>>()));
                assert_eq!(size_of::<RmStats<$t>>(),size_of::<usize>()+size_of::<$t>().max(size_of::<usize>())); assert_eq!(offset_of!(RmStats<$t>,iterations),0); assert_eq!(offset_of!(RmStats<$t>,change),size_of::<usize>());
            }
            }
        };
    }
    precision_tests!(part_two_f64, f64, "../../tests/fixtures/values.tsv", "../../tests/data/friction_explicit.tsv", "../../tests/data/colebrook.tsv", $, pressure=rm_fluidnetwork_pressure_demand, reynolds=rm_fluidnetwork_reynolds, friction=rm_fluidnetwork_darcy_friction_factor, darcy=rm_fluidnetwork_darcy_weisbach_loss, colebrook=rm_fluidnetwork_colebrook_friction_factor, churchill=rm_fluidnetwork_churchill_friction_factor, haaland=rm_fluidnetwork_haaland_friction_factor, resistance=rm_fluidnetwork_hazen_williams_resistance, hazen=rm_fluidnetwork_hazen_williams_loss, factor=rm_fluidnetwork_flow_unit_factor, length=rm_fluidnetwork_work_len, count=rm_fluidnetwork_inp_counts, ldlt=rm_fluidnetwork_ldlt_solve, solve=rm_fluidnetwork_gga_solve, slices=rm_fluidnetwork_check_slices, read=rm_fluidnetwork_inp_read);
    precision_tests!(part_two_f32, f32, "../../tests/fixtures/values_f32.tsv", "../../tests/data/friction_explicit_f32.tsv", "../../tests/data/colebrook_f32.tsv", $, pressure=rm_fluidnetwork_pressure_demand_f32, reynolds=rm_fluidnetwork_reynolds_f32, friction=rm_fluidnetwork_darcy_friction_factor_f32, darcy=rm_fluidnetwork_darcy_weisbach_loss_f32, colebrook=rm_fluidnetwork_colebrook_friction_factor_f32, churchill=rm_fluidnetwork_churchill_friction_factor_f32, haaland=rm_fluidnetwork_haaland_friction_factor_f32, resistance=rm_fluidnetwork_hazen_williams_resistance_f32, hazen=rm_fluidnetwork_hazen_williams_loss_f32, factor=rm_fluidnetwork_flow_unit_factor_f32, length=rm_fluidnetwork_work_len_f32, count=rm_fluidnetwork_inp_counts_f32, ldlt=rm_fluidnetwork_ldlt_solve_f32, solve=rm_fluidnetwork_gga_solve_f32, slices=rm_fluidnetwork_check_slices_f32, read=rm_fluidnetwork_inp_read_f32);
    macro_rules! ok3 {
        ($f:ident, $expected:expr, [$($a:expr),*], $init:expr, $bits:expr) => {{
            let mut detail = fault_of(&Error::Parse { line: 1, reason: "old" }, &[]).detail(); let mut out = $init;
            // SAFETY: live disjoint output and detail storage; inputs outlive the call.
            assert_eq!(unsafe { $f($($a,)* &raw mut out, &raw mut detail) }, 0);
            assert_eq!($bits(out), $bits($expected)); assert_eq!(detail, RmFluidnetworkErrorDetail::default());
            // SAFETY: a null output is rejected before any input is read.
            let code = unsafe { $f($($a,)* ptr::null_mut(), &raw mut detail) };
            assert_eq!(code, 6 + 256 * i32::try_from([$(stringify!($a)),*].len() + 1).unwrap()); assert_eq!((detail.code, detail.field, detail.reason), (code, text("out"), text("the pointer is null")));
            // SAFETY: a null output and a null detail are checked without a write.
            assert_eq!(unsafe { $f($($a,)* ptr::null_mut(), ptr::null_mut()) }, code);
            // SAFETY: a null detail is permitted.
            assert_eq!(unsafe { $f($($a,)* &raw mut out, ptr::null_mut()) }, 0);
        }};
    }
    macro_rules! fail3 {
        ($f:ident, [$($a:expr),*], $init:expr, $error:expr, $params:expr, $field:literal) => {{
            let expected = fault_of(&$error, $params).detail(); let mut out = $init; let before = out; let mut detail = RmFluidnetworkErrorDetail::default();
            // SAFETY: live disjoint output and detail storage; the input is a checked error.
            assert_eq!(unsafe { $f($($a,)* &raw mut out, &raw mut detail) }, expected.code);
            assert_eq!((detail, out), (expected, before)); assert_eq!(detail.field, text($field)); assert_ne!(detail.reason, text(""));
            // SAFETY: a null detail is permitted.
            assert_eq!(unsafe { $f($($a,)* &raw mut out, ptr::null_mut()) }, expected.code); assert_eq!(out, before);
        }};
    }
    macro_rules! part_three_tests {
        ($test:ident, $t:ty, $values:literal, $inverse:literal, $curves:literal, $times:literal, $($alias:ident = $name:ident),+) => {
            mod $test {
                use super::*;
                $(use super::$name as $alias;)+
                fn load(source: &str, name: &str) -> ([$t; 64], usize) {
                    let line = source.lines().find(|s| s.split('\t').next() == Some(name) && s.split('\t').nth(2) == Some("-")).unwrap();
                    let (mut out, mut len) = ([0.0; 64], 0);
                    for (v, s) in out.iter_mut().zip(line.split('\t').nth(1).unwrap().split(',')) { *v = s.parse().unwrap(); len += 1; } (out, len)
                }
                fn slice_of<T>(data: *mut T, len: usize) -> RmSlice<T> { RmSlice { data, len } }
                fn int(v: $t) -> usize { (0_u8..=255).find(|i| <$t>::from(*i).to_bits() == v.to_bits()).map_or(0, usize::from) }
                fn pairs(a: &[$t; 64], n: usize) -> [[$t; 2]; 8] {
                    let mut out = [[0.0; 2]; 8];
                    for (p, c) in out.iter_mut().zip(a.get(1..).unwrap().chunks_exact(2).take(n)) { *p = [c[0], c[1]]; } out
                }
                fn pipes(a: &[$t; 64]) -> (fluid::Pipe<$t>, RmPipe<$t>) {
                    let p = fluid::Pipe { start: 0, end: 1, length: a[4], diameter: a[5], roughness: a[6], minor_loss: a[7], open: true }; (p, RmPipe::from(p))
                }
                #[test]
                fn calls() {
                    let (vector2, vector3, scalar) = (|v: [$t; 2]| v.map(<$t>::to_bits), |v: [$t; 3]| v.map(<$t>::to_bits), <$t>::to_bits);
                    let values = include_str!($values);
                    let (a, _) = load(values, "manning_loss"); ok3!(manning, fluid::manning_loss(a[1], a[2], a[3], a[4]).unwrap(), [a[1], a[2], a[3], a[4]], [99.0; 2], vector2);
                    fail3!(manning, [a[1], a[2], 0.0, a[4]], [99.0; 2], fluid::manning_loss::<$t>(a[1], a[2], 0.0, a[4]).unwrap_err(), &[&["q"], &["length"], &["diameter"], &["n"]], "diameter");
                    let (a, _) = load(values, "minor_loss"); ok3!(minor, fluid::minor_loss(a[1], a[2], a[3]).unwrap(), [a[1], a[2], a[3]], [99.0; 2], vector2);
                    fail3!(minor, [a[1], a[2], -1.0], [99.0; 2], fluid::minor_loss::<$t>(a[1], a[2], -1.0).unwrap_err(), &[&["q"], &["diameter"], &["k"]], "k");
                    let (a, _) = load(values, "pipe_loss"); let (core_pipe, c_pipe) = pipes(&a);
                    let kind = if a[1] > 1.5 { 2 } else { i32::from(a[1] > 0.5) };
                    let law = match kind { 0 => fluid::Law::HazenWilliams, 1 => fluid::Law::DarcyWeisbach { viscosity: a[2] }, _ => fluid::Law::ChezyManning };
                    let c_law = RmLaw { kind, viscosity: a[2] };
                    ok3!(pipe, fluid::pipe_loss(law, &core_pipe, a[3]).unwrap(), [c_law, &raw const c_pipe, a[3]], [99.0; 2], vector2);
                    let bad = RmLaw { kind: 1, viscosity: 0.0 };
                    fail3!(pipe, [bad, &raw const c_pipe, a[3]], [99.0; 2], fluid::pipe_loss(fluid::Law::DarcyWeisbach { viscosity: 0.0 }, &core_pipe, a[3]).unwrap_err(), &[&["law", "viscosity"], &["pipe"], &["q"]], "law");
                    let unknown = RmLaw { kind: 9, viscosity: a[2] };
                    fail3!(pipe, [unknown, &raw const c_pipe, a[3]], [99.0; 2], input_error("law", "unknown law code"), &[&["law", "viscosity"], &["pipe"], &["q"]], "law");
                    let (a, _) = load(values, "pump_curve_one_point"); ok3!(one, fluid::pump_curve_one_point(a[1], a[2]).unwrap(), [a[1], a[2]], [99.0; 3], vector3);
                    fail3!(one, [-1.0, a[2]], [99.0; 3], fluid::pump_curve_one_point::<$t>(-1.0, a[2]).unwrap_err(), &[&["flow"], &["head"]], "flow");
                    let (a, _) = load(values, "pump_curve_three_points"); let points = [[a[1], a[2]], [a[3], a[4]], [a[5], a[6]]];
                    ok3!(three, fluid::pump_curve_three_points(points).unwrap(), [&raw const points], [99.0; 3], vector3);
                    let (a, _) = load(values, "pump_gain"); let curve = [a[1], a[2], a[3]];
                    ok3!(gain, fluid::pump_gain(curve, a[4], a[5]).unwrap(), [&raw const curve, a[4], a[5]], [99.0; 2], vector2);
                    let (a, _) = load(include_str!($inverse), "pump_flow_at_head"); let curve = [a[1], a[2], a[3]];
                    ok3!(inverse, fluid::pump::pump_flow_at_head(curve, a[4], a[5]).unwrap(), [&raw const curve, a[4], a[5]], [99.0; 2], vector2);
                    let (a, _) = load(values, "tank_area"); let tank = fluid::Tank { elevation: a[0], init_level: a[1], min_level: a[2], max_level: a[3], diameter: a[4] }; let c_tank = RmTank::from(tank);
                    ok3!(area, fluid::tank_area(&tank).unwrap(), [&raw const c_tank], 99.0, scalar);
                    let thin = RmTank { diameter: 0.0, ..c_tank }; let core_thin = fluid::Tank { diameter: 0.0, ..tank };
                    fail3!(area, [&raw const thin], 99.0, fluid::tank_area(&core_thin).unwrap_err(), &[&["tank", "elevation", "init_level", "min_level", "max_level", "diameter"]], "diameter");
                    let (a, _) = load(values, "tank_volume"); let tank = fluid::Tank { elevation: a[0], init_level: a[1], min_level: a[2], max_level: a[3], diameter: a[4] }; let c_tank = RmTank::from(tank);
                    ok3!(volume, fluid::tank_volume(&tank, a[5]).unwrap(), [&raw const c_tank, a[5]], 99.0, scalar);
                    let (a, _) = load(values, "tank_step"); let tank = fluid::Tank { elevation: a[0], init_level: a[1], min_level: a[2], max_level: a[3], diameter: a[4] }; let c_tank = RmTank::from(tank);
                    ok3!(step, fluid::tank_step(&tank, a[5], a[6], a[7]).unwrap(), [&raw const c_tank, a[5], a[6], a[7]], 99.0, scalar);
                    let (a, len) = load(values, "pattern_factor"); let (factors, n) = (a.get(1..len - 2).unwrap(), len - 3);
                    ok3!(pattern, fluid::pattern_factor(factors, a[len - 2], a[len - 1]).unwrap(), [factors.as_ptr(), n, a[len - 2], a[len - 1]], 99.0, scalar);
                    let (a, len) = load(include_str!($curves), "curve_tank_volume"); let (c, n) = (pairs(&a, (len - 2) / 2), (len - 2) / 2);
                    ok3!(curve_volume, fluid::tank::curve_tank_volume(c.get(..n).unwrap(), a[len - 1]).unwrap(), [c.as_ptr(), n, a[len - 1]], 99.0, scalar);
                    fail3!(curve_volume, [c.as_ptr(), 0_usize, a[len - 1]], 99.0, fluid::tank::curve_tank_volume::<$t>(&[], a[len - 1]).unwrap_err(), &[&["curve"], &["curve_len"], &["level"]], "curve");
                    let (a, len) = load(include_str!($curves), "curve_tank_level"); let (c, n) = (pairs(&a, (len - 2) / 2), (len - 2) / 2);
                    ok3!(curve_level, fluid::tank::curve_tank_level(c.get(..n).unwrap(), a[len - 1]).unwrap(), [c.as_ptr(), n, a[len - 1]], 99.0, scalar);
                    let (a, _) = load(include_str!($times), "tank_fill_time"); let tank = fluid::Tank { elevation: a[0], init_level: a[1], min_level: a[2], max_level: a[3], diameter: a[4] }; let c_tank = RmTank::from(tank);
                    ok3!(fill, fluid::tank::tank_fill_time(&tank, a[5], a[6]).unwrap(), [&raw const c_tank, a[5], a[6]], 99.0, scalar);
                    let (a, len) = load(include_str!($times), "curve_tank_fill_time"); let (c, n) = (pairs(&a, (len - 3) / 2), (len - 3) / 2);
                    ok3!(curve_fill, fluid::tank::curve_tank_fill_time(c.get(..n).unwrap(), a[len - 2], a[len - 1]).unwrap(), [c.as_ptr(), n, a[len - 2], a[len - 1]], 99.0, scalar);
                    let (a, len) = load(include_str!($times), "curve_tank_step"); let (c, n) = (pairs(&a, (len - 4) / 2), (len - 4) / 2);
                    ok3!(curve_step, fluid::tank::curve_tank_step(c.get(..n).unwrap(), a[len - 3], a[len - 2], a[len - 1]).unwrap(), [c.as_ptr(), n, a[len - 3], a[len - 2], a[len - 1]], 99.0, scalar);
                }
                #[test]
                fn eps() {
                    let (a, _) = load(include_str!($values), "eps_run"); let (nj, nr, nt, np, steps, npat) = (int(a[2]), int(a[3]), int(a[4]), int(a[5]), int(a[6]), int(a[9]));
                    let mut off = 10; let mut take = |n: usize| { let s = a.get(off..off + n).unwrap(); off += n; s };
                    let (mut js, mut rs, mut ts, mut ps, mut pat) = ([fluid::Junction { elevation: 0.0, demand: 0.0 }; 4], [fluid::FixedHead { head: 0.0 }; 2], [fluid::Tank { elevation: 0.0, init_level: 0.0, min_level: 0.0, max_level: 0.0, diameter: 1.0 }; 2], [empty_pipe::<$t>(); 8], [0.0; 8]);
                    for (d, c) in js.iter_mut().zip(take(2 * nj).chunks_exact(2)) { *d = fluid::Junction { elevation: c[0], demand: c[1] }; }
                    for (d, c) in rs.iter_mut().zip(take(nr)) { *d = fluid::FixedHead { head: *c }; }
                    for (d, c) in ts.iter_mut().zip(take(5 * nt).chunks_exact(5)) { *d = fluid::Tank { elevation: c[0], init_level: c[1], min_level: c[2], max_level: c[3], diameter: c[4] }; }
                    for (d, c) in ps.iter_mut().zip(take(7 * np).chunks_exact(7)) { *d = fluid::Pipe { start: int(c[0]), end: int(c[1]), length: c[2], diameter: c[3], roughness: c[4], minor_loss: c[5], open: c[6] > 0.5 }; }
                    for (d, c) in pat.iter_mut().zip(take(npat)) { *d = *c; }
                    let model = fluid::EpsModel { junctions: js.get(..nj).unwrap(), reservoirs: rs.get(..nr).unwrap(), tanks: ts.get(..nt).unwrap(), pipes: ps.get(..np).unwrap(), law: fluid::Law::HazenWilliams, pattern: pat.get(..npat).unwrap(), pattern_step: a[8], hydraulic_step: a[7], steps };
                    let o = fluid::Options::<$t>::standard(); let c_options = RmOptions { tolerance: o.tolerance, max_iterations: o.max_iterations };
                    let core = |steps: usize, h: &mut [$t; 64], f: &mut [$t; 64], l: &mut [$t; 64]| {
                        let (mut work, mut jb, mut fb) = ([0.0; 64], [fluid::Junction { elevation: 0.0, demand: 0.0 }; 4], [fluid::FixedHead { head: 0.0 }; 4]);
                        fluid::eps_run(&fluid::EpsModel { steps, ..model }, &o, fluid::EpsBuffers { work: &mut work, junctions: jb.get_mut(..nj).unwrap(), fixed: fb.get_mut(..nr + nt).unwrap() },
                            fluid::EpsResults { heads: h.get_mut(..steps * nj).unwrap(), flows: f.get_mut(..steps * np).unwrap(), levels: l.get_mut(..(steps + 1) * nt).unwrap() })
                    };
                    let (mut eh, mut ef, mut el) = ([99.0; 64], [99.0; 64], [99.0; 64]); core(steps, &mut eh, &mut ef, &mut el).unwrap();
                    let (mut rj, mut rr, mut rt, mut rp, mut pt) = (js.map(RmJunction::from), rs.map(RmFixedHead::from), ts.map(RmTank::from), ps.map(RmPipe::from), pat);
                    let c_model = RmEpsModel { junctions: slice_of(rj.as_mut_ptr(), nj), reservoirs: slice_of(rr.as_mut_ptr(), nr), tanks: slice_of(rt.as_mut_ptr(), nt), pipes: slice_of(rp.as_mut_ptr(), np), law: RmLaw { kind: 0, viscosity: 0.0 }, pattern: slice_of(pt.as_mut_ptr(), npat), pattern_step: a[8], hydraulic_step: a[7], steps };
                    let (mut work, mut bytes, mut detail) = ([0.0; 64], [0_u8; 8192], fault_of(&Error::Parse { line: 1, reason: "old" }, &[]).detail());
                    let (mut ch, mut cf, mut cl) = ([99.0; 64], [99.0; 64], [99.0; 64]);
                    let buffers = RmEpsBuffers { work: slice_of(work.as_mut_ptr(), 64), scratch: slice_of(bytes.as_mut_ptr(), bytes.len()) };
                    let results = RmEpsResults { heads: slice_of(ch.as_mut_ptr(), steps * nj), flows: slice_of(cf.as_mut_ptr(), steps * np), levels: slice_of(cl.as_mut_ptr(), (steps + 1) * nt) };
                    // SAFETY: disjoint valid arrays; model, buffers and results follow the ABI contract.
                    assert_eq!(unsafe { eps_run(c_model, c_options, buffers, results, &raw mut detail) }, 0);
                    assert_eq!((ch.map(<$t>::to_bits), cf.map(<$t>::to_bits), cl.map(<$t>::to_bits)), (eh.map(<$t>::to_bits), ef.map(<$t>::to_bits), el.map(<$t>::to_bits))); assert_eq!(detail, RmFluidnetworkErrorDetail::default());
                    let (mut zh, mut zf, mut zl) = ([99.0; 64], [99.0; 64], [99.0; 64]); let err = core(0, &mut zh, &mut zf, &mut zl).unwrap_err();
                    let names: &[&[&str]] = &[&["model", "junctions", "reservoirs", "tanks", "pipes", "pattern", "pattern_step", "hydraulic_step", "steps"], &["options"], &["buffers", "work"], &["results", "heads", "flows", "levels"]];
                    let expected = fault_of(&err, names).detail(); let before = (ch, cf, cl);
                    // SAFETY: valid arrays; a model with no steps is a checked error.
                    assert_eq!(unsafe { eps_run(RmEpsModel { steps: 0, ..c_model }, c_options, buffers, results, &raw mut detail) }, expected.code);
                    assert_eq!((detail, (ch, cf, cl)), (expected, before)); assert_eq!((detail.field, detail.code), (text("steps"), 257)); assert_ne!(detail.reason, text(""));
                    // SAFETY: a null detail is permitted on failure.
                    assert_eq!(unsafe { eps_run(RmEpsModel { steps: 0, ..c_model }, c_options, buffers, results, ptr::null_mut()) }, expected.code);
                    let null = RmEpsResults { heads: slice_of(ptr::null_mut(), 0), ..results };
                    // SAFETY: a null result array is rejected at its position before any read.
                    assert_eq!(unsafe { eps_run(c_model, c_options, buffers, null, &raw mut detail) }, 1030); assert_eq!((detail.field, detail.reason), (text("results"), text("the pointer is null")));
                    // SAFETY: a null result array and a null detail are checked without a write.
                    assert_eq!(unsafe { eps_run(c_model, c_options, buffers, null, ptr::null_mut()) }, 1030); assert_eq!((ch, cf, cl), before);
                }
                #[test]
                fn layouts() {
                    let (u, t) = (size_of::<usize>(), size_of::<$t>());
                    assert_eq!((size_of::<RmLaw<$t>>(), offset_of!(RmLaw<$t>, kind), offset_of!(RmLaw<$t>, viscosity)), (2 * t, 0, t));
                    assert_eq!((size_of::<RmEpsBuffers<$t>>(), offset_of!(RmEpsBuffers<$t>, work), offset_of!(RmEpsBuffers<$t>, scratch)), (4 * u, 0, 2 * u));
                    assert_eq!((size_of::<RmEpsResults<$t>>(), offset_of!(RmEpsResults<$t>, heads), offset_of!(RmEpsResults<$t>, flows), offset_of!(RmEpsResults<$t>, levels)), (6 * u, 0, 2 * u, 4 * u));
                    let (law, pattern) = (8 * u, (8 * u + 2 * t).next_multiple_of(u)); let (step, hydraulic) = ((pattern + 2 * u).next_multiple_of(t), (pattern + 2 * u).next_multiple_of(t) + t);
                    let end = (hydraulic + t).next_multiple_of(u);
                    assert_eq!([offset_of!(RmEpsModel<$t>, junctions), offset_of!(RmEpsModel<$t>, reservoirs), offset_of!(RmEpsModel<$t>, tanks), offset_of!(RmEpsModel<$t>, pipes), offset_of!(RmEpsModel<$t>, law), offset_of!(RmEpsModel<$t>, pattern), offset_of!(RmEpsModel<$t>, pattern_step), offset_of!(RmEpsModel<$t>, hydraulic_step), offset_of!(RmEpsModel<$t>, steps)], [0, 2 * u, 4 * u, 6 * u, law, pattern, step, hydraulic, end]);
                    assert_eq!(size_of::<RmEpsModel<$t>>(), (end + u).next_multiple_of(core::mem::align_of::<RmEpsModel<$t>>()));
                }
            }
        };
    }
    part_three_tests!(part_three_f64, f64, "../../tests/fixtures/values.tsv", "../../tests/data/pump_inverse.tsv", "../../tests/data/tank_curve.tsv", "../../tests/data/tank_time.tsv", manning = rm_fluidnetwork_manning_loss, minor = rm_fluidnetwork_minor_loss, pipe = rm_fluidnetwork_pipe_loss, one = rm_fluidnetwork_pump_curve_one_point, three = rm_fluidnetwork_pump_curve_three_points, gain = rm_fluidnetwork_pump_gain, inverse = rm_fluidnetwork_pump_flow_at_head, area = rm_fluidnetwork_tank_area, volume = rm_fluidnetwork_tank_volume, step = rm_fluidnetwork_tank_step, pattern = rm_fluidnetwork_pattern_factor, curve_volume = rm_fluidnetwork_curve_tank_volume, curve_level = rm_fluidnetwork_curve_tank_level, fill = rm_fluidnetwork_tank_fill_time, curve_fill = rm_fluidnetwork_curve_tank_fill_time, curve_step = rm_fluidnetwork_curve_tank_step, eps_run = rm_fluidnetwork_eps_run);
    part_three_tests!(part_three_f32, f32, "../../tests/fixtures/values_f32.tsv", "../../tests/data/pump_inverse_f32.tsv", "../../tests/data/tank_curve_f32.tsv", "../../tests/data/tank_time_f32.tsv", manning = rm_fluidnetwork_manning_loss_f32, minor = rm_fluidnetwork_minor_loss_f32, pipe = rm_fluidnetwork_pipe_loss_f32, one = rm_fluidnetwork_pump_curve_one_point_f32, three = rm_fluidnetwork_pump_curve_three_points_f32, gain = rm_fluidnetwork_pump_gain_f32, inverse = rm_fluidnetwork_pump_flow_at_head_f32, area = rm_fluidnetwork_tank_area_f32, volume = rm_fluidnetwork_tank_volume_f32, step = rm_fluidnetwork_tank_step_f32, pattern = rm_fluidnetwork_pattern_factor_f32, curve_volume = rm_fluidnetwork_curve_tank_volume_f32, curve_level = rm_fluidnetwork_curve_tank_level_f32, fill = rm_fluidnetwork_tank_fill_time_f32, curve_fill = rm_fluidnetwork_curve_tank_fill_time_f32, curve_step = rm_fluidnetwork_curve_tank_step_f32, eps_run = rm_fluidnetwork_eps_run_f32);
    #[test]
    fn result_layouts() {
        assert_eq!(size_of::<RmInpCounts>(),4*size_of::<usize>()); assert_eq!([offset_of!(RmInpCounts,junctions),offset_of!(RmInpCounts,reservoirs),offset_of!(RmInpCounts,tanks),offset_of!(RmInpCounts,pipes)],[0,size_of::<usize>(),2*size_of::<usize>(),3*size_of::<usize>()]);
        assert_eq!((size_of::<RmText>(),offset_of!(RmText,data),offset_of!(RmText,len)),(2*size_of::<usize>(),0,size_of::<usize>()));
        assert_eq!(size_of::<RmInpOptions>(),8); assert_eq!([offset_of!(RmInpOptions,units),offset_of!(RmInpOptions,headloss)],[0,4]);
    }
    #[test]
    fn detail_layout() {
        type D = RmFluidnetworkErrorDetail;
        assert_eq!(size_of::<D>(), 208);
        assert_eq!([offset_of!(D, code), offset_of!(D, set), offset_of!(D, expected), offset_of!(D, found), offset_of!(D, index),
            offset_of!(D, expected_value), offset_of!(D, found_value), offset_of!(D, field), offset_of!(D, reason)], [0, 4, 8, 16, 24, 32, 40, 48, 80]);
    }
    #[test]
    fn codes_details_and_fixed_functions() {
        let invalid = Error::InvalidInput { name: "alias", reason: "bad" };
        assert_eq!(error_code(&invalid, &[&["x"], &["alias", "other"]]), 513);
        assert_eq!(error_code(&invalid, &[]), 1);
        let cases = [(Error::Singular { junction: 9 }, 2, 4, 9, 0),
            (Error::NoConvergence { iterations: 7 }, 3, 2, 0, 7),
            (Error::NoValue { reason: "overflow" }, 4, 0, 0, 0),
            (Error::Parse { line: 12, reason: "bad text" }, 5, 4, 12, 0)];
        for (error, code, set, index, found) in cases {
            let d = fault_of(&error, &[]).detail();
            assert_eq!((d.code, d.set, d.index, d.found), (code, set, index, found));
            assert_eq!((d.expected, d.expected_value.to_bits(), d.found_value.to_bits()), (0, 0, 0));
        }
        assert_eq!(rm_fluidnetwork_error_kind(1030), 6);
        for (code, expected) in [(256, c"ok"), (257, c"invalid_input"), (258, c"singular"),
            (259, c"no_convergence"), (260, c"no_value"), (261, c"parse"),
            (262, c"null_pointer"), (263, c"panic"), (264, c"unknown"), (255, c"unknown")] {
            // SAFETY: every kind name is a static null-terminated string.
            let name = unsafe { core::ffi::CStr::from_ptr(rm_fluidnetwork_error_kind_name(code)) };
            assert_eq!(name, expected);
        }
        // SAFETY: the fixed function returns a static null-terminated string.
        let version = unsafe { core::ffi::CStr::from_ptr(rm_fluidnetwork_version()) };
        assert_eq!(version.to_bytes(), ricemath_fluid_network::VERSION.as_bytes());
        let long = "abcdefghijklmnopqrstuvwxyzabcdéé";
        assert_eq!(text::<32>(long), text::<32>("abcdefghijklmnopqrstuvwxyzabcd"));
        assert_eq!(text::<0>(long), []);
        assert_eq!(text::<5>("aéé").map(|x| u8::from_ne_bytes(x.to_ne_bytes())), *b"a\xc3\xa9\0\0");
    }
    #[test]
    fn text_four_byte_boundaries_and_zero_padding() {
        // Given buffers at and below the text length, when copied, then reserve the final nul.
        let bytes = |value: [c_char; 5]| value.map(|c| u8::from_ne_bytes(c.to_ne_bytes()));
        assert_eq!(text::<0>("abc"), []);
        assert_eq!(text::<1>("abc"), [0]);
        assert_eq!(bytes(text("")), *b"\0\0\0\0\0");
        assert_eq!(bytes(text("abcd")), *b"abcd\0");
        assert_eq!(bytes(text("abcde")), *b"abcd\0");
        // Given a split code point, when truncated, then keep only complete UTF-8 characters.
        assert_eq!(bytes(text("abcé")), *b"abc\0\0");
        assert_eq!(bytes(text("ab€")), *b"ab\0\0\0");
        assert_eq!(bytes(text("a😀")), *b"a\0\0\0\0");
        assert_eq!(bytes(text("a€")), *b"a\xe2\x82\xac\0");
    }
    #[cfg(feature = "std")]
    #[test]
    fn panic_and_first_null() {
        let d = run::<()>(&[], &[], || panic!("test panic")).unwrap_err().detail();
        assert_eq!((d.code, d.reason), (7, text("the library had an internal error")));
        let d = run::<()>(&[("first", true), ("second", true)], &[], || panic!("must not run")).unwrap_err().detail();
        assert_eq!((d.code, d.field), (262, text("first")));
    }
}
