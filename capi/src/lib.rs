//! Stateless C boundary for fluid network hydraulics.
#![cfg_attr(not(feature = "std"), no_std)]
use core::ffi::c_char;
#[rustfmt::skip]
macro_rules! part_two_support { ($d:tt) => {
use core::{ffi::c_void, mem::{align_of, size_of}};
use ricemath_fluid_network::{self as fluid, Float};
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
/// Network arrays and byte scratch; scratch must fit core models and staged solve results.
/// Reserve the sum of core type sizes times counts, plus alignment padding per array,
/// plus `(junctions.len + pipes.len) * size_of(T)` for staged outputs.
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
/// Scratch stores core models and string slices (including one ID slice per table),
/// with up to `align_of(type) - 1` padding bytes per array. Outputs change only on success.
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
        self.rest = rest;
        let data = used.as_mut_ptr().wrapping_add(padding).cast::<T>();
        for i in 0..len {
            // SAFETY: checked byte extent and alignment; each element is disjoint and initialized once.
            unsafe { data.wrapping_add(i).write(value) };
        }
        // SAFETY: initialized aligned range belongs exclusively to this arena allocation.
        Ok(unsafe { core::slice::from_raw_parts_mut(data, len) })
    }
}

unsafe fn network<'a, T: Float>(net: RmNetwork<T>, arena: &mut Arena<'a>) -> Result<fluid::Network<'a, T>, Error> {
    let j = arena.take(net.junctions.len, fluid::Junction { elevation: T::ZERO, demand: T::ZERO })?;
    let f = arena.take(net.fixed.len, fluid::FixedHead { head: T::ZERO })?;
    let p = arena.take(net.pipes.len, empty_pipe())?;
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
/// Bool is int32_t 0/1. Slices use pointer and size_t length, even empty pointers are non-null.
/// Results use repr(C) mirrors and From; Option is value plus int32_t flag; Vec uses caller
/// buffer, capacity and written count. Callbacks use a C function pointer and void *ctx.
/// Data-free enums use int32_t codes. Outputs precede optional caller-owned detail.
#[rustfmt::skip]
macro_rules! abi {
    (scalar, $t:ty) => { $t };
    (out2, $t:ty) => { *mut [$t; 2] };
    (size, $t:ty) => { usize };
    (code, $t:ty) => { i32 };
    (input, $t:ty) => { *const $t };
    (buffer, $t:ty) => { *mut $t };
    (bytes, $t:ty) => { *const u8 };
    (context, $t:ty) => { *mut c_void };
    (callback, $t:ty) => { Option<unsafe extern "C" fn(usize, $t, *mut $t, *mut c_void)> };
    (net, $t:ty) => { RmNetwork<$t> };
    (tables, $t:ty) => { RmInpTables<$t> };
    (options, $t:ty) => { RmOptions<$t> };
    (scratch, $t:ty) => { RmSlice<u8> };
    (out, $t:ty) => { *mut $t };
    (count, $t:ty) => { *mut usize };
    (counts, $t:ty) => { *mut RmInpCounts };
    (parsed, $t:ty) => { *mut RmInpOptions };
    (stats, $t:ty) => { *mut RmStats<$t> };
    (put, out2, $result:ident, $p:ident) => { abi!(write, $result, $p) };
    (write, $result:ident, $p:ident) => {{
        // SAFETY: run checked null; caller supplies valid writable output storage.
        unsafe { put($result, $p) }
    }};
    (put, out, $result:ident, $p:ident) => { abi!(write, $result, $p) };
    (put, count, $result:ident, $p:ident) => { abi!(write, $result, $p) };
    (put, counts, $result:ident, $p:ident) => { abi!(write, $result, $p) };
    (put, parsed, $result:ident, $p:ident) => { abi!(write, $result, $p) };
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
    (options, $v:ident) => { false }; (context, $v:ident) => { false };
    ($kind:ident, $v:ident) => { $v.is_null() };
}
#[rustfmt::skip]
macro_rules! names {
    (net, $v:ident) => { &["net", "junctions", "fixed", "pipes", "scratch"] };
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
export!("Flow unit factor in m^3/s per file unit; codes 0 through 9 follow FlowUnits.", rm_fluidnetwork_flow_unit_factor, rm_fluidnetwork_flow_unit_factor_f32, (units: code, out: out), Ok(fluid::flow_unit_factor(unit(units)?)));
#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    use core::{mem::{offset_of, size_of}, ptr};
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
    #[test]
    fn part_two_symbols_are_callable() {
        let mut out = [99.0_f64; 2];
        // SAFETY: output storage is live; optional detail is null.
        assert_eq!(unsafe { rm_fluidnetwork_pressure_demand(1.0, 0.0, 10.0, 5.0, 0.5, &raw mut out, ptr::null_mut()) }, 0);
        assert_eq!(out.map(f64::to_bits), ricemath_fluid_network::pressure_demand(1.0, 0.0, 10.0, 5.0, 0.5).unwrap().map(f64::to_bits));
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
    #[cfg(feature = "std")]
    #[test]
    fn panic_and_first_null() {
        let d = run::<()>(&[], &[], || panic!("test panic")).unwrap_err().detail();
        assert_eq!((d.code, d.reason), (7, text("the library had an internal error")));
        let d = run::<()>(&[("first", true), ("second", true)], &[], || panic!("must not run")).unwrap_err().detail();
        assert_eq!((d.code, d.field), (262, text("first")));
    }
}
