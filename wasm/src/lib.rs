//! Numbered WebAssembly calls. See `docs/wasm.md` for the slot protocol.
mod propagate;
use core::cell::RefCell;
use core::ffi::CStr;
pub use propagate::propagate;
use ricemath_fluid_network::{self as fluid, Float};
use ricemath_fluid_network_capi as capi;
/// Malformed call status, distinct from core error codes.
pub const RM_FLUIDNETWORK_WASM_BAD_CALL: i32 = 100;
/// A protocol error or an unchanged core error.
#[derive(Debug)]
pub enum Fault {
    /// The slot list does not match the function signature.
    BadCall(&'static str),
    /// The core rejected the hydraulic input.
    Core(fluid::Error),
}
#[rustfmt::skip]
impl From<fluid::Error> for Fault { fn from(e: fluid::Error) -> Self { Self::Core(e) } }
const LIMIT: usize = 16_777_216;
#[rustfmt::skip]
macro_rules! catalogue { ($($name:ident => [$($params:expr),*];)*) => {
    /// Function numbers follow the existing C export declarations.
    pub const FUNCTION_NAMES: [&CStr; 62] = [$(match CStr::from_bytes_with_nul(concat!(stringify!($name), "\0").as_bytes()) { Ok(s) => s, Err(_) => c"" },)*];
    const PARAMS: &[&[&[&str]]] = &[$(&[$($params),*],)*];
}; }
catalogue! {
    emitter_flow => [&["coefficient"],&["exponent"],&["pressure"],&["out"]];
    pressure_demand => [&["required"],&["p_min"],&["p_required"],&["pressure"],&["exponent"],&["out"]];
    reynolds => [&["q"],&["diameter"],&["viscosity"],&["out"]];
    darcy_friction_factor => [&["re"],&["rel_roughness"],&["out"]];
    darcy_weisbach_loss => [&["q"],&["length"],&["diameter"],&["roughness"],&["viscosity"],&["out"]];
    colebrook_friction_factor => [&["re"],&["rel_roughness"],&["out"]];
    churchill_friction_factor => [&["re"],&["rel_roughness"],&["out"]];
    haaland_friction_factor => [&["re"],&["rel_roughness"],&["out"]];
    hazen_williams_resistance => [&["length"],&["diameter"],&["c"],&["out"]];
    hazen_williams_loss => [&["q"],&["length"],&["diameter"],&["c"],&["out"]];
    work_len => [&["junctions"],&["pipes"],&["out"]];
    check_slices => [&["net","junctions","fixed","pipes","scratch"],&["work"],&["work_len"],&["heads"],&["heads_len"],&["flows"],&["flows_len"]];
    ldlt_solve => [&["a"],&["a_len"],&["b"],&["b_len"],&["scratch"]];
    gga_solve => [&["net","junctions","fixed","pipes","scratch"],&["loss"],&["ctx"],&["options"],&["work"],&["work_len"],&["heads"],&["heads_len"],&["flows"],&["flows_len"],&["out"]];
    inp_counts => [&["text"],&["text_len"],&["out"]];
    inp_read => [&["text"],&["text_len"],&["tables"],&["out"]];
    flow_unit_factor => [&["units"],&["out"]];
    manning_loss => [&["q"],&["length"],&["diameter"],&["n"],&["out"]];
    minor_loss => [&["q"],&["diameter"],&["k"],&["out"]];
    pipe_loss => [&["law","viscosity"],&["pipe","length","diameter","roughness","minor_loss"],&["q"],&["out"]];
    pump_curve_one_point => [&["flow"],&["head"],&["out"]];
    pump_curve_three_points => [&["points"],&["out"]];
    pump_gain => [&["curve"],&["speed"],&["q"],&["out"]];
    pump_flow_at_head => [&["curve"],&["speed"],&["head"],&["out"]];
    tank_area => [&["tank","elevation","init_level","min_level","max_level","diameter"],&["out"]];
    tank_volume => [&["tank","elevation","init_level","min_level","max_level","diameter"],&["level"],&["out"]];
    tank_step => [&["tank","elevation","init_level","min_level","max_level","diameter"],&["level"],&["inflow"],&["dt"],&["out"]];
    pattern_factor => [&["factors"],&["factors_len"],&["step"],&["time"],&["out"]];
    curve_tank_volume => [&["curve"],&["curve_len"],&["level"],&["out"]];
    curve_tank_level => [&["curve"],&["curve_len"],&["volume"],&["out"]];
    tank_fill_time => [&["tank","elevation","init_level","min_level","max_level","diameter"],&["level"],&["inflow"],&["out"]];
    curve_tank_fill_time => [&["curve"],&["curve_len"],&["level"],&["inflow"],&["out"]];
    curve_tank_step => [&["curve"],&["curve_len"],&["level"],&["inflow"],&["dt"],&["out"]];
    eps_run => [&["model","junctions","reservoirs","tanks","pipes","pattern","pattern_step","hydraulic_step","steps"],&["options"],&["buffers","work"],&["results","heads","flows","levels"]];
    controls_apply_time => [&["elevations"],&["fixed"],&["simple"],&["rules"],&["previous"],&["has_previous"],&["time"],&["links"]];
    controls_apply_pressure => [&["elevations"],&["fixed"],&["simple"],&["rules"],&["heads"],&["links"]];
    controls_apply_rules => [&["elevations"],&["fixed"],&["simple"],&["rules"],&["heads"],&["time"],&["links"]];
    bulk_decay => [&["c0"],&["k"],&["time"],&["out"]];
    wall_rate_first_order => [&["kw"],&["kf"],&["radius"],&["out"]];
    node_mix => [&["flows"],&["concs"],&["out"]];
    pipe_travel_time => [&["length"],&["diameter"],&["flow"],&["out"]];
    pipe_step_outlet_lag => [&["c_old"],&["c_new"],&["k"],&["travel_time"],&["time"],&["out"]];
    tank_cmix_step => [&["volume"],&["conc"],&["c_in"],&["inflow"],&["outflow"],&["dt"],&["out"]];
    tank_fifo_outflow => [&["volumes"],&["concs"],&["out_volume"],&["out"]];
    tank_lifo_outflow => [&["volumes"],&["concs"],&["out_volume"],&["out"]];
    tank_event_time_lin => [&["tank","elevation","init_level","min_level","max_level","diameter"],&["level"],&["target"],&["inflow"],&["out"]];
    curve_tank_event_time_lin => [&["curve"],&["curve_len"],&["level"],&["target"],&["inflow"],&["out"]];
    event_step => [&["dt"],&["event"],&["has_event"],&["out"]];
    inp_pattern_read => [&["text"],&["id"],&["out"],&["count"]];
    inp_curve_read => [&["text"],&["id"],&["out"],&["count"]];
    inp_pump_read => [&["text"],&["index"],&["out"]];
    inp_valve_read => [&["text"],&["index"],&["out"]];
    inp_times_read => [&["text"],&["out"]];
    inp_length_factor => [&["units"],&["out"]];
    inp_diameter_factor => [&["units"],&["out"]];
    inp_convert_si => [&["units"],&["text"],&["tables"]];
    inp_write => [&["options"],&["tables"],&["out"],&["out_len"],&["written"]];
    hazen_williams_loss_rhw => [&["q"],&["length"],&["diameter"],&["c"],&["out"]];
    darcy_weisbach_loss_cw => [&["q"],&["length"],&["diameter"],&["roughness"],&["viscosity"],&["out"]];
    sparse_pcg_solve => [&["row_ptr"],&["row_ptr_len"],&["col"],&["val"],&["nnz"],&["b"],&["n"],&["x"],&["work"],&["work_len"],&["tol"],&["max_iter"],&["out"]];
    eps_run_curve_euler => [&["model","junctions","reservoirs","tanks","pipes","pattern","pattern_step","hydraulic_step","steps"],&["curves","counts","pairs"],&["options"],&["buffers","work"],&["results","heads","flows","levels"]];
    eps_run_curve_trap => [&["model","junctions","reservoirs","tanks","pipes","pattern","pattern_step","hydraulic_step","steps"],&["curves","counts","pairs"],&["options"],&["buffers","work"],&["results","heads","flows","levels"]];
}
#[rustfmt::skip]
mod codec {
    use super::{Fault, Float, LIMIT};
    pub(super) struct Reader<'a>(pub(super) &'a [f64]);
    impl Reader<'_> {
        pub(super) fn number<T: Float>(&mut self) -> Result<T, Fault> { let (v, rest) = self.0.split_first().ok_or(Fault::BadCall("missing argument"))?; self.0 = rest; Ok(T::from_f64(*v)) }
        pub(super) fn size(&mut self) -> Result<usize, Fault> {
            let v = self.number::<f64>()?; if !v.is_finite() || !(0.0..=16_777_216.0).contains(&v) || v.fract() != 0.0 { return Err(Fault::BadCall("invalid integer")); }
            v.to_string().parse().map_err(|_| Fault::BadCall("invalid integer"))
        }
        pub(super) fn take(&mut self, n: usize) -> Result<&[f64], Fault> { let v = self.0.get(..n).ok_or(Fault::BadCall("short slice"))?; self.0 = self.0.get(n..).ok_or(Fault::BadCall("short slice"))?; Ok(v) }
        pub(super) fn list<T: Float>(&mut self) -> Result<Vec<T>, Fault> { let n = self.size()?; Ok(self.take(n)?.iter().copied().map(T::from_f64).collect()) }
        pub(super) fn sizes(&mut self) -> Result<Vec<usize>, Fault> { let n = self.size()?; if n > self.0.len() { return Err(Fault::BadCall("short slice")); } (0..n).map(|_| self.size()).collect() }
        pub(super) fn rest<T: Float>(&mut self) -> Vec<T> { core::mem::take(&mut self.0).iter().copied().map(T::from_f64).collect() }
        pub(super) fn array<T: Float, const N: usize>(&mut self) -> Result<[T; N], Fault> { let mut out = [T::ZERO; N]; for v in &mut out { *v = self.number()?; } Ok(out) }
        pub(super) fn records<T>(&mut self, mut read: impl FnMut(&mut Self) -> Result<T, Fault>) -> Result<Vec<T>, Fault> { let n = self.size()?; if n > self.0.len() { return Err(Fault::BadCall("short records")); } (0..n).map(|_| read(self)).collect() }
        pub(super) fn text(&mut self, counted: bool) -> Result<String, Fault> {
            let n = if counted { self.size()? } else { self.0.len() }; let mut bytes = Vec::with_capacity(n);
            for _ in 0..n { bytes.push(u8::try_from(self.size()?).map_err(|_| Fault::BadCall("invalid byte"))?); }
            String::from_utf8(bytes).map_err(|_| Fault::BadCall("invalid UTF-8"))
        }
    }
    pub(super) fn integer(n: usize) -> f64 { u32::try_from(n).map_or_else(|_| f64::from_bits(u64::try_from(n).unwrap_or(u64::MAX)), f64::from) }
    pub(super) fn append<T: Float>(out: &mut Vec<f64>, data: impl IntoIterator<Item = T>) { out.extend(data.into_iter().map(Float::to_f64)); }
    pub(super) fn bounded(n: usize) -> Result<usize, Fault> { if n > LIMIT { Err(Fault::BadCall("buffer exceeds limit")) } else { Ok(n) } }
}
use codec::{Reader, append, bounded, integer};
#[rustfmt::skip]
mod controls_codec {
    use super::{codec::Reader, Fault, Float, fluid};
    fn bad<R>(why: &'static str) -> Result<R, Fault> { Err(Fault::BadCall(why)) }
    fn action<T: Float>(r: &mut Reader<'_>) -> Result<fluid::LinkAction<T>, Fault> {
        let (link, command, value) = (r.size()?, r.size()?, r.number::<T>()?);
        let command = match command { 0 => fluid::LinkCommand::Open, 1 => fluid::LinkCommand::Close, 2 => fluid::LinkCommand::Setting(value), _ => return bad("invalid command") };
        Ok(fluid::LinkAction { link, command })
    }
    fn cmp_of(code: usize) -> Result<fluid::Cmp, Fault> { match code { 0 => Ok(fluid::Cmp::Above), 1 => Ok(fluid::Cmp::Below), _ => bad("invalid comparison") } }
    fn flag(code: usize) -> Result<bool, Fault> { match code { 0 => Ok(false), 1 => Ok(true), _ => bad("invalid bool") } }
    pub(super) fn simple<T: Float>(raw: &[f64]) -> Result<Vec<fluid::SimpleControl<T>>, Fault> {
        let (mut r, mut out) = (Reader(raw), Vec::new());
        while !r.0.is_empty() {
            let action = action(&mut r)?; let (kind, node, cmp, value) = (r.size()?, r.size()?, cmp_of(r.size()?)?, r.number::<T>()?);
            let trigger = match kind { 0 => fluid::Trigger::Pressure { node, cmp, value }, 1 => fluid::Trigger::Head { node, cmp, value }, 2 => fluid::Trigger::AtTime(value), _ => return bad("invalid trigger") };
            out.push(fluid::SimpleControl { action, trigger });
        }
        Ok(out)
    }
    fn premise<T: Float>(r: &mut Reader<'_>) -> Result<fluid::Premise<T>, Fault> {
        let join = if flag(r.size()?)? { fluid::Join::Or } else { fluid::Join::And };
        let (kind, at, how, value) = (r.size()?, r.size()?, r.size()?, r.number::<T>()?);
        let condition = match kind {
            0 => fluid::Condition::Pressure { node: at, cmp: cmp_of(how)?, value }, 1 => fluid::Condition::Head { node: at, cmp: cmp_of(how)?, value },
            2 => fluid::Condition::Time { cmp: cmp_of(how)?, value }, 3 => fluid::Condition::Status { link: at, open: flag(how)? },
            4 => fluid::Condition::Setting { link: at, cmp: cmp_of(how)?, value }, _ => return bad("invalid condition"),
        };
        Ok(fluid::Premise { join, condition })
    }
    /// A decoded rule: priority, premises, THEN actions, ELSE actions.
    pub(super) type Parts<T> = (Option<u32>, Vec<fluid::Premise<T>>, Vec<fluid::LinkAction<T>>, Vec<fluid::LinkAction<T>>);
    pub(super) fn rules<T: Float>(raw: &[f64]) -> Result<Vec<Parts<T>>, Fault> {
        let mut r = Reader(raw); let mut out = Vec::new();
        if r.0.is_empty() { return Ok(out); }
        for _ in 0..r.size()? {
            let p = r.number::<f64>()?; let priority = if (p + 1.0).abs() < 0.5 { None } else { Some(u32::try_from(Reader(core::slice::from_ref(&p)).size()?).or(bad("invalid priority"))?) };
            let (np, nt, ne) = (r.size()?, r.size()?, r.size()?);
            let premises = (0..np).map(|_| premise(&mut r)).collect::<Result<Vec<_>, _>>()?;
            let then = (0..nt).map(|_| action(&mut r)).collect::<Result<Vec<_>, _>>()?; let other = (0..ne).map(|_| action(&mut r)).collect::<Result<Vec<_>, _>>()?;
            out.push((priority, premises, then, other));
        }
        if r.0.is_empty() { Ok(out) } else { bad("extra rule values") }
    }
    pub(super) fn states<T: Float>(raw: &[f64]) -> Result<Vec<fluid::LinkState<T>>, Fault> {
        let (mut r, mut out) = (Reader(raw), Vec::new());
        while !r.0.is_empty() { out.push(fluid::LinkState { open: flag(r.size()?)?, setting: r.number::<T>()? }); }
        Ok(out)
    }
    pub(super) fn write(out: &mut Vec<f64>, changed: bool, states: &[fluid::LinkState<impl Float>]) { out.push(f64::from(u8::from(changed))); for s in states { out.extend([f64::from(u8::from(s.open)), s.setting.to_f64()]); } }
}
#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn rm_fluidnetwork_host_call(slot: u32, x: f64) -> f64;
}
fn host(slot: u32, x: f64) -> f64 {
    #[cfg(all(not(target_arch = "wasm32"), not(test)))]
    {
        let _ = (slot, x);
        f64::NAN
    }
    #[cfg(target_arch = "wasm32")]
    // SAFETY: the embedding host supplies the declared synchronous numeric callback.
    {
        unsafe { rm_fluidnetwork_host_call(slot, x) }
    }
    #[cfg(all(not(target_arch = "wasm32"), test))]
    {
        if slot % 2 == 0 { x } else { 1.0 }
    }
}
/// Calls the core using the documented slot layout. Results are cleared on any failure.
/// Floats round to T; protocol integers and text bytes retain their values.
/// # Errors
/// Returns `BadCall` for malformed slots and `Core` for unchanged core errors.
#[rustfmt::skip]
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    call_with_host::<T>(function, args, out, host)
}
#[rustfmt::skip]
fn event_pair<T: Float>(v: Option<T>) -> [T; 2] { v.map_or([T::ZERO, T::ZERO], |t| [t, T::ONE]) }
/// Runs one of the three Controls methods on the flat tagged-record arguments.
/// # Errors
/// Returns protocol and core errors.
#[rustfmt::skip]
fn controls_call<T: Float>(name: &[u8], a: &mut Reader<'_>, result: &mut Vec<f64>) -> Result<(), Fault> {
            let (elevations, fixed_heads, simple_raw, rules_raw) = (a.size().and_then(|n| a.take(n))?.to_vec(), a.size().and_then(|n| a.take(n))?.to_vec(), a.size().and_then(|n| a.take(n))?.to_vec(), a.size().and_then(|n| a.take(n))?.to_vec());
            let junctions: Vec<fluid::Junction<T>> = elevations.iter().map(|e| fluid::Junction { elevation: T::from_f64(*e), demand: T::ZERO }).collect();
            let fixed: Vec<fluid::FixedHead<T>> = fixed_heads.iter().map(|h| fluid::FixedHead { head: T::from_f64(*h) }).collect();
            let simple = controls_codec::simple::<T>(&simple_raw)?; let parts = controls_codec::rules::<T>(&rules_raw)?;
            let rule_list: Vec<fluid::Rule<'_, T>> = parts.iter().map(|(priority, premises, then_actions, else_actions)| fluid::Rule { premises, then_actions, else_actions, priority: *priority }).collect();
            let build = |links: usize| fluid::Controls::new(&junctions, &fixed, links, &simple, &rule_list);
            let heads_of = |a: &mut Reader<'_>| -> Result<Vec<T>, Fault> { let n = a.size()?; Ok(a.take(n)?.iter().copied().map(T::from_f64).collect()) };
            let (changed, states) = match name {
                b"controls_apply_time" => { let previous = a.number::<T>()?; let has = a.size()?; let time = a.number::<T>()?; if has > 1 { return Err(Fault::BadCall("invalid bool")); }
                    let mut states = controls_codec::states::<T>(core::mem::take(&mut a.0))?; (build(states.len())?.apply_time((has == 1).then_some(previous), time, &mut states)?, states) }
                b"controls_apply_pressure" => { let heads = heads_of(a)?; let mut states = controls_codec::states::<T>(core::mem::take(&mut a.0))?; (build(states.len())?.apply_pressure(&heads, &mut states)?, states) }
                _ => { let heads = heads_of(a)?; let time = a.number::<T>()?; let current = controls_codec::states::<T>(core::mem::take(&mut a.0))?; let mut next = current.clone(); (build(current.len())?.apply_rules(&heads, time, &current, &mut next)?, next) }
            };
            controls_codec::write(result, changed, &states);
    Ok(())
}

/// Unit code of a flow unit slot.
#[rustfmt::skip]
fn unit_of(code: usize) -> Result<fluid::FlowUnits, Fault> {
    use fluid::FlowUnits::{Cfs,Gpm,Mgd,Imgd,Afd,Lps,Lpm,Mld,Cmh,Cmd};
    [Cfs,Gpm,Mgd,Imgd,Afd,Lps,Lpm,Mld,Cmh,Cmd].get(code).copied().ok_or(Fault::Core(fluid::Error::InvalidInput { name: "units", reason: "unknown flow unit code" }))
}
/// Reads every core table of `text`, then calls `f` with the options and tables.
#[rustfmt::skip]
fn with_tables<T: Float>(text: &str, f: impl FnOnce(fluid::InpOptions, &mut fluid::InpTables<'_, '_, T>) -> Result<(), Fault>) -> Result<(), Fault> {
    let c = fluid::inp_counts(text)?; bounded(c.junctions + c.reservoirs + c.tanks + c.pipes)?;
    let (mut ji, mut ri, mut ti, mut pi) = (vec![""; c.junctions], vec![""; c.reservoirs], vec![""; c.tanks], vec![""; c.pipes]);
    let mut j = vec![fluid::Junction { elevation: T::ZERO, demand: T::ZERO }; c.junctions]; let mut r = vec![fluid::FixedHead { head: T::ZERO }; c.reservoirs];
    let mut t = vec![fluid::Tank { elevation: T::ZERO, init_level: T::ZERO, min_level: T::ZERO, max_level: T::ZERO, diameter: T::ZERO }; c.tanks];
    let mut p = vec![fluid::Pipe { start: 0, end: 0, length: T::ZERO, diameter: T::ZERO, roughness: T::ZERO, minor_loss: T::ZERO, open: false }; c.pipes];
    let mut tables = fluid::InpTables { junction_ids: &mut ji, junctions: &mut j, reservoir_ids: &mut ri, reservoirs: &mut r, tank_ids: &mut ti, tanks: &mut t, pipe_ids: &mut pi, pipes: &mut p };
    let options = fluid::inp_read(text, &mut tables)?;
    f(options, &mut tables)
}
/// Runs the functions of docs/expansion/x33-sparse-solver-rounded-hazen.md on flat slots.
/// The sparse solver takes `row_ptr`, `col`, `val`, `b` and `x` as counted lists, then `tol` and
/// `max_iter`; the result is the iteration count, then the solution.
/// # Errors
/// Returns protocol and core errors.
#[rustfmt::skip]
fn solver_call<T: Float>(name: &[u8], a: &mut Reader<'_>, result: &mut Vec<f64>) -> Result<(), Fault> {
    macro_rules! pair { ($f:path; $($v:ident),+) => {{ $(let $v = a.number::<T>()?;)+ append(result, $f($($v),+)?); }}; }
    match name {
        b"hazen_williams_loss_rhw" => pair!(fluid::law_variants::hazen_williams_loss_rhw; q, length, diameter, c),
        b"darcy_weisbach_loss_cw" => pair!(fluid::law_variants::darcy_weisbach_loss_cw; q, length, diameter, roughness, viscosity),
        _ => {
            let (rp, col) = (a.sizes()?, a.sizes()?); let (val, b, mut x) = (a.list::<T>()?, a.list::<T>()?, a.list::<T>()?); let (tol, max_iter) = (a.number::<T>()?, a.size()?);
            let mut work = vec![T::ZERO; bounded(x.len().saturating_mul(4))?];
            let it = fluid::sparse::sparse_pcg_solve(&rp, &col, &val, &b, &mut x, &mut work, fluid::sparse::PcgStop { tol, max_iter })?;
            append(result, [T::from_f64(f64::from(u32::try_from(it).unwrap_or(u32::MAX)))]); append(result, x);
        }
    }
    Ok(())
}
/// Runs the functions of docs/expansion/x32-remaining-inp-sections-pumps.md on flat slots.
/// Text is a count and bytes; ids and records of a result are offsets and lengths into the text.
/// # Errors
/// Returns protocol and core errors.
#[rustfmt::skip]
fn sections_call<T: Float>(name: &[u8], a: &mut Reader<'_>, result: &mut Vec<f64>) -> Result<(), Fault> {
    use fluid::inp_sections as sec;
    let off = |text: &str, s: &str| [integer((s.as_ptr() as usize).saturating_sub(text.as_ptr() as usize)), integer(s.len())];
    match name {
        b"inp_length_factor" => append(result, [sec::inp_length_factor::<T>(unit_of(a.size()?)?)]),
        b"inp_diameter_factor" => append(result, [sec::inp_diameter_factor::<T>(unit_of(a.size()?)?)]),
        b"inp_pattern_read" => { let (text, id) = (a.text(true)?, a.text(true)?); let cap = bounded(a.size()?)?; let mut out = vec![T::ZERO; cap];
            let n = sec::inp_pattern_read(&text, &id, &mut out)?; result.push(integer(n)); append(result, out.into_iter().take(n)); }
        b"inp_curve_read" => { let (text, id) = (a.text(true)?, a.text(true)?); let cap = bounded(a.size()?)?; let mut out = vec![[T::ZERO; 2]; cap];
            let n = sec::inp_curve_read(&text, &id, &mut out)?; result.push(integer(n)); for pair in out.into_iter().take(n) { append(result, pair); } }
        b"inp_pump_read" => { let (text, index) = (a.text(true)?, a.size()?);
            match sec::inp_pump_read::<T>(&text, index)? { None => result.push(0.0), Some(p) => {
                result.push(1.0); for id in [p.id, p.node1, p.node2] { result.extend(off(&text, id)); } result.extend(p.curve.map_or([0.0, 0.0], |c| off(&text, c)));
                result.push(f64::from(u8::from(p.power.is_some()))); append(result, [p.power.unwrap_or(T::ZERO), p.speed]); } } }
        b"inp_valve_read" => { use sec::ValveKind::{Prv, Psv, Pbv, Fcv, Tcv, Gpv}; let (text, index) = (a.text(true)?, a.size()?);
            match sec::inp_valve_read::<T>(&text, index)? { None => result.push(0.0), Some(v) => {
                result.push(1.0); for id in [v.id, v.node1, v.node2] { result.extend(off(&text, id)); }
                result.push(match v.kind { Prv => 0.0, Psv => 1.0, Pbv => 2.0, Fcv => 3.0, Tcv => 4.0, Gpv => 5.0 }); append(result, [v.diameter, v.setting, v.minor_loss]); } } }
        b"inp_times_read" => { let t = sec::inp_times_read::<T>(&a.text(true)?)?; append(result, [t.duration, t.hydraulic_step, t.pattern_step]); }
        b"inp_convert_si" => { let units = unit_of(a.size()?)?; let text = a.text(true)?;
            with_tables::<T>(&text, |_, t| { sec::inp_convert_si(units, t)?;
                for v in t.junctions.iter() { append(result, [v.elevation, v.demand]); } for v in t.reservoirs.iter() { append(result, [v.head]); }
                for v in t.tanks.iter() { append(result, [v.elevation, v.init_level, v.min_level, v.max_level, v.diameter]); }
                for v in t.pipes.iter() { result.extend([integer(v.start), integer(v.end)]); append(result, [v.length, v.diameter, v.roughness, v.minor_loss]); result.push(f64::from(u8::from(v.open))); }
                Ok(()) })?; }
        _ => { let text = a.text(true)?;
            with_tables::<T>(&text, |options, t| { let mut capacity = 256 + text.len() * 4;
                loop { let mut buf = vec![0u8; bounded(capacity)?];
                    match sec::inp_write(options, t, &mut buf) {
                        Ok(n) => { result.extend(buf.iter().take(n).map(|b| f64::from(*b))); return Ok(()); }
                        Err(fluid::Error::InvalidInput { name: "out", .. }) => capacity *= 2,
                        Err(e) => return Err(e.into()),
                    } } })?; }
    }
    Ok(())
}

#[rustfmt::skip]
fn inp_call<T: Float>(name: &[u8], a: &mut Reader<'_>, result: &mut Vec<f64>) -> Result<(), Fault> {
            let text = a.text(name == b"inp_read")?; if name == b"inp_counts" { let c = fluid::inp_counts(&text)?; result.extend([c.junctions,c.reservoirs,c.tanks,c.pipes].map(integer)); }
            else {
                let (nj,nr,nt,np) = (a.size()?,a.size()?,a.size()?,a.size()?); bounded(nj + nr + nt + np)?;
                let (mut ji,mut ri,mut ti,mut pi) = (vec!["";nj],vec!["";nr],vec!["";nt],vec!["";np]);
                let mut j = vec![fluid::Junction { elevation:T::ZERO,demand:T::ZERO };nj]; let mut r = vec![fluid::FixedHead { head:T::ZERO };nr];
                let mut t = vec![fluid::Tank { elevation:T::ZERO,init_level:T::ZERO,min_level:T::ZERO,max_level:T::ZERO,diameter:T::ZERO };nt];
                let mut p = vec![fluid::Pipe { start:0,end:0,length:T::ZERO,diameter:T::ZERO,roughness:T::ZERO,minor_loss:T::ZERO,open:false };np];
                let options = fluid::inp_read(&text, &mut fluid::InpTables { junction_ids:&mut ji,junctions:&mut j,reservoir_ids:&mut ri,reservoirs:&mut r,tank_ids:&mut ti,tanks:&mut t,pipe_ids:&mut pi,pipes:&mut p })?;
                for (ids, records) in [(&ji,0),(&ri,1),(&ti,2),(&pi,3)] { for id in ids { result.extend([integer((id.as_ptr() as usize).saturating_sub(text.as_ptr() as usize)), integer(id.len())]); } match records {
                    0 => { for v in &j { append(result,[v.elevation,v.demand]); } }, 1 => { for v in &r { append(result,[v.head]); } },
                    2 => { for v in &t { append(result,[v.elevation,v.init_level,v.min_level,v.max_level,v.diameter]); } }, _ => { for v in &p { result.extend([integer(v.start),integer(v.end)]); append(result,[v.length,v.diameter,v.roughness,v.minor_loss]); result.push(f64::from(u8::from(v.open))); } }
                }}
                result.extend([f64::from(options.units as u8), f64::from(options.headloss as u8)]);
            }
    Ok(())
}
/// Calls the core with a synchronous loss callback, also on native hosts.
/// # Errors
/// Returns the same protocol and core errors as [`call`].
#[rustfmt::skip]
pub fn call_with_host<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>, host: impl Fn(u32, f64) -> f64) -> Result<(), Fault> {
    out.clear(); bounded(args.len())?;
    let name = FUNCTION_NAMES.get(usize::try_from(function).unwrap_or(usize::MAX)).ok_or(Fault::BadCall("unknown function"))?;
    let mut a = Reader(args); let mut result = Vec::new(); let junction = |a: &mut Reader<'_>| -> Result<fluid::Junction<T>, Fault> { Ok(fluid::Junction { elevation: a.number()?, demand: a.number()? }) };
    let fixed = |a: &mut Reader<'_>| -> Result<fluid::FixedHead<T>, Fault> { Ok(fluid::FixedHead { head: a.number()? }) };
    let pipe = |a: &mut Reader<'_>| -> Result<fluid::Pipe<T>, Fault> { let (start, end, length, diameter, roughness, minor_loss, open) = (a.size()?, a.size()?, a.number()?, a.number()?, a.number()?, a.number()?, a.size()?);
            if open > 1 { return Err(Fault::BadCall("invalid bool")); } Ok(fluid::Pipe { start, end, length, diameter, roughness, minor_loss, open: open == 1 }) };
    let tank = |a: &mut Reader<'_>| -> Result<fluid::Tank<T>, Fault> { let [elevation, init_level, min_level, max_level, diameter] = a.array()?; Ok(fluid::Tank { elevation, init_level, min_level, max_level, diameter }) };
    let law = |a: &mut Reader<'_>| -> Result<fluid::Law<T>, Fault> { let kind = a.size()?; let viscosity = a.number()?; match kind { 0 => Ok(fluid::Law::HazenWilliams), 1 => Ok(fluid::Law::DarcyWeisbach { viscosity }), 2 => Ok(fluid::Law::ChezyManning), _ => Err(Fault::BadCall("unknown law")) } };
    let options = |a: &mut Reader<'_>| -> Result<fluid::Options<T>, Fault> { Ok(fluid::Options { tolerance: a.number()?, max_iterations: a.size()? }) };
    macro_rules! scalar { ($f:path; $($v:ident),+) => {{ $(let $v = a.number::<T>()?;)+ append(&mut result, [$f($($v),+)?]); }}; }
    macro_rules! pair { ($f:path; $($v:ident),+) => {{ $(let $v = a.number::<T>()?;)+ append(&mut result, $f($($v),+)?); }}; }
    let status = (|| { match name.to_bytes() {
        b"emitter_flow" => pair!(fluid::emitter_flow; coefficient, exponent, pressure),
        b"pressure_demand" => pair!(fluid::pressure_demand; required, p_min, p_required, pressure, exponent),
        b"reynolds" => scalar!(fluid::reynolds; q, diameter, viscosity),
        b"darcy_friction_factor" => scalar!(fluid::darcy_friction_factor; re, rel_roughness),
        b"darcy_weisbach_loss" => pair!(fluid::darcy_weisbach_loss; q, length, diameter, roughness, viscosity),
        b"colebrook_friction_factor" => pair!(fluid::darcy::colebrook_friction_factor; re, rel_roughness),
        b"churchill_friction_factor" => scalar!(fluid::darcy::churchill_friction_factor; re, rel_roughness),
        b"haaland_friction_factor" => scalar!(fluid::darcy::haaland_friction_factor; re, rel_roughness),
        b"hazen_williams_resistance" => scalar!(fluid::hazen_williams_resistance; length, diameter, c),
        b"hazen_williams_loss" => pair!(fluid::hazen_williams_loss; q, length, diameter, c),
        b"manning_loss" => pair!(fluid::manning_loss; q, length, diameter, n),
        b"minor_loss" => pair!(fluid::minor_loss; q, diameter, k),
        b"pipe_loss" => { let selected_law = law(&mut a)?; let pipe = pipe(&mut a)?; append(&mut result, fluid::pipe_loss(selected_law, &pipe, a.number::<T>()?)?); }
        b"pump_curve_one_point" => pair!(fluid::pump_curve_one_point; flow, head),
        b"pump_curve_three_points" => { let points = [a.array::<T, 2>()?, a.array()?, a.array()?]; append(&mut result, fluid::pump_curve_three_points(points)?); }
        b"pump_gain" | b"pump_flow_at_head" => { let curve = a.array()?; let speed = a.number::<T>()?; let x = a.number()?; append(&mut result, if name.to_bytes() == b"pump_gain" { fluid::pump_gain(curve, speed, x)? } else { fluid::pump::pump_flow_at_head(curve, speed, x)? }); }
        b"tank_area" | b"tank_volume" | b"tank_step" | b"tank_fill_time" => {
            let tank = tank(&mut a)?; let value = match name.to_bytes() { b"tank_area" => fluid::tank_area(&tank)?, b"tank_volume" => fluid::tank_volume(&tank, a.number()?)?,
                b"tank_fill_time" => fluid::tank::tank_fill_time(&tank, a.number()?, a.number()?)?,
                _ => fluid::tank_step(&tank, a.number()?, a.number()?, a.number()?)?, }; append(&mut result, [value]);
        }
        b"pattern_factor" => { let factors = a.list::<T>()?; append(&mut result, [fluid::pattern_factor(&factors, a.number()?, a.number()?)?]); }
        b"curve_tank_volume" | b"curve_tank_level" | b"curve_tank_fill_time" | b"curve_tank_step" => {
            let curve = a.records(Reader::array::<T, 2>)?; let x = a.number()?; let value = match name.to_bytes() {
                b"curve_tank_volume" => fluid::tank::curve_tank_volume(&curve, x)?, b"curve_tank_level" => fluid::tank::curve_tank_level(&curve, x)?,
                b"curve_tank_fill_time" => fluid::tank::curve_tank_fill_time(&curve, x, a.number()?)?,
                _ => fluid::tank::curve_tank_step(&curve, x, a.number()?, a.number()?)?, }; append(&mut result, [value]);
        }
        b"work_len" => { let (j, p) = (a.size()?, a.size()?); j.checked_add(1).and_then(|n| j.checked_mul(n)).and_then(|n| p.checked_mul(2).and_then(|p| n.checked_add(p))).ok_or(Fault::BadCall("work length overflow"))?; result.push(integer(fluid::work_len(j, p))); }
        b"ldlt_solve" => { let mut matrix = a.list::<T>()?; let mut rhs = a.rest(); fluid::linalg::ldlt_solve(&mut matrix, &mut rhs)?; append(&mut result, matrix); append(&mut result, rhs); }
        b"check_slices" | b"gga_solve" => {
            let junctions = a.records(junction)?; let fixed = a.records(fixed)?; let pipes = a.records(pipe)?;
            let net = fluid::Network { junctions: &junctions, fixed: &fixed, pipes: &pipes }; let config = if name.to_bytes() == b"gga_solve" { Some((a.size()?, options(&mut a)?)) } else { None };
            let mut work = a.list()?; let mut heads = a.list()?; let mut flows = a.rest();
            if let Some((slot, options)) = config {
                let slot = u32::try_from(slot).map_err(|_| Fault::BadCall("callback slot"))?; let loss = |k: usize, x: T| { let k = u32::try_from(k).unwrap_or(u32::MAX); let base = slot.saturating_add(k.saturating_mul(2)); Ok([T::from_f64(host(base, x.to_f64())), T::from_f64(host(base.saturating_add(1), x.to_f64()))]) };
                let stats = fluid::gga_solve(&net, loss, &options, &mut work, &mut heads, &mut flows)?;
                append(&mut result, heads); append(&mut result, flows); result.push(integer(stats.iterations)); result.push(stats.change.to_f64());
            } else { fluid::check_slices(&net, &work, &heads, &flows)?; }
        }
        b"inp_counts" | b"inp_read" => inp_call::<T>(name.to_bytes(), &mut a, &mut result)?,
        b"flow_unit_factor" => { use fluid::FlowUnits::{Cfs,Gpm,Mgd,Imgd,Afd,Lps,Lpm,Mld,Cmh,Cmd}; let units = [Cfs,Gpm,Mgd,Imgd,Afd,Lps,Lpm,Mld,Cmh,Cmd]; let u = units.get(a.size()?).copied().ok_or(fluid::Error::InvalidInput { name:"units", reason:"unknown flow unit code" })?; append(&mut result,[fluid::flow_unit_factor::<T>(u)]); }
        b"eps_run" => {
            let junctions = a.records(junction)?; let reservoirs = a.records(fixed)?; let tanks = a.records(tank)?; let pipes = a.records(pipe)?;
            let selected_law = law(&mut a)?; let pattern = a.list()?; let pattern_step = a.number()?; let hydraulic_step = a.number()?; let steps = a.size()?; let options = options(&mut a)?; let mut work = a.list()?; let mut js = a.records(junction)?; let mut fixed = a.records(fixed)?; let mut heads = a.list()?; let mut flows = a.list()?; let mut levels = a.rest();
            let model = fluid::EpsModel { junctions:&junctions,reservoirs:&reservoirs,tanks:&tanks,pipes:&pipes,law:selected_law,pattern:&pattern,pattern_step,hydraulic_step,steps };
            fluid::eps_run(&model,&options,fluid::EpsBuffers { work:&mut work,junctions:&mut js,fixed:&mut fixed },fluid::EpsResults { heads:&mut heads,flows:&mut flows,levels:&mut levels })?;
            append(&mut result,heads); append(&mut result,flows); append(&mut result,levels);
        }
        b"eps_run_curve_euler" | b"eps_run_curve_trap" => {
            let junctions = a.records(junction)?; let reservoirs = a.records(fixed)?; let tanks = a.records(tank)?; let pipes = a.records(pipe)?;
            let selected_law = law(&mut a)?; let pattern = a.list()?; let pattern_step = a.number()?; let hydraulic_step = a.number()?; let steps = a.size()?;
            let counts = a.sizes()?; let mut tables: Vec<Vec<[T; 2]>> = Vec::new(); for n in counts { tables.push((0..n).map(|_| a.array::<T, 2>()).collect::<Result<Vec<_>, _>>()?); } let curves: Vec<&[[T; 2]]> = tables.iter().map(Vec::as_slice).collect();
            let options = options(&mut a)?; let mut work = a.list()?; let mut js = a.records(junction)?; let mut fixed = a.records(fixed)?; let mut heads = a.list()?; let mut flows = a.list()?; let mut levels = a.rest();
            let model = fluid::EpsModel { junctions:&junctions,reservoirs:&reservoirs,tanks:&tanks,pipes:&pipes,law:selected_law,pattern:&pattern,pattern_step,hydraulic_step,steps };
            let buffers = fluid::EpsBuffers { work:&mut work,junctions:&mut js,fixed:&mut fixed }; let results = fluid::EpsResults { heads:&mut heads,flows:&mut flows,levels:&mut levels };
            if name.to_bytes() == b"eps_run_curve_euler" { fluid::eps_curve::eps_run_curve_euler(&model,&curves,&options,buffers,results)?; } else { fluid::eps_curve::eps_run_curve_trap(&model,&curves,&options,buffers,results)?; }
            append(&mut result,heads); append(&mut result,flows); append(&mut result,levels);
        }
        b"bulk_decay" => scalar!(fluid::quality::bulk_decay; c0, k, time),
        b"wall_rate_first_order" => scalar!(fluid::quality::wall_rate_first_order; kw, kf, radius),
        b"hazen_williams_loss_rhw" | b"darcy_weisbach_loss_cw" | b"sparse_pcg_solve" => solver_call::<T>(name.to_bytes(), &mut a, &mut result)?,
        b"pipe_travel_time" => scalar!(fluid::quality::pipe_travel_time; length, diameter, flow),
        b"pipe_step_outlet_lag" => scalar!(fluid::quality::pipe_step_outlet_lag; c_old, c_new, k, travel_time, time),
        b"tank_cmix_step" => scalar!(fluid::quality::tank_cmix_step; volume, conc, c_in, inflow, outflow, dt),
        b"node_mix" => { let flows = a.list::<T>()?; let concs = a.list::<T>()?; append(&mut result, [fluid::quality::node_mix(&flows, &concs)?]); }
        b"tank_fifo_outflow" | b"tank_lifo_outflow" => { let volumes = a.list::<T>()?; let concs = a.list::<T>()?; let out = a.number::<T>()?;
            append(&mut result, [if name.to_bytes() == b"tank_fifo_outflow" { fluid::quality::tank_fifo_outflow(&volumes, &concs, out)? } else { fluid::quality::tank_lifo_outflow(&volumes, &concs, out)? }]); }
        b"tank_event_time_lin" => { let tank = tank(&mut a)?; let (level, target, inflow) = (a.number::<T>()?, a.number::<T>()?, a.number::<T>()?); append(&mut result, event_pair(fluid::tank_event::tank_event_time_lin(&tank, level, target, inflow)?)); }
        b"curve_tank_event_time_lin" => { let curve = a.records(Reader::array::<T, 2>)?; let (level, target, inflow) = (a.number::<T>()?, a.number::<T>()?, a.number::<T>()?); append(&mut result, event_pair(fluid::tank_event::curve_tank_event_time_lin(&curve, level, target, inflow)?)); }
        b"event_step" => { let (dt, event, has) = (a.number::<T>()?, a.number::<T>()?, a.size()?); if has > 1 { return Err(Fault::BadCall("invalid bool")); } append(&mut result, [fluid::tank_event::event_step(dt, (has == 1).then_some(event))?]); }
        b"inp_pattern_read" | b"inp_curve_read" | b"inp_pump_read" | b"inp_valve_read" | b"inp_times_read" | b"inp_length_factor" | b"inp_diameter_factor" | b"inp_convert_si" | b"inp_write" => sections_call::<T>(name.to_bytes(), &mut a, &mut result)?,
        b"controls_apply_time" | b"controls_apply_pressure" | b"controls_apply_rules" => controls_call::<T>(name.to_bytes(), &mut a, &mut result)?,
        _ => return Err(Fault::BadCall("unknown function")),
    } Ok(()) })();
    if !a.0.is_empty() { return Err(Fault::BadCall("extra arguments")); } status?; *out = result; Ok(())
}
#[rustfmt::skip]
fn address<T>(p: *const T) -> u32 { let bytes = (p as usize).to_le_bytes(); u32::from_le_bytes([bytes.first().copied().unwrap_or(0),bytes.get(1).copied().unwrap_or(0),bytes.get(2).copied().unwrap_or(0),bytes.get(3).copied().unwrap_or(0)]) }
#[derive(Default)]
#[rustfmt::skip]
struct State { invalid_args: bool, args: Vec<f64>, result: Vec<f64>, detail: capi::RmFluidnetworkErrorDetail }
std::thread_local! { static STATE: RefCell<State> = RefCell::new(State::default()); }
/// Returns the C status and detail of a core error for a numbered call.
#[must_use]
#[rustfmt::skip]
pub fn error_detail(function: u32, error: &fluid::Error) -> capi::RmFluidnetworkErrorDetail {
    capi::fault_of(error, PARAMS.get(usize::try_from(function).unwrap_or(usize::MAX)).copied().unwrap_or(&[])).detail()
}
#[rustfmt::skip]
fn run<T: Float>(function: u32, uncertain: bool) -> i32 {
    STATE.with(|state| {
        let Ok(mut s) = state.try_borrow_mut() else { return RM_FLUIDNETWORK_WASM_BAD_CALL; };
        let State { args, result, detail, invalid_args } = &mut *s;
        if *invalid_args { return RM_FLUIDNETWORK_WASM_BAD_CALL; }
        *detail = match if uncertain { propagate::<T>(function,args,result) } else { call::<T>(function,args,result) } {
            Ok(()) => capi::RmFluidnetworkErrorDetail::default(),
            Err(Fault::Core(e)) => error_detail(function, &e),
            Err(Fault::BadCall(_)) => capi::RmFluidnetworkErrorDetail { code:100,..Default::default() },
        }; detail.code
    })
}
#[rustfmt::skip]
macro_rules! exports { ($($name:ident($($p:ident:$ty:ty),*) -> $ret:ty $body:block)*) => { $(
    #[doc = concat!("WebAssembly ABI: `",stringify!($name),"`. See docs/wasm.md.")]
    #[unsafe(no_mangle)] pub extern "C" fn $name($($p:$ty),*) -> $ret $body
)* }; }
exports! {
    rm_fluidnetwork_wasm_args(count:u32) -> u32 { STATE.with(|s| { let Ok(mut s) = s.try_borrow_mut() else { return 0; }; s.result.clear(); s.detail = capi::RmFluidnetworkErrorDetail::default(); s.invalid_args = usize::try_from(count).unwrap_or(usize::MAX) > LIMIT; if s.invalid_args { s.args.clear(); s.detail.code = 100; return 0; } s.args.resize(usize::try_from(count).unwrap_or(0),0.0); address(s.args.as_mut_ptr()) }) }
    rm_fluidnetwork_wasm_call(function:u32) -> i32 { run::<f64>(function, false) }
    rm_fluidnetwork_wasm_propagate(function:u32) -> i32 { run::<f64>(function, true) }
    rm_fluidnetwork_wasm_propagate_f32(function:u32) -> i32 { run::<f32>(function, true) }
    rm_fluidnetwork_wasm_call_f32(function:u32) -> i32 { run::<f32>(function, false) }
    rm_fluidnetwork_wasm_result_ptr() -> u32 { STATE.with(|s| s.try_borrow().map_or(0,|s| address(s.result.as_ptr()))) }
    rm_fluidnetwork_wasm_result_len() -> u32 { STATE.with(|s| s.try_borrow().map_or(0,|s| u32::try_from(s.result.len()).unwrap_or(0))) }
    rm_fluidnetwork_wasm_error_ptr() -> u32 { STATE.with(|s| s.try_borrow().map_or(0,|s| address(core::ptr::from_ref(&s.detail)))) }
    rm_fluidnetwork_wasm_function_count() -> u32 { 62 }
    rm_fluidnetwork_wasm_function_name(function:u32) -> u32 { FUNCTION_NAMES.get(usize::try_from(function).unwrap_or(usize::MAX)).map_or(0,|n| address(n.as_ptr())) }
    rm_fluidnetwork_wasm_status_name(status:i32) -> u32 { if status == 100 { address(c"bad_call".as_ptr()) } else { address(capi::rm_fluidnetwork_error_kind_name(status)) } }
    rm_fluidnetwork_wasm_version() -> u32 { address(capi::rm_fluidnetwork_version()) }
}
#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    fn check<T: Float>(name: &str, args: &[f64], expected: Vec<f64>) {
        let number = u32::try_from(FUNCTION_NAMES.iter().position(|n| n.to_bytes() == name.as_bytes()).unwrap()).unwrap();
        let mut out = vec![f64::NAN]; assert!(call::<T>(number,args,&mut out).is_ok(), "{name}");
        assert_eq!(out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),expected.into_iter().map(f64::to_bits).collect::<Vec<_>>(),"{name}");
        STATE.with(|s| s.borrow_mut().args = args.to_vec()); let code = if T::MANTISSA_DIGITS == 24 { rm_fluidnetwork_wasm_call_f32(number) } else { rm_fluidnetwork_wasm_call(number) }; assert_eq!(code,0);
        STATE.with(|s| { let s=s.borrow(); assert_eq!(s.result.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),out.iter().map(|v| v.to_bits()).collect::<Vec<_>>()); assert_eq!(s.detail,capi::RmFluidnetworkErrorDetail::default()); });
    }
    fn cases<T: Float>() {
        let f = T::from_f64;
        macro_rules! scalar { ($name:ident, $path:path, [$($v:expr),*]) => { check::<T>(stringify!($name), &[$($v),*], vec![$path($(f($v)),*).unwrap().to_f64()]); }; }
        macro_rules! vector { ($name:ident, $path:path, [$($v:expr),*]) => { check::<T>(stringify!($name), &[$($v),*], $path($(f($v)),*).unwrap().map(Float::to_f64).to_vec()); }; }
        vector!(emitter_flow,fluid::emitter_flow,[0.123,0.5,20.0]); vector!(pressure_demand,fluid::pressure_demand,[0.1,0.0,20.0,10.0,0.5]);
        scalar!(reynolds,fluid::reynolds,[0.1,0.2,0.000_001]); scalar!(darcy_friction_factor,fluid::darcy_friction_factor,[10000.0,0.001]); vector!(darcy_weisbach_loss,fluid::darcy_weisbach_loss,[0.1,100.0,0.2,0.001,0.000_001]);
        vector!(colebrook_friction_factor,fluid::darcy::colebrook_friction_factor,[10000.0,0.001]); scalar!(churchill_friction_factor,fluid::darcy::churchill_friction_factor,[10000.0,0.001]); scalar!(haaland_friction_factor,fluid::darcy::haaland_friction_factor,[10000.0,0.001]);
        scalar!(hazen_williams_resistance,fluid::hazen_williams_resistance,[100.0,0.2,100.0]); vector!(hazen_williams_loss,fluid::hazen_williams_loss,[0.1,100.0,0.2,100.0]); vector!(manning_loss,fluid::manning_loss,[0.1,100.0,0.2,0.01]); vector!(minor_loss,fluid::minor_loss,[0.1,0.2,2.0]); vector!(pump_curve_one_point,fluid::pump_curve_one_point,[0.1,50.0]);
        vector!(hazen_williams_loss_rhw,fluid::law_variants::hazen_williams_loss_rhw,[0.05,800.0,0.2,110.0]); vector!(darcy_weisbach_loss_cw,fluid::law_variants::darcy_weisbach_loss_cw,[0.05,500.0,0.3,0.0001,0.000_001]);
        { let (rp,col,val,b)=([0usize,2,5,7],[0usize,1,0,1,2,1,2],[4.0,1.0,1.0,3.0,1.0,1.0,2.0].map(f),[1.0,2.0,3.0].map(f)); let (mut x,mut w)=([T::ZERO;3],[T::ZERO;12]);
          let it=fluid::sparse::sparse_pcg_solve(&rp,&col,&val,&b,&mut x,&mut w,fluid::sparse::PcgStop{tol:f(1e-6),max_iter:50}).unwrap();
          let mut want=vec![f64::from(u32::try_from(it).unwrap())]; want.extend(x.iter().map(|v| v.to_f64()));
          check::<T>("sparse_pcg_solve",&[4.0,0.0,2.0,5.0,7.0, 7.0,0.0,1.0,0.0,1.0,2.0,1.0,2.0, 7.0,4.0,1.0,1.0,3.0,1.0,1.0,2.0, 3.0,1.0,2.0,3.0, 3.0,0.0,0.0,0.0, 1e-6,50.0],want); }
        let curve=[f(100.0),f(10.0),f(2.0)]; check::<T>("pump_gain",&[100.0,10.0,2.0,1.0,0.1],fluid::pump_gain(curve,T::ONE,f(0.1)).unwrap().map(Float::to_f64).to_vec()); check::<T>("pump_flow_at_head",&[100.0,10.0,2.0,1.0,50.0],fluid::pump::pump_flow_at_head(curve,T::ONE,f(50.0)).unwrap().map(Float::to_f64).to_vec());
        check::<T>("pump_curve_three_points",&[0.0,100.0,1.0,90.0,2.0,60.0],fluid::pump_curve_three_points([[T::ZERO,f(100.0)],[T::ONE,f(90.0)],[T::TWO,f(60.0)]]).unwrap().map(Float::to_f64).to_vec());
        let tank=fluid::Tank { elevation:T::ZERO,init_level:T::ONE,min_level:T::ZERO,max_level:f(5.0),diameter:T::TWO }; let tv=[0.0,1.0,0.0,5.0,2.0];
        check::<T>("tank_area",&tv,vec![fluid::tank_area(&tank).unwrap().to_f64()]); check::<T>("tank_volume",&[tv.to_vec(),vec![2.0]].concat(),vec![fluid::tank_volume(&tank,T::TWO).unwrap().to_f64()]); check::<T>("tank_step",&[tv.to_vec(),vec![2.0,0.1,10.0]].concat(),vec![fluid::tank_step(&tank,T::TWO,f(0.1),f(10.0)).unwrap().to_f64()]); check::<T>("tank_fill_time",&[tv.to_vec(),vec![2.0,0.1]].concat(),vec![fluid::tank::tank_fill_time(&tank,T::TWO,f(0.1)).unwrap().to_f64()]);
        let pairs=[[T::ZERO,T::ZERO],[f(5.0),f(10.0)]]; let cv=vec![2.0,0.0,0.0,5.0,10.0];
        check::<T>("curve_tank_volume",&[cv.clone(),vec![2.0]].concat(),vec![fluid::tank::curve_tank_volume(&pairs,T::TWO).unwrap().to_f64()]); check::<T>("curve_tank_level",&[cv.clone(),vec![2.0]].concat(),vec![fluid::tank::curve_tank_level(&pairs,T::TWO).unwrap().to_f64()]); check::<T>("curve_tank_fill_time",&[cv.clone(),vec![2.0,0.1]].concat(),vec![fluid::tank::curve_tank_fill_time(&pairs,T::TWO,f(0.1)).unwrap().to_f64()]); check::<T>("curve_tank_step",&[cv.clone(),vec![2.0,0.1,10.0]].concat(),vec![fluid::tank::curve_tank_step(&pairs,T::TWO,f(0.1),f(10.0)).unwrap().to_f64()]);
        let q=|x:f64|f(x); let (fl,cn)=([T::ONE,T::TWO,f(3.0)],[f(4.0),T::ONE,T::TWO]); let l=[3.0,1.0,2.0,3.0,3.0,4.0,1.0,2.0];
        check::<T>("bulk_decay",&[8.0,0.1,3.0],vec![fluid::quality::bulk_decay(q(8.0),q(0.1),q(3.0)).unwrap().to_f64()]); check::<T>("wall_rate_first_order",&[0.2,0.5,0.1],vec![fluid::quality::wall_rate_first_order(q(0.2),q(0.5),q(0.1)).unwrap().to_f64()]);
        check::<T>("pipe_travel_time",&[100.0,0.3,0.05],vec![fluid::quality::pipe_travel_time(q(100.0),q(0.3),q(0.05)).unwrap().to_f64()]); check::<T>("pipe_step_outlet_lag",&[1.0,3.0,0.01,50.0,80.0],vec![fluid::quality::pipe_step_outlet_lag(q(1.0),q(3.0),q(0.01),q(50.0),q(80.0)).unwrap().to_f64()]);
        check::<T>("tank_cmix_step",&[100.0,1.0,3.0,0.5,0.2,60.0],vec![fluid::quality::tank_cmix_step(q(100.0),q(1.0),q(3.0),q(0.5),q(0.2),q(60.0)).unwrap().to_f64()]); check::<T>("node_mix",&l,vec![fluid::quality::node_mix(&fl,&cn).unwrap().to_f64()]);
        check::<T>("tank_fifo_outflow",&[l.to_vec(),vec![2.5]].concat(),vec![fluid::quality::tank_fifo_outflow(&fl,&cn,q(2.5)).unwrap().to_f64()]); check::<T>("tank_lifo_outflow",&[l.to_vec(),vec![2.5]].concat(),vec![fluid::quality::tank_lifo_outflow(&fl,&cn,q(2.5)).unwrap().to_f64()]);
        let ev=|v:Option<T>|v.map_or(vec![0.0,0.0],|t|vec![t.to_f64(),1.0]);
        check::<T>("tank_event_time_lin",&[tv.to_vec(),vec![1.0,3.0,0.5]].concat(),ev(fluid::tank_event::tank_event_time_lin(&tank,T::ONE,f(3.0),f(0.5)).unwrap())); check::<T>("tank_event_time_lin",&[tv.to_vec(),vec![1.0,3.0,-0.5]].concat(),ev(None));
        check::<T>("curve_tank_event_time_lin",&[cv.clone(),vec![1.0,3.0,0.5]].concat(),ev(fluid::tank_event::curve_tank_event_time_lin(&pairs,T::ONE,f(3.0),f(0.5)).unwrap()));
        check::<T>("event_step",&[60.0,20.0,1.0],vec![fluid::tank_event::event_step(f(60.0),Some(f(20.0))).unwrap().to_f64()]); check::<T>("event_step",&[60.0,20.0,0.0],vec![60.0]);
        check::<T>("pattern_factor",&[2.0,1.0,2.0,10.0,15.0],vec![fluid::pattern_factor(&[T::ONE,T::TWO],f(10.0),f(15.0)).unwrap().to_f64()]); check::<T>("work_len",&[1.0,1.0],vec![integer(fluid::work_len(1,1))]); check::<T>("flow_unit_factor",&[5.0],vec![fluid::flow_unit_factor::<T>(fluid::FlowUnits::Lps).to_f64()]);
        let mut matrix=[f(4.0),T::TWO,T::TWO,f(3.0)]; let mut rhs=[f(6.0),f(5.0)]; fluid::linalg::ldlt_solve(&mut matrix,&mut rhs).unwrap(); check::<T>("ldlt_solve",&[4.0,4.0,2.0,2.0,3.0,6.0,5.0],matrix.into_iter().chain(rhs).map(Float::to_f64).collect());
        let j=[fluid::Junction { elevation:T::ZERO,demand:f(0.01) }]; let fixed=[fluid::FixedHead { head:f(50.0) }]; let pipes=[fluid::Pipe { start:1,end:0,length:f(100.0),diameter:f(0.2),roughness:f(100.0),minor_loss:T::ZERO,open:true }]; let net=fluid::Network { junctions:&j,fixed:&fixed,pipes:&pipes }; let nv=vec![1.0,0.0,0.01,1.0,50.0,1.0,1.0,0.0,100.0,0.2,100.0,0.0,1.0];
        check::<T>("pipe_loss",&[0.0,0.0,1.0,0.0,100.0,0.2,100.0,0.0,1.0,0.1],fluid::pipe_loss(fluid::Law::HazenWilliams,pipes.first().unwrap(),f(0.1)).unwrap().map(Float::to_f64).to_vec());
        let (mut w,mut h,mut q)=(vec![T::ZERO;4],vec![T::ZERO],vec![T::ZERO]); fluid::check_slices(&net,&w,&h,&q).unwrap(); check::<T>("check_slices",&[nv.clone(),vec![4.0,0.0,0.0,0.0,0.0,1.0,0.0,0.0]].concat(),vec![]);
        let options=fluid::Options { tolerance:f(0.0001),max_iterations:100 }; let stats=fluid::gga_solve(&net,|_,x| Ok([x,T::ONE]),&options,&mut w,&mut h,&mut q).unwrap(); let mut expected=h.iter().chain(&q).copied().map(Float::to_f64).collect::<Vec<_>>(); expected.extend([integer(stats.iterations),stats.change.to_f64()]); check::<T>("gga_solve",&[nv,vec![0.0,0.0001,100.0,4.0,0.0,0.0,0.0,0.0,1.0,0.0,0.0]].concat(),expected);
        let model=fluid::EpsModel { junctions:&j,reservoirs:&fixed,tanks:&[],pipes:&pipes,law:fluid::Law::HazenWilliams,pattern:&[T::ONE],pattern_step:T::ONE,hydraulic_step:T::ONE,steps:1 }; let (mut js,mut fs)=(j,fixed); let mut levels=[]; fluid::eps_run(&model,&options,fluid::EpsBuffers { work:&mut w,junctions:&mut js,fixed:&mut fs },fluid::EpsResults { heads:&mut h,flows:&mut q,levels:&mut levels }).unwrap();
        check::<T>("eps_run",&[1.0,0.0,0.01,1.0,50.0,0.0,1.0,1.0,0.0,100.0,0.2,100.0,0.0,1.0,0.0,0.0,1.0,1.0,1.0,1.0,1.0,0.0001,100.0,4.0,0.0,0.0,0.0,0.0,1.0,0.0,0.0,1.0,0.0,1.0,0.0,1.0,0.0],h.into_iter().chain(q).map(Float::to_f64).collect());
        let text="[JUNCTIONS]\nj 2 0.01\n[RESERVOIRS]\nr 50\n"; let bytes=text.bytes().map(f64::from).collect::<Vec<_>>(); let c=fluid::inp_counts(text).unwrap(); check::<T>("inp_counts",&bytes,[c.junctions,c.reservoirs,c.tanks,c.pipes].map(integer).to_vec());
        let (mut ji,mut ri) = ([""],[""]); let (mut jt,mut rt)=([j[0]],[fixed[0]]); let options=fluid::inp_read::<T>(text,&mut fluid::InpTables { junction_ids:&mut ji,junctions:&mut jt,reservoir_ids:&mut ri,reservoirs:&mut rt,tank_ids:&mut [],tanks:&mut [],pipe_ids:&mut [],pipes:&mut [] }).unwrap();
        let mut args=vec![integer(bytes.len())]; args.extend(bytes); args.extend([1.0,1.0,0.0,0.0]); check::<T>("inp_read",&args,vec![integer(ji[0].as_ptr() as usize-text.as_ptr() as usize),integer(ji[0].len()),jt[0].elevation.to_f64(),jt[0].demand.to_f64(),integer(ri[0].as_ptr() as usize-text.as_ptr() as usize),integer(ri[0].len()),rt[0].head.to_f64(),f64::from(options.units as u8),f64::from(options.headloss as u8)]);
    }
    fn controls_cases<T: Float>() {
        // Given tagged records for controls and rules, when called, then the result equals the Rust call.
        let f = T::from_f64;
        let (s1, s2) = ([0.0,1.0,0.0,0.0,0.0,0.0,30.0], [1.0,2.0,5.0,2.0,0.0,0.0,10.0]); let rule_raw = [1.0,3.0,1.0,1.0,0.0,0.0,3.0,0.0,1.0,0.0,1.0,1.0,0.0];
        let head = [vec![1.0,0.0,1.0,50.0,14.0],s1.to_vec(),s2.to_vec(),vec![13.0],rule_raw.to_vec()].concat(); let links = [1.0,1.0,1.0,2.0];
        let (j, fx) = ([fluid::Junction { elevation: T::ZERO, demand: T::ZERO }], [fluid::FixedHead { head: f(50.0) }]);
        let simple = [fluid::SimpleControl { action: fluid::LinkAction { link: 0, command: fluid::LinkCommand::Close }, trigger: fluid::Trigger::Pressure { node: 0, cmp: fluid::Cmp::Above, value: f(30.0) } },
            fluid::SimpleControl { action: fluid::LinkAction { link: 1, command: fluid::LinkCommand::Setting(f(5.0)) }, trigger: fluid::Trigger::AtTime(f(10.0)) }];
        let premise = [fluid::Premise { join: fluid::Join::And, condition: fluid::Condition::Status { link: 0, open: true } }]; let then = [fluid::LinkAction { link: 1, command: fluid::LinkCommand::Close }];
        let rules = [fluid::Rule { premises: &premise, then_actions: &then, else_actions: &[], priority: Some(3) }];
        let controls = fluid::Controls::new(&j, &fx, 2, &simple, &rules).unwrap();
        let fresh = || [fluid::LinkState { open: true, setting: T::ONE }, fluid::LinkState { open: true, setting: T::TWO }];
        let expect = |changed: bool, s: &[fluid::LinkState<T>]| { let mut v = vec![f64::from(u8::from(changed))]; for l in s { v.extend([f64::from(u8::from(l.open)), l.setting.to_f64()]); } v };
        let mut s = fresh(); let changed = controls.apply_time(Some(f(5.0)), f(10.0), &mut s).unwrap(); assert!(changed);
        check::<T>("controls_apply_time", &[head.clone(), vec![5.0,1.0,10.0], links.to_vec()].concat(), expect(changed, &s));
        let mut s = fresh(); let changed = controls.apply_pressure(&[f(40.0)], &mut s).unwrap(); assert!(changed);
        check::<T>("controls_apply_pressure", &[head.clone(), vec![1.0,40.0], links.to_vec()].concat(), expect(changed, &s));
        let (cur, mut next) = (fresh(), fresh()); let changed = controls.apply_rules(&[f(40.0)], T::ZERO, &cur, &mut next).unwrap(); assert!(changed);
        check::<T>("controls_apply_rules", &[head, vec![1.0,40.0,0.0], links.to_vec()].concat(), expect(changed, &next));
    }
    #[test] fn given_controls_records_when_called_then_agree_with_rust_f64() { controls_cases::<f64>(); }
    #[test] fn given_controls_records_when_called_then_agree_with_rust_f32() { controls_cases::<f32>(); }
    #[test] fn given_bad_control_records_when_called_then_status_100() {
        let number = u32::try_from(FUNCTION_NAMES.iter().position(|n| n.to_bytes() == b"controls_apply_pressure").unwrap()).unwrap();
        STATE.with(|s| s.borrow_mut().args = vec![0.0,0.0,1.0,0.0,0.0,0.0,1.0,0.0,0.0,0.0,0.0,0.0,0.0]); assert_eq!(rm_fluidnetwork_wasm_call(number), 100);
        STATE.with(|s| s.borrow_mut().args = vec![0.0,0.0,0.0,0.0,0.0,1.0]); assert_eq!(rm_fluidnetwork_wasm_call(number), 100);
    }

    fn sections_cases<T: Float>() {
        use fluid::inp_sections as sec;
        let f = T::from_f64;
        let enc = |s: &str| { let mut v = vec![integer(s.len())]; v.extend(s.bytes().map(f64::from)); v };
        let text = "[PATTERNS]\nP1 1 2\nP1 3\n[CURVES]\nC1 0 30\nC1 10 20.5\n[PUMPS]\nPU1 A B HEAD C1 POWER 5 SPEED 0.9\n[VALVES]\nV1 A B 300 PRV 40 1.5\n[TIMES]\nDURATION 24:00\nHYDRAULIC TIMESTEP 30 min\n[JUNCTIONS]\nJ1 10.5 3\n[RESERVOIRS]\nR1 50\n[TANKS]\nT1 12 3 1 6 20\n[PIPES]\nP1 R1 J1 1000 12 100 0.25 OPEN\n[OPTIONS]\nUNITS GPM\nHEADLOSS D-W\n";
        let off = |s: &str| [integer(s.as_ptr() as usize - text.as_ptr() as usize), integer(s.len())];
        for (code, u) in [fluid::FlowUnits::Cfs, fluid::FlowUnits::Gpm, fluid::FlowUnits::Lps, fluid::FlowUnits::Cmd].into_iter().zip([0.0, 1.0, 5.0, 9.0]).map(|(u, c)| (c, u)) {
            check::<T>("inp_length_factor", &[code], vec![sec::inp_length_factor::<T>(u).to_f64()]); check::<T>("inp_diameter_factor", &[code], vec![sec::inp_diameter_factor::<T>(u).to_f64()]);
        }
        let mut pat = [T::ZERO; 4]; let n = sec::inp_pattern_read(text, "P1", &mut pat).unwrap();
        check::<T>("inp_pattern_read", &[enc(text), enc("P1"), vec![4.0]].concat(), [vec![integer(n)], pat.iter().take(n).map(|v| v.to_f64()).collect()].concat());
        let mut cv = [[T::ZERO; 2]; 4]; let n = sec::inp_curve_read(text, "C1", &mut cv).unwrap();
        check::<T>("inp_curve_read", &[enc(text), enc("C1"), vec![4.0]].concat(), [vec![integer(n)], cv.iter().take(n).flatten().map(|v| v.to_f64()).collect()].concat());
        let p = sec::inp_pump_read::<T>(text, 0).unwrap().unwrap();
        check::<T>("inp_pump_read", &[enc(text), vec![0.0]].concat(), [vec![1.0], off(p.id).to_vec(), off(p.node1).to_vec(), off(p.node2).to_vec(), off(p.curve.unwrap()).to_vec(), vec![1.0, p.power.unwrap().to_f64(), p.speed.to_f64()]].concat());
        check::<T>("inp_pump_read", &[enc(text), vec![1.0]].concat(), vec![0.0]);
        let v = sec::inp_valve_read::<T>(text, 0).unwrap().unwrap();
        check::<T>("inp_valve_read", &[enc(text), vec![0.0]].concat(), [vec![1.0], off(v.id).to_vec(), off(v.node1).to_vec(), off(v.node2).to_vec(), vec![0.0, v.diameter.to_f64(), v.setting.to_f64(), v.minor_loss.to_f64()]].concat());
        let t = sec::inp_times_read::<T>(text).unwrap();
        check::<T>("inp_times_read", &enc(text), vec![t.duration.to_f64(), t.hydraulic_step.to_f64(), t.pattern_step.to_f64()]);
        // Conversion and writer, against the Rust calls on tables read from the same text.
        let (mut ji, mut ri, mut ti, mut pi) = ([""], [""], [""], [""]);
        let mut jt = [fluid::Junction { elevation: T::ZERO, demand: T::ZERO }]; let mut rt = [fluid::FixedHead { head: T::ZERO }];
        let mut tt = [fluid::Tank { elevation: T::ZERO, init_level: T::ZERO, min_level: T::ZERO, max_level: T::ZERO, diameter: T::ZERO }];
        let mut pt = [fluid::Pipe { start: 0, end: 0, length: T::ZERO, diameter: T::ZERO, roughness: T::ZERO, minor_loss: T::ZERO, open: false }];
        let mut tables = fluid::InpTables { junction_ids: &mut ji, junctions: &mut jt, reservoir_ids: &mut ri, reservoirs: &mut rt, tank_ids: &mut ti, tanks: &mut tt, pipe_ids: &mut pi, pipes: &mut pt };
        let options = fluid::inp_read(text, &mut tables).unwrap();
        let mut buf = vec![0u8; 4096]; let n = sec::inp_write(options, &tables, &mut buf).unwrap();
        check::<T>("inp_write", &enc(text), buf.iter().take(n).map(|b| f64::from(*b)).collect());
        sec::inp_convert_si(fluid::FlowUnits::Gpm, &mut tables).unwrap();
        let mut want = vec![tables.junctions[0].elevation.to_f64(), tables.junctions[0].demand.to_f64(), tables.reservoirs[0].head.to_f64()];
        let tk = tables.tanks[0]; let pp = tables.pipes[0];
        want.extend([tk.elevation, tk.init_level, tk.min_level, tk.max_level, tk.diameter].map(Float::to_f64));
        want.extend([integer(pp.start), integer(pp.end), pp.length.to_f64(), pp.diameter.to_f64(), pp.roughness.to_f64(), pp.minor_loss.to_f64(), 1.0]);
        check::<T>("inp_convert_si", &[vec![1.0], enc(text)].concat(), want);
        let _ = f(0.0);
    }
    #[test] fn given_inp_sections_when_called_then_agree_with_rust_f64() { sections_cases::<f64>(); }
    #[test] fn given_inp_sections_when_called_then_agree_with_rust_f32() { sections_cases::<f32>(); }
    #[test] fn given_bad_inp_section_calls_when_run_then_error_statuses() {
        let number = |n: &str| u32::try_from(FUNCTION_NAMES.iter().position(|x| x.to_bytes() == n.as_bytes()).unwrap()).unwrap();
        let mut out = vec![];
        assert!(matches!(call::<f64>(number("inp_length_factor"), &[10.0], &mut out), Err(Fault::Core(_))));
        let bad = "[PUMPS]\nP A B ZZZ 1"; let mut args = vec![f64::from(u32::try_from(bad.len()).unwrap())]; args.extend(bad.bytes().map(f64::from)); args.push(0.0);
        assert!(matches!(call::<f64>(number("inp_pump_read"), &args, &mut out), Err(Fault::Core(fluid::Error::Parse { .. }))));
        assert!(matches!(call::<f64>(number("inp_times_read"), &[], &mut out), Err(Fault::BadCall(_))));
    }
    #[test] fn given_all_functions_when_called_then_core_bits_f64() { cases::<f64>(); }
    #[test] fn given_all_functions_when_called_then_core_bits_f32() { cases::<f32>(); }
    #[test] fn given_bad_calls_when_run_then_empty_results_and_status_100() {
        for (number,args) in [(0,vec![]),(u32::MAX,vec![1.0]),(0,vec![-1.0;4]),(10,vec![1.5,0.0])] { STATE.with(|s| { let mut s=s.borrow_mut();s.args=args;s.result=vec![1.0]; }); assert_eq!(rm_fluidnetwork_wasm_call(number),100); assert_eq!(rm_fluidnetwork_wasm_result_len(),0); assert_eq!(rm_fluidnetwork_wasm_call_f32(number),100); }
        assert_eq!(rm_fluidnetwork_wasm_args(16_777_217),0); assert_eq!(rm_fluidnetwork_wasm_call(14),100); assert_eq!(rm_fluidnetwork_wasm_function_name(u32::MAX),0);
        assert!(matches!(call::<f64>(0,&vec![0.0;LIMIT+1],&mut vec![]),Err(Fault::BadCall(_))));
    }
    #[test] fn given_core_errors_when_run_then_c_code_and_detail_per_module() {
        let net=vec![1.0,0.0,0.01,1.0,50.0,1.0,1.0,0.0,100.0,0.2,100.0,0.0,1.0];
        let cases=[("emitter_flow",vec![-1.0,0.5,20.0],257,"coefficient"),("reynolds",vec![0.1,0.0,0.000_001],513,"diameter"),("hazen_williams_loss",vec![0.1,-1.0,0.2,100.0],513,"length"),("ldlt_solve",vec![1.0,0.0,1.0],2,"junction"),("check_slices",[net.clone(),vec![0.0,1.0,0.0,0.0]].concat(),513,"work"),("gga_solve",[net,vec![0.0,0.0001,100.0,0.0,1.0,0.0,0.0]].concat(),1281,"work"),("inp_counts",vec![120.0],5,"line"),("manning_loss",vec![0.1,-1.0,0.2,0.01],513,"length"),("minor_loss",vec![0.1,0.0,2.0],513,"diameter"),("pipe_loss",vec![0.0,0.0,1.0,0.0,-1.0,0.2,100.0,0.0,1.0,0.1],513,"pipe"),("pump_curve_one_point",vec![-1.0,50.0],257,"flow"),("tank_area",vec![0.0,1.0,0.0,5.0,-1.0],257,"diameter"),("eps_run",vec![0.0,0.0,0.0,0.0,0.0,0.0,0.0,1.0,1.0,1.0,0.0001,100.0,0.0,0.0,0.0,0.0,0.0],1,"fixed")];
        for (name,args,code,field) in cases { let number=u32::try_from(FUNCTION_NAMES.iter().position(|n| n.to_bytes()==name.as_bytes()).unwrap()).unwrap(); for single in [false,true] { STATE.with(|s| s.borrow_mut().args=args.clone()); let got=if single { rm_fluidnetwork_wasm_call_f32(number) } else { rm_fluidnetwork_wasm_call(number) }; assert_eq!(got,code,"{name}"); STATE.with(|s| { let s=s.borrow(); assert_eq!(s.detail.code,code); assert_eq!(s.detail.field.iter().take_while(|c| **c!=0).map(|c| c.to_ne_bytes()[0]).collect::<Vec<_>>(),field.as_bytes(),"{name}"); assert_eq!(s.result.len(), 0); if name=="inp_counts" { assert_eq!(s.detail.index,1); assert_eq!(s.detail.set,capi::RM_FLUIDNETWORK_DETAIL_INDEX); } }); } }
    }
    #[test] fn given_tank_curves_when_run_then_equals_rust_call_and_bad_curves_refused() {
        // Given a tank with a linear volume curve, when called by number, then the result equals the Rust call; a curve count that does not match the tanks is refused.
        for single in [false,true] { for trap in [false,true] { let name=if trap { "eps_run_curve_trap" } else { "eps_run_curve_euler" };
            let number=u32::try_from(FUNCTION_NAMES.iter().position(|n| n.to_bytes()==name.as_bytes()).unwrap()).unwrap();
            let j=[fluid::Junction { elevation:0.0,demand:0.01 }]; let tanks=[fluid::Tank { elevation:20.0,init_level:3.0,min_level:0.0,max_level:4.0,diameter:2.0 }];
            let pipes=[fluid::Pipe { start:1,end:0,length:100.0,diameter:0.3,roughness:120.0,minor_loss:0.0,open:true }];
            let model=fluid::EpsModel { junctions:&j,reservoirs:&[],tanks:&tanks,pipes:&pipes,law:fluid::Law::HazenWilliams,pattern:&[1.0],pattern_step:100.0,hydraulic_step:100.0,steps:1 };
            let curve=[[0.0,0.0],[4.0,8.0]]; let options=fluid::Options { tolerance:0.0001,max_iterations:100 };
            let (mut work,mut js,mut fx)=(vec![0.0;8],j,[fluid::FixedHead { head:0.0 }]); let (mut h,mut q,mut l)=([0.0],[0.0],[0.0;2]);
            let (b,r)=(fluid::EpsBuffers { work:&mut work,junctions:&mut js,fixed:&mut fx },fluid::EpsResults { heads:&mut h,flows:&mut q,levels:&mut l });
            if trap { fluid::eps_curve::eps_run_curve_trap(&model,&[&curve],&options,b,r).unwrap(); } else { fluid::eps_curve::eps_run_curve_euler(&model,&[&curve],&options,b,r).unwrap(); }
            let args=|counts:Vec<f64>| { let mut a=vec![1.0,0.0,0.01, 0.0, 1.0,20.0,3.0,0.0,4.0,2.0, 1.0,1.0,0.0,100.0,0.3,120.0,0.0,1.0, 0.0,0.0, 1.0,1.0, 100.0,100.0,1.0]; a.push(counts.len() as f64); a.extend(counts.iter().copied()); if counts==[2.0] { a.extend([0.0,0.0,4.0,8.0]); } a.extend([0.0001,100.0, 8.0]); a.extend([0.0;8]); a.extend([1.0,0.0,1.0, 1.0,0.0, 1.0,0.0, 1.0,0.0, 0.0,0.0]); a };
            STATE.with(|s| s.borrow_mut().args=args(vec![2.0]));
            let code=if single { rm_fluidnetwork_wasm_call_f32(number) } else { rm_fluidnetwork_wasm_call(number) };
            if !single { assert_eq!(code,0,"{name}"); STATE.with(|s| { let s=s.borrow(); let want:Vec<f64>=h.iter().chain(&q).chain(&l).copied().collect(); assert_eq!(s.result.len(),want.len()); for (g,w) in s.result.iter().zip(want) { assert!((g-w).abs()<=1e-9*(1.0+w.abs()),"{name}: {g} != {w}"); } }); }
            STATE.with(|s| s.borrow_mut().args=args(vec![]));
            let bad=if single { rm_fluidnetwork_wasm_call_f32(number) } else { rm_fluidnetwork_wasm_call(number) }; assert_ne!(bad,0,"{name}"); STATE.with(|s| assert_eq!(s.borrow().result.len(),0));
        } }
    }
    #[test] fn given_catalogue_when_checked_then_matches_c_exports() {
        let source=include_str!("../../capi/src/lib.rs"); let names:Vec<_>=source.lines().filter(|s| s.starts_with("export!(") && !s.contains("rm_fluidnetwork_eps_run_curve_")).map(|s| s.split("rm_fluidnetwork_").nth(1).unwrap().split(',').next().unwrap()).collect(); assert_eq!(names.len(),60); for (a,b) in names.iter().zip(FUNCTION_NAMES) { assert_eq!(a.as_bytes(),b.to_bytes()); }
    }
}
