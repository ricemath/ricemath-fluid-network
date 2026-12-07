//! Fixture rows replayed through the exported C functions against the Rust core, and a thread test.
#![cfg(test)]
use ricemath_fluid_network::{self as fluid, Error, Float};
use ricemath_fluid_network_capi::{self as capi, RmFluidnetworkErrorDetail as Detail};

const VALUES: &str = include_str!("../../tests/fixtures/values.tsv");
const VALUES_F32: &str = include_str!("../../tests/fixtures/values_f32.tsv");
const COLEBROOK: &str = include_str!("../../tests/data/colebrook.tsv");
const COLEBROOK_F32: &str = include_str!("../../tests/data/colebrook_f32.tsv");
const EXPLICIT: &str = include_str!("../../tests/data/friction_explicit.tsv");
const EXPLICIT_F32: &str = include_str!("../../tests/data/friction_explicit_f32.tsv");
/// Fixture files: name, text, true for the f32 twin.
const FILES: [(&str, &str, bool); 6] = [
    ("values", VALUES, false),
    ("values_f32", VALUES_F32, true),
    ("colebrook", COLEBROOK, false),
    ("colebrook_f32", COLEBROOK_F32, true),
    ("friction_explicit", EXPLICIT, false),
    ("friction_explicit_f32", EXPLICIT_F32, true),
];
const MAX_LINES: usize = 20;

/// Output values as bit patterns (f32 widened exactly) and a value no call writes.
trait Flat: Copy {
    fn flat(self) -> Vec<u64>;
    fn poison() -> Self;
}
impl Flat for f64 {
    fn flat(self) -> Vec<u64> {
        vec![self.to_bits()]
    }
    fn poison() -> Self {
        f64::NAN
    }
}
impl Flat for f32 {
    fn flat(self) -> Vec<u64> {
        vec![f64::from(self).to_bits()]
    }
    fn poison() -> Self {
        f32::NAN
    }
}
impl<T: Flat, const N: usize> Flat for [T; N] {
    fn flat(self) -> Vec<u64> {
        self.into_iter().flat_map(Flat::flat).collect()
    }
    fn poison() -> Self {
        core::array::from_fn(|_| T::poison())
    }
}

/// What the C function did: code, output bits, the first output before the call, and detail field.
struct CCall {
    code: i32,
    bits: Vec<u64>,
    before: Vec<u64>,
    field: String,
}
type Run = fn(&[f64]) -> (Result<Vec<u64>, Error>, CCall);

/// Calls the core result and the C function with separate buffers.
fn both<R: Flat>(
    result: Result<R, Error>,
    c: impl FnOnce(*mut R, *mut Detail) -> i32,
) -> (Result<Vec<u64>, Error>, CCall) {
    let mut out = R::poison();
    let mut detail = Detail::default();
    let before = out.flat();
    let code = c(&raw mut out, &raw mut detail);
    let field: Vec<u8> = detail
        .field
        .iter()
        .map(|b| b.to_ne_bytes()[0])
        .take_while(|b| *b != 0)
        .collect();
    let field = String::from_utf8_lossy(&field).into_owned();
    (
        result.map(Flat::flat),
        CCall {
            code,
            bits: out.flat(),
            before,
            field,
        },
    )
}

/// One function: the fixture name, leading entry columns to drop, C parameter names, f64 and f32 runs.
struct Func {
    name: &'static str,
    skip: usize,
    params: &'static [&'static str],
    f64: Run,
    f32: Run,
}
/// Closure that calls core path and C name for the type `$t`, with the arguments at the given indices.
macro_rules! run_as {
    ($t:ty, $core:path, $c:path, [$($i:literal),*]) => {
        |a: &[f64]| both($core($(<$t as Float>::from_f64(a[$i])),*), |o, d| {
            // SAFETY: both pointers are live, aligned and disjoint locals of `both`.
            unsafe { $c($(<$t as Float>::from_f64(a[$i]),)* o, d) }
        })
    };
}
/// The only place that names a function: fixture name, entry columns, parameters, core, C f64, C f32.
macro_rules! func {
    ($name:literal, $skip:literal, [$($p:literal $i:literal),*], $core:path, $c64:path, $c32:path) => {
        Func { name: $name, skip: $skip, params: &[$($p),*],
            f64: run_as!(f64, $core, $c64, [$($i),*]), f32: run_as!(f32, $core, $c32, [$($i),*]) }
    };
}
fn table() -> Vec<Func> {
    let mut all = vec![
        func!("reynolds", 0, ["q" 0, "diameter" 1, "viscosity" 2], fluid::reynolds, capi::rm_fluidnetwork_reynolds, capi::rm_fluidnetwork_reynolds_f32),
        func!("darcy_friction_factor", 0, ["re" 0, "rel_roughness" 1], fluid::darcy_friction_factor, capi::rm_fluidnetwork_darcy_friction_factor, capi::rm_fluidnetwork_darcy_friction_factor_f32),
        func!("darcy_weisbach_loss", 1, ["q" 0, "length" 1, "diameter" 2, "roughness" 3, "viscosity" 4], fluid::darcy_weisbach_loss, capi::rm_fluidnetwork_darcy_weisbach_loss, capi::rm_fluidnetwork_darcy_weisbach_loss_f32),
        func!("manning_loss", 1, ["q" 0, "length" 1, "diameter" 2, "n" 3], fluid::manning_loss, capi::rm_fluidnetwork_manning_loss, capi::rm_fluidnetwork_manning_loss_f32),
        func!("minor_loss", 1, ["q" 0, "diameter" 1, "k" 2], fluid::minor_loss, capi::rm_fluidnetwork_minor_loss, capi::rm_fluidnetwork_minor_loss_f32),
        func!("hazen_williams_loss", 1, ["q" 0, "length" 1, "diameter" 2, "c" 3], fluid::hazen_williams_loss, capi::rm_fluidnetwork_hazen_williams_loss, capi::rm_fluidnetwork_hazen_williams_loss_f32),
        func!("hazen_williams_resistance", 0, ["length" 0, "diameter" 1, "c" 2], fluid::hazen_williams_resistance, capi::rm_fluidnetwork_hazen_williams_resistance, capi::rm_fluidnetwork_hazen_williams_resistance_f32),
        func!("emitter_flow", 1, ["coefficient" 0, "exponent" 1, "pressure" 2], fluid::emitter_flow, capi::rm_fluidnetwork_emitter_flow, capi::rm_fluidnetwork_emitter_flow_f32),
        func!("pressure_demand", 1, ["required" 0, "p_min" 1, "p_required" 2, "pressure" 3, "exponent" 4], fluid::pressure_demand, capi::rm_fluidnetwork_pressure_demand, capi::rm_fluidnetwork_pressure_demand_f32),
        func!("colebrook_friction_factor", 1, ["re" 0, "rel_roughness" 1], fluid::darcy::colebrook_friction_factor, capi::rm_fluidnetwork_colebrook_friction_factor, capi::rm_fluidnetwork_colebrook_friction_factor_f32),
        func!("churchill_friction_factor", 0, ["re" 0, "rel_roughness" 1], fluid::darcy::churchill_friction_factor, capi::rm_fluidnetwork_churchill_friction_factor, capi::rm_fluidnetwork_churchill_friction_factor_f32),
        func!("haaland_friction_factor", 0, ["re" 0, "rel_roughness" 1], fluid::darcy::haaland_friction_factor, capi::rm_fluidnetwork_haaland_friction_factor, capi::rm_fluidnetwork_haaland_friction_factor_f32),
    ];
    all.extend(extra());
    all
}

/// Tank arguments are the first five columns; `$extra` are the later column indices.
macro_rules! tank_run {
    ($t:ty, $core:path, $c:path, [$($i:literal),*]) => {
        |a: &[f64]| {
            let tk = fluid::Tank {
                elevation: <$t as Float>::from_f64(a[0]),
                init_level: <$t as Float>::from_f64(a[1]),
                min_level: <$t as Float>::from_f64(a[2]),
                max_level: <$t as Float>::from_f64(a[3]),
                diameter: <$t as Float>::from_f64(a[4]),
            };
            let rt = capi::RmTank::from(tk);
            both($core(&tk, $(<$t as Float>::from_f64(a[$i])),*), |o, d| {
                // SAFETY: tank, output and detail are live, aligned and disjoint locals.
                unsafe { $c(&raw const rt, $(<$t as Float>::from_f64(a[$i]),)* o, d) }
            })
        }
    };
}
macro_rules! tank_func {
    ($name:literal, [$($p:literal $i:literal),*], $core:path, $c64:path, $c32:path) => {
        Func { name: $name, skip: 0, params: &[TANK, $($p),*],
            f64: tank_run!(f64, $core, $c64, [$($i),*]), f32: tank_run!(f32, $core, $c32, [$($i),*]) }
    };
}
/// The C tank parameter and the core field names it stands for.
const TANK: &str = "tank|elevation|init_level|min_level|max_level|diameter";
/// Fixture rows with a pump curve `[h0, r, c]` in columns 0 to 2.
macro_rules! curve_run {
    ($t:ty, $core:path, $c:path, [$($i:literal),*]) => {
        |a: &[f64]| {
            let curve: [$t; 3] = [
                <$t as Float>::from_f64(a[0]),
                <$t as Float>::from_f64(a[1]),
                <$t as Float>::from_f64(a[2]),
            ];
            both($core(curve, $(<$t as Float>::from_f64(a[$i])),*), |o, d| {
                // SAFETY: curve, output and detail are live, aligned and disjoint locals.
                unsafe { $c(&raw const curve, $(<$t as Float>::from_f64(a[$i]),)* o, d) }
            })
        }
    };
}
/// Pattern rows: count, factors, step, time.
macro_rules! pattern_run {
    ($t:ty, $c:path) => {
        |a: &[f64]| {
            let n = a.len().saturating_sub(2);
            let factors: Vec<$t> = a[..n].iter().map(|v| <$t as Float>::from_f64(*v)).collect();
            let (step, time) = (
                <$t as Float>::from_f64(a[n]),
                <$t as Float>::from_f64(a[n + 1]),
            );
            both(fluid::pattern_factor(&factors, step, time), |o, d| {
                // SAFETY: the factor slice, output and detail are live, aligned and disjoint.
                unsafe { $c(factors.as_ptr(), factors.len(), step, time, o, d) }
            })
        }
    };
}
fn extra() -> Vec<Func> {
    vec![
        Func {
            name: "pump_curve_one_point",
            skip: 1,
            params: &["flow", "head"],
            f64: |a| {
                both(fluid::pump_curve_one_point(a[0], a[1]), |o, d| {
                    // SAFETY: output and detail are live, aligned and disjoint locals.
                    unsafe { capi::rm_fluidnetwork_pump_curve_one_point(a[0], a[1], o, d) }
                })
            },
            f32: |a| {
                let (x, y) = (
                    <f32 as Float>::from_f64(a[0]),
                    <f32 as Float>::from_f64(a[1]),
                );
                both(fluid::pump_curve_one_point(x, y), |o, d| {
                    // SAFETY: output and detail are live, aligned and disjoint locals.
                    unsafe { capi::rm_fluidnetwork_pump_curve_one_point_f32(x, y, o, d) }
                })
            },
        },
        Func {
            name: "pump_gain",
            skip: 1,
            params: &["curve", "speed", "q"],
            f64: curve_run!(
                f64,
                fluid::pump_gain,
                capi::rm_fluidnetwork_pump_gain,
                [3, 4]
            ),
            f32: curve_run!(
                f32,
                fluid::pump_gain,
                capi::rm_fluidnetwork_pump_gain_f32,
                [3, 4]
            ),
        },
        tank_func!(
            "tank_area",
            [],
            fluid::tank_area,
            capi::rm_fluidnetwork_tank_area,
            capi::rm_fluidnetwork_tank_area_f32
        ),
        tank_func!("tank_volume", ["level" 5], fluid::tank_volume, capi::rm_fluidnetwork_tank_volume, capi::rm_fluidnetwork_tank_volume_f32),
        tank_func!("tank_step", ["level" 5, "inflow" 6, "dt" 7], fluid::tank_step, capi::rm_fluidnetwork_tank_step, capi::rm_fluidnetwork_tank_step_f32),
        Func {
            name: "pattern_factor",
            skip: 1,
            params: &["factors", "factors_len", "step", "time"],
            f64: pattern_run!(f64, capi::rm_fluidnetwork_pattern_factor),
            f32: pattern_run!(f32, capi::rm_fluidnetwork_pattern_factor_f32),
        },
    ]
}

/// Expected C code and detail field for a core error: the table is core error name to C position.
fn expected(e: &Error, params: &[&str]) -> Result<(i32, String), String> {
    match e {
        Error::InvalidInput { name, .. } => {
            let at = params
                .iter()
                .position(|p| p.split('|').any(|n| n == *name))
                .ok_or_else(|| format!("core error name {name:?} is not in the table"))?;
            let code = i32::try_from((at + 1) * 256 + 1).map_err(|_| "position".to_string())?;
            Ok((code, (*name).to_string()))
        }
        Error::NoValue { .. } => Ok((4, String::new())),
        other => Err(format!("core error {other:?} is not in the table")),
    }
}
/// The difference of one row, if any.
fn compare(f: &Func, result: &Result<Vec<u64>, Error>, c: &CCall) -> Option<String> {
    match result {
        Ok(bits) if c.code == 0 && c.bits == *bits => None,
        Ok(bits) => Some(format!(
            "core {bits:x?}, C code {} bits {:x?}",
            c.code, c.bits
        )),
        Err(e) => match expected(e, f.params) {
            Err(m) => Some(m),
            Ok((code, field)) if c.code == code && c.bits == c.before && c.field == field => None,
            Ok((code, field)) => Some(format!(
                "core {e:?}: want code {code} field {field:?} out untouched; C code {} field {:?} out changed {}",
                c.code,
                c.field,
                c.bits != c.before
            )),
        },
    }
}
/// Rows of the named functions in one file: (function index, arguments after the entry columns).
fn rows(text: &str, funcs: &[Func]) -> (Vec<(usize, Vec<f64>)>, usize) {
    let (mut found, mut skipped) = (Vec::new(), 0);
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
    {
        let mut cols = line.split('\t');
        let (name, args) = (cols.next().unwrap_or(""), cols.next().unwrap_or(""));
        let Some(at) = funcs.iter().position(|f| f.name == name) else {
            skipped += 1;
            continue;
        };
        let values: Option<Vec<f64>> = args
            .split(',')
            .skip(funcs[at].skip)
            .map(|v| v.parse().ok())
            .collect();
        match values {
            Some(v) => found.push((at, v)),
            None => skipped += 1,
        }
    }
    (found, skipped)
}
/// Replays every row of the files; returns the diff lines and the rows used per function.
fn replay(funcs: &[Func]) -> (Vec<String>, Vec<usize>) {
    replay_in(funcs, &FILES)
}
/// Replays every row of the given files; returns the diff lines and the rows used per function.
fn replay_in(funcs: &[Func], files: &[(&str, &str, bool)]) -> (Vec<String>, Vec<usize>) {
    let (mut diffs, mut used) = (Vec::new(), vec![0; funcs.len()]);
    for &(file, text, single) in files {
        let (found, skipped) = rows(text, funcs);
        println!("{file}: {} rows used, {skipped} skipped", found.len());
        for (at, args) in found {
            let f = &funcs[at];
            used[at] += 1;
            let (core, c) = if single {
                (f.f32)(&args)
            } else {
                (f.f64)(&args)
            };
            if let Some(d) = compare(f, &core, &c) {
                diffs.push(format!("{file} {} {args:?}: {d}", f.name));
            }
        }
    }
    (diffs, used)
}
fn fail_with(diffs: &[String]) -> String {
    let more = diffs.len().saturating_sub(MAX_LINES);
    format!(
        "{} differences:\n{}\n({more} more)",
        diffs.len(),
        diffs
            .iter()
            .take(MAX_LINES)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    )
}

#[test]
fn every_row_matches_the_core() {
    let funcs = table();
    let (diffs, used) = replay(&funcs);
    for (f, n) in funcs.iter().zip(&used) {
        println!("{}: {n} rows", f.name);
    }
    assert!(
        used.iter().all(|n| *n > 0),
        "a function had no rows: {used:?}"
    );
    assert!(diffs.is_empty(), "{}", fail_with(&diffs));
}

#[test]
fn a_wrong_core_function_is_named() {
    let wrong = vec![func!(
        "churchill_friction_factor", 0, ["re" 0, "rel_roughness" 1],
        fluid::darcy::churchill_friction_factor, capi::rm_fluidnetwork_haaland_friction_factor, capi::rm_fluidnetwork_haaland_friction_factor_f32
    )];
    let (diffs, _) = replay(&wrong);
    assert!(!diffs.is_empty(), "a wrong binding was not found");
    assert!(
        diffs
            .iter()
            .all(|d| d.contains("churchill_friction_factor")),
        "{}",
        fail_with(&diffs)
    );
}

#[test]
fn four_threads_equal_the_serial_run() {
    let all = table();
    let names = [
        "reynolds",
        "minor_loss",
        "hazen_williams_loss",
        "emitter_flow",
    ];
    let funcs: Vec<Func> = all
        .into_iter()
        .filter(|f| names.contains(&f.name))
        .collect();
    assert_eq!(funcs.len(), names.len());
    let (calls, _) = rows(VALUES, &funcs);
    let serial: Vec<(i32, Vec<u64>)> = calls
        .iter()
        .map(|(at, a)| {
            let c = (funcs[*at].f64)(a).1;
            (c.code, c.bits)
        })
        .collect();
    let (funcs, calls, serial) = (&funcs, &calls, &serial);
    let bad: Vec<String> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..4)
            .map(|t| {
                s.spawn(move || {
                    let mut bad = Vec::new();
                    for round in 0..3 {
                        let start = (t * 3 + round) * calls.len() / 12;
                        for k in 0..calls.len() {
                            let i = (start + k) % calls.len();
                            let c = (funcs[calls[i].0].f64)(&calls[i].1).1;
                            if (c.code, &c.bits) != (serial[i].0, &serial[i].1) {
                                bad.push(format!(
                                    "thread {t} round {round} row {i} {}",
                                    funcs[calls[i].0].name
                                ));
                            }
                        }
                    }
                    bad
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| {
                h.join()
                    .unwrap_or_else(|_| vec!["thread panicked".to_string()])
            })
            .collect()
    });
    println!("{} calls per thread round", calls.len());
    assert!(bad.is_empty(), "{}", fail_with(&bad));
}

/// Fixture files of `tests/data` with pump inverse and tank time rows: name, text, true for the f32 twin.
const DATA: [(&str, &str, bool); 6] = [
    (
        "pump_inverse",
        include_str!("../../tests/data/pump_inverse.tsv"),
        false,
    ),
    (
        "pump_inverse_f32",
        include_str!("../../tests/data/pump_inverse_f32.tsv"),
        true,
    ),
    (
        "tank_curve",
        include_str!("../../tests/data/tank_curve.tsv"),
        false,
    ),
    (
        "tank_curve_f32",
        include_str!("../../tests/data/tank_curve_f32.tsv"),
        true,
    ),
    (
        "tank_time",
        include_str!("../../tests/data/tank_time.tsv"),
        false,
    ),
    (
        "tank_time_f32",
        include_str!("../../tests/data/tank_time_f32.tsv"),
        true,
    ),
];

/// One function with a typed body: inside `$body`, `T` is the float type and `c` the C function.
macro_rules! typed {
    ($name:literal, $skip:literal, $params:expr, $c64:path, $c32:path, |$a:ident| $body:block) => {
        Func {
            name: $name,
            skip: $skip,
            params: $params,
            f64: |$a| {
                type T = f64;
                use $c64 as c;
                $body
            },
            f32: |$a| {
                type T = f32;
                use $c32 as c;
                $body
            },
        }
    };
}
/// The arguments as values of `T`.
fn cast<T: Float>(a: &[f64]) -> Vec<T> {
    a.iter().map(|v| T::from_f64(*v)).collect()
}
/// A small whole number written as a float in a fixture, or `u8::MAX` for another value.
fn small(v: f64) -> u8 {
    (0_u8..=254)
        .find(|i| f64::from(*i).to_bits() == v.to_bits())
        .unwrap_or(u8::MAX)
}
/// Curve pairs after the leading count column `n`.
fn curve_pairs<T: Float>(v: &[T], n: usize) -> Vec<[T; 2]> {
    v.get(1..)
        .unwrap_or(&[])
        .chunks_exact(2)
        .take(n)
        .map(|c| [c[0], c[1]])
        .collect()
}
/// Number of curve pairs in a row with `tail` scalar columns after them.
fn pair_count(a: &[f64], tail: usize) -> usize {
    a.len().saturating_sub(1 + tail) / 2
}
/// The C pipe parameter and the core field names it stands for.
const PIPE: &str = "pipe|length|diameter|roughness|minor_loss";
/// Flow unit codes 0 to 9 in the order of PLAN.md section 'Fixture layout'.
const UNITS: [fluid::FlowUnits; 10] = [
    fluid::FlowUnits::Cfs,
    fluid::FlowUnits::Gpm,
    fluid::FlowUnits::Mgd,
    fluid::FlowUnits::Imgd,
    fluid::FlowUnits::Afd,
    fluid::FlowUnits::Lps,
    fluid::FlowUnits::Lpm,
    fluid::FlowUnits::Mld,
    fluid::FlowUnits::Cmh,
    fluid::FlowUnits::Cmd,
];
/// Struct and array functions of `values.tsv`, replayed in f64 and f32.
fn structured() -> Vec<Func> {
    vec![
        typed!(
            "pump_curve_three_points",
            1,
            &["points"],
            capi::rm_fluidnetwork_pump_curve_three_points,
            capi::rm_fluidnetwork_pump_curve_three_points_f32,
            |a| {
                let v = cast::<T>(a);
                let points = [[v[0], v[1]], [v[2], v[3]], [v[4], v[5]]];
                both(fluid::pump_curve_three_points(points), |o, d| {
                    // SAFETY: points, output and detail are live, aligned and disjoint locals.
                    unsafe { c(&raw const points, o, d) }
                })
            }
        ),
        typed!(
            "pipe_loss",
            1,
            &["law|viscosity", PIPE, "q"],
            capi::rm_fluidnetwork_pipe_loss,
            capi::rm_fluidnetwork_pipe_loss_f32,
            |a| {
                let v = cast::<T>(a);
                let kind = small(a[0]);
                let law = match kind {
                    0 => fluid::Law::HazenWilliams,
                    1 => fluid::Law::DarcyWeisbach { viscosity: v[1] },
                    _ => fluid::Law::ChezyManning,
                };
                let pipe = fluid::Pipe {
                    start: 0,
                    end: 1,
                    length: v[3],
                    diameter: v[4],
                    roughness: v[5],
                    minor_loss: v[6],
                    open: true,
                };
                let (rl, rp) = (
                    capi::RmLaw {
                        kind: i32::from(kind),
                        viscosity: v[1],
                    },
                    capi::RmPipe::from(pipe),
                );
                both(fluid::pipe_loss(law, &pipe, v[2]), |o, d| {
                    // SAFETY: pipe, output and detail are live, aligned and disjoint locals.
                    unsafe { c(rl, &raw const rp, v[2], o, d) }
                })
            }
        ),
        typed!(
            "flow_unit_factor",
            0,
            &["units"],
            capi::rm_fluidnetwork_flow_unit_factor,
            capi::rm_fluidnetwork_flow_unit_factor_f32,
            |a| {
                let code = small(a[0]);
                // The core takes an enum; a code outside it is the C input error of `units`.
                let want = UNITS.get(usize::from(code)).map_or(
                    Err(Error::InvalidInput {
                        name: "units",
                        reason: "unknown flow unit code",
                    }),
                    |u| Ok(fluid::flow_unit_factor::<T>(*u)),
                );
                both(want, |o, d| {
                    // SAFETY: output and detail are live, aligned and disjoint locals.
                    unsafe { c(i32::from(code), o, d) }
                })
            }
        ),
    ]
}
/// Functions of the `tests/data` files, replayed in f64 and f32.
fn data_table() -> Vec<Func> {
    let mut funcs = vec![
        typed!(
            "pump_flow_at_head",
            1,
            &["curve", "speed", "head"],
            capi::rm_fluidnetwork_pump_flow_at_head,
            capi::rm_fluidnetwork_pump_flow_at_head_f32,
            |a| {
                let v = cast::<T>(a);
                let curve = [v[0], v[1], v[2]];
                both(fluid::pump::pump_flow_at_head(curve, v[3], v[4]), |o, d| {
                    // SAFETY: curve, output and detail are live, aligned and disjoint locals.
                    unsafe { c(&raw const curve, v[3], v[4], o, d) }
                })
            }
        ),
        typed!(
            "tank_fill_time",
            0,
            &[TANK, "level", "inflow"],
            capi::rm_fluidnetwork_tank_fill_time,
            capi::rm_fluidnetwork_tank_fill_time_f32,
            |a| {
                let v = cast::<T>(a);
                let tk = fluid::Tank {
                    elevation: v[0],
                    init_level: v[1],
                    min_level: v[2],
                    max_level: v[3],
                    diameter: v[4],
                };
                let rt = capi::RmTank::from(tk);
                both(fluid::tank::tank_fill_time(&tk, v[5], v[6]), |o, d| {
                    // SAFETY: tank, output and detail are live, aligned and disjoint locals.
                    unsafe { c(&raw const rt, v[5], v[6], o, d) }
                })
            }
        ),
    ];
    funcs.extend(curve_table());
    funcs
}
/// Curve tank functions of the `tests/data` files, replayed in f64 and f32.
fn curve_table() -> Vec<Func> {
    vec![
        typed!(
            "curve_tank_volume",
            0,
            &["curve", "curve_len", "level"],
            capi::rm_fluidnetwork_curve_tank_volume,
            capi::rm_fluidnetwork_curve_tank_volume_f32,
            |a| {
                let v = cast::<T>(a);
                let n = pair_count(a, 1);
                let p = curve_pairs(&v, n);
                let level = v[v.len() - 1];
                both(fluid::tank::curve_tank_volume(&p, level), |o, d| {
                    // SAFETY: curve, output and detail are live, aligned and disjoint.
                    unsafe { c(p.as_ptr(), p.len(), level, o, d) }
                })
            }
        ),
        typed!(
            "curve_tank_level",
            0,
            &["curve", "curve_len", "volume"],
            capi::rm_fluidnetwork_curve_tank_level,
            capi::rm_fluidnetwork_curve_tank_level_f32,
            |a| {
                let v = cast::<T>(a);
                let n = pair_count(a, 1);
                let p = curve_pairs(&v, n);
                let volume = v[v.len() - 1];
                both(fluid::tank::curve_tank_level(&p, volume), |o, d| {
                    // SAFETY: curve, output and detail are live, aligned and disjoint.
                    unsafe { c(p.as_ptr(), p.len(), volume, o, d) }
                })
            }
        ),
        typed!(
            "curve_tank_fill_time",
            0,
            &["curve", "curve_len", "level", "inflow"],
            capi::rm_fluidnetwork_curve_tank_fill_time,
            capi::rm_fluidnetwork_curve_tank_fill_time_f32,
            |a| {
                let v = cast::<T>(a);
                let n = pair_count(a, 2);
                let p = curve_pairs(&v, n);
                let (level, inflow) = (v[v.len() - 2], v[v.len() - 1]);
                both(
                    fluid::tank::curve_tank_fill_time(&p, level, inflow),
                    |o, d| {
                        // SAFETY: curve, output and detail are live, aligned and disjoint.
                        unsafe { c(p.as_ptr(), p.len(), level, inflow, o, d) }
                    },
                )
            }
        ),
        typed!(
            "curve_tank_step",
            0,
            &["curve", "curve_len", "level", "inflow", "dt"],
            capi::rm_fluidnetwork_curve_tank_step,
            capi::rm_fluidnetwork_curve_tank_step_f32,
            |a| {
                let v = cast::<T>(a);
                let n = pair_count(a, 3);
                let p = curve_pairs(&v, n);
                let (level, inflow, dt) = (v[v.len() - 3], v[v.len() - 2], v[v.len() - 1]);
                both(
                    fluid::tank::curve_tank_step(&p, level, inflow, dt),
                    |o, d| {
                        // SAFETY: curve, output and detail are live, aligned and disjoint.
                        unsafe { c(p.as_ptr(), p.len(), level, inflow, dt, o, d) }
                    },
                )
            }
        ),
    ]
}

/// Replays the functions over the files and fails with the differences or a function with no rows.
fn replay_all(funcs: &[Func], files: &[(&str, &str, bool)]) {
    let (diffs, used) = replay_in(funcs, files);
    for (f, n) in funcs.iter().zip(&used) {
        println!("{}: {n} rows", f.name);
    }
    assert!(
        used.iter().all(|n| *n > 0),
        "a function had no rows: {used:?}"
    );
    assert!(diffs.is_empty(), "{}", fail_with(&diffs));
}

#[test]
fn struct_and_array_rows_match_the_core_in_f64_and_f32() {
    replay_all(&structured(), &FILES);
}

#[test]
fn pump_inverse_and_tank_time_rows_match_the_core_in_f64_and_f32() {
    replay_all(&data_table(), &DATA);
}

/// Functions with fixture rows that this replay does not run, each with the reason.
const EXCLUDED: [(&str, &str); 4] = [
    (
        "inp_counts",
        "row arguments are input file numbers; the text is decoded only by tests/common/mod.rs of the core crate",
    ),
    (
        "inp_read",
        "row arguments are input file numbers; the text is decoded only by tests/common/mod.rs of the core crate",
    ),
    (
        "gga_solve",
        "row value is one entry of a solved network; needs callback, scratch and network decoding",
    ),
    (
        "eps_run",
        "row value is one entry of a multi-step run; needs model, buffer and pattern decoding",
    ),
];

#[test]
fn every_fixture_function_is_replayed_or_excluded_with_a_reason() {
    let mut funcs = table();
    funcs.extend(structured());
    funcs.extend(data_table());
    let mut named: Vec<&str> = Vec::new();
    for (_, text, _) in FILES.iter().chain(DATA.iter()) {
        for line in text
            .lines()
            .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
        {
            let name = line.split('\t').next().unwrap_or("");
            if !name.is_empty() && !named.contains(&name) {
                named.push(name);
            }
        }
    }
    let missing: Vec<&str> = named
        .into_iter()
        .filter(|n| !funcs.iter().any(|f| f.name == *n) && !EXCLUDED.iter().any(|(e, _)| e == n))
        .collect();
    assert!(
        missing.is_empty(),
        "fixture functions neither replayed nor excluded: {missing:?}"
    );
    for (name, reason) in EXCLUDED {
        assert!(!reason.is_empty(), "{name} has no reason");
        assert!(
            !funcs.iter().any(|f| f.name == name),
            "{name} is replayed and excluded"
        );
    }
}
