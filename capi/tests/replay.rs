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
    vec![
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
    ]
}

/// Expected C code and detail field for a core error: the table is core error name to C position.
fn expected(e: &Error, params: &[&str]) -> Result<(i32, String), String> {
    match e {
        Error::InvalidInput { name, .. } => {
            let at = params
                .iter()
                .position(|p| p == name)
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
    let (mut diffs, mut used) = (Vec::new(), vec![0; funcs.len()]);
    for (file, text, single) in FILES {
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
