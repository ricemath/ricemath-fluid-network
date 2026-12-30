//! Pins the plain (no uncertainty) public API: each public Rust signature, each function of the C
//! header and the result bits (f64 and f32) of each public scalar function at three normal points.
//!
//! The pinned data is `tests/data/plain_api.txt`. The test reads it and the sources; it never writes
//! it. To write the data again, run from the repository root:
//!
//! `PLAIN_API_PIN_OUT=tests/data/plain_api.txt cargo test -q --test plain_api_unchanged write_pin_data`
//!
//! A new function is allowed. A pinned signature or result that changes or is missing fails the test.

// not here: available: a yes or no answer of the build, no number result
// not here: controls_apply_pressure: the C name of a rule table call; the Rust call has no scalar result
// not here: controls_apply_rules: the C name of a rule table call; the Rust call has no scalar result
// not here: controls_apply_time: the C name of a rule table call; the Rust call has no scalar result
// not here: error_kind: gives an error code, not a number
// not here: error_kind_name: gives a text
// not here: force_scalar_kernel: a switch of the build, no result
// not here: into_uncertain: a type conversion, no calculation
// not here: is_available: a yes or no answer of the build, no number result
// not here: version: gives a text

use core::fmt::Write as _;
use ricemath_fluid_network::darcy::{
    churchill_friction_factor, colebrook_friction_factor, haaland_friction_factor,
};
use ricemath_fluid_network::law_variants::{darcy_weisbach_loss_cw, hazen_williams_loss_rhw};
use ricemath_fluid_network::pump::{pump_curve_one_point, pump_flow_at_head};
use ricemath_fluid_network::quality::{
    bulk_decay, pipe_step_outlet_lag, pipe_travel_time, tank_cmix_step, wall_rate_first_order,
};
use ricemath_fluid_network::{
    Error, Float, darcy_friction_factor, darcy_weisbach_loss, emitter_flow, hazen_williams_loss,
    hazen_williams_resistance, manning_loss, minor_loss, pressure_demand, pump_gain, reynolds,
};
use std::fs;
use std::path::Path;

/// Bits of a result, as lower-case hexadecimal.
trait Bits {
    fn bits(self) -> String;
}
impl Bits for f64 {
    fn bits(self) -> String {
        format!("{:016x}", self.to_bits())
    }
}
impl Bits for f32 {
    fn bits(self) -> String {
        format!("{:08x}", self.to_bits())
    }
}

fn show<T: Bits + Copy, const N: usize>(r: Result<[T; N], Error>) -> String {
    match r {
        Ok(v) => v.iter().map(|x| x.bits()).collect::<Vec<_>>().join(","),
        Err(_) => "error".to_string(),
    }
}
fn one<T: Bits>(r: Result<T, Error>) -> String {
    r.map_or_else(|_| "error".to_string(), Bits::bits)
}

fn row(out: &mut String, name: &str, tag: &str, point: usize, text: &str) {
    let _ = writeln!(out, "bits {name} {tag} {point} {text}");
}

/// Inputs of one test point.
struct Pt<T> {
    q: T,
    d: T,
    nu: T,
    len: T,
    c: T,
    mn: T,
    rel: T,
    rough: T,
    k: T,
    curve: [T; 3],
    speed: T,
    head: T,
    pr: T,
    re: T,
    re_t: T,
    n: usize,
}

fn part_one<T: Float + Bits + Copy>(w: &mut String, tag: &str, p: &Pt<T>) {
    let f = T::from_f64;
    let Pt {
        q,
        d,
        nu,
        len,
        rel,
        rough,
        pr,
        re,
        re_t,
        n: pt,
        ..
    } = *p;
    row(w, "reynolds", tag, pt, &one(reynolds(q, d, nu)));
    row(
        w,
        "darcy_friction_factor",
        tag,
        pt,
        &one(darcy_friction_factor(re, rel)),
    );
    row(
        w,
        "darcy_weisbach_loss",
        tag,
        pt,
        &show(darcy_weisbach_loss(q, len, d, rough, nu)),
    );
    row(
        w,
        "darcy_weisbach_loss_cw",
        tag,
        pt,
        &show(darcy_weisbach_loss_cw(q, len, d, rough, nu)),
    );
    row(
        w,
        "colebrook_friction_factor",
        tag,
        pt,
        &show(colebrook_friction_factor(re_t, rel)),
    );
    row(
        w,
        "churchill_friction_factor",
        tag,
        pt,
        &one(churchill_friction_factor(re_t, rel)),
    );
    row(
        w,
        "haaland_friction_factor",
        tag,
        pt,
        &one(haaland_friction_factor(re_t, rel)),
    );
    row(
        w,
        "emitter_flow",
        tag,
        pt,
        &show(emitter_flow(f(0.01), f(0.5), pr)),
    );
    row(
        w,
        "pressure_demand",
        tag,
        pt,
        &show(pressure_demand(
            f(0.01),
            f(0.0),
            f(20.0),
            pr / f(2.5),
            f(0.5),
        )),
    );
}

fn part_two<T: Float + Bits + Copy>(w: &mut String, tag: &str, p: &Pt<T>) {
    let Pt {
        q,
        d,
        len,
        c,
        mn,
        k,
        n: pt,
        ..
    } = *p;
    row(
        w,
        "hazen_williams_resistance",
        tag,
        pt,
        &one(hazen_williams_resistance(len, d, c)),
    );
    row(
        w,
        "hazen_williams_loss",
        tag,
        pt,
        &show(hazen_williams_loss(q, len, d, c)),
    );
    row(
        w,
        "hazen_williams_loss_rhw",
        tag,
        pt,
        &show(hazen_williams_loss_rhw(q, len, d, c)),
    );
    row(
        w,
        "manning_loss",
        tag,
        pt,
        &show(manning_loss(q, len, d, mn)),
    );
    row(w, "minor_loss", tag, pt, &show(minor_loss(q, d, k)));
}

fn part_three<T: Float + Bits + Copy>(w: &mut String, tag: &str, p: &Pt<T>) {
    let f = T::from_f64;
    let Pt {
        q,
        d,
        len,
        curve,
        speed,
        head,
        n: pt,
        ..
    } = *p;
    row(
        w,
        "pump_curve_one_point",
        tag,
        pt,
        &show(pump_curve_one_point(f(0.05) * speed, head)),
    );
    row(
        w,
        "pump_gain",
        tag,
        pt,
        &show(pump_gain(curve, speed, f(0.01) * speed)),
    );
    row(
        w,
        "pump_flow_at_head",
        tag,
        pt,
        &show(pump_flow_at_head(curve, speed, head)),
    );
    row(
        w,
        "bulk_decay",
        tag,
        pt,
        &one(bulk_decay(f(1.0), f(1.0e-5), len * f(10.0))),
    );
    row(
        w,
        "wall_rate_first_order",
        tag,
        pt,
        &one(wall_rate_first_order(f(1.0e-6), f(1.0e-5), d)),
    );
    row(
        w,
        "pipe_travel_time",
        tag,
        pt,
        &one(pipe_travel_time(len, d, q)),
    );
    row(
        w,
        "pipe_step_outlet_lag",
        tag,
        pt,
        &one(pipe_step_outlet_lag(
            f(1.0),
            f(0.5),
            f(1.0e-5),
            f(100.0),
            f(60.0) * f(f64::from(u32::try_from(pt).unwrap_or(1))),
        )),
    );
    row(
        w,
        "tank_cmix_step",
        tag,
        pt,
        &one(tank_cmix_step(
            f(100.0),
            f(0.5),
            f(1.0),
            q,
            q / f(2.0),
            f(60.0),
        )),
    );
}

/// Test numbers. They are plain inputs of the calls, not fixture data.
fn results<T: Float + Bits + Copy>(out: &mut String, tag: &str) {
    let f = T::from_f64;
    let pts: [[f64; 6]; 3] = [
        [0.02, 0.3, 1.0e-6, 100.0, 120.0, 0.013],
        [0.5, 0.6, 1.1e-6, 250.0, 100.0, 0.011],
        [0.003, 0.1, 1.3e-6, 40.0, 140.0, 0.015],
    ];
    for i in 0..3 {
        let [q, d, nu, len, c, mn] = pts[i].map(f);
        let rel = [f(0.001), f(0.002), f(0.0005)][i];
        let rough = [f(1.0e-4), f(2.0e-4), f(5.0e-5)][i];
        let k = [f(0.5), f(1.2), f(10.0)][i];
        let curve = [
            [f(30.0), f(500.0), f(2.0)],
            [f(45.0), f(800.0), f(1.8)],
            [f(20.0), f(300.0), f(2.2)],
        ][i];
        let speed = [f(1.0), f(0.9), f(1.1)][i];
        let head = [f(10.0), f(20.0), f(5.0)][i];
        let pr = [f(25.0), f(10.0), f(40.0)][i];
        let re = [f(1500.0), f(30000.0), f(1.0e6)][i];
        let re_t = [f(5000.0), f(1.0e5), f(1.0e6)][i];
        let p = Pt {
            q,
            d,
            nu,
            len,
            c,
            mn,
            rel,
            rough,
            k,
            curve,
            speed,
            head,
            pr,
            re,
            re_t,
            n: i + 1,
        };
        part_one(out, tag, &p);
        part_two(out, tag, &p);
        part_three(out, tag, &p);
    }
}

/// Normalized public signatures of `src/`, one per line: file, impl context and text.
fn signatures(root: &Path) -> Vec<String> {
    let mut files: Vec<_> = fs::read_dir(root.join("src"))
        .map(|d| d.flatten().map(|e| e.path()).collect())
        .unwrap_or_default();
    files.sort();
    let mut out = Vec::new();
    for path in files {
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let file = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let lines: Vec<&str> = text.lines().collect();
        let mut context = String::new();
        let mut i = 0;
        while i < lines.len() {
            let line = lines[i];
            if line.starts_with("impl") {
                context = line.trim_end_matches('{').trim().to_string();
            } else if line.starts_with('}') {
                context.clear();
            }
            let t = line.trim_start();
            if t.starts_with("pub fn ") || t.starts_with("pub const fn ") {
                let mut sig = String::new();
                while i < lines.len() {
                    sig.push(' ');
                    sig.push_str(lines[i].trim());
                    if lines[i].contains('{') || lines[i].trim_end().ends_with(';') {
                        break;
                    }
                    i += 1;
                }
                let sig = sig
                    .split('{')
                    .next()
                    .unwrap_or("")
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ");
                out.push(format!("sig {file} [{context}] {sig}"));
            }
            i += 1;
        }
    }
    out
}

/// Normalized declarations of the C header, one per line.
fn declarations(root: &Path) -> Vec<String> {
    let text =
        fs::read_to_string(root.join("capi/include/ricemath_fluidnetwork.h")).unwrap_or_default();
    let mut out = Vec::new();
    let mut rest = text.as_str();
    while let Some(at) = rest.find("rm_fluidnetwork_") {
        let tail = &rest[at..];
        let name_end = tail
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(tail.len());
        if tail[name_end..].starts_with('(') {
            let head = rest[..at].trim_end();
            let start = head.rfind(char::is_whitespace).map_or(0, |p| p + 1);
            let end = tail.find(';').unwrap_or(tail.len());
            let decl = format!("{} {}", &head[start..], &tail[..end]);
            out.push(format!(
                "capi {}",
                decl.split_whitespace().collect::<Vec<_>>().join(" ")
            ));
        }
        rest = &tail[name_end..];
    }
    out
}

/// The full text of the pin data, built from the sources and the library.
fn render() -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut out = String::from(
        "# Pinned plain API. Written by: cargo test --test plain_api_unchanged write_pin_data -- --ignored\n",
    );
    for s in signatures(root).into_iter().chain(declarations(root)) {
        out.push_str(&s);
        out.push('\n');
    }
    results::<f64>(&mut out, "f64");
    results::<f32>(&mut out, "f32");
    out
}

#[test]
fn pinned_lines_are_all_present_and_unchanged() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let pinned = fs::read_to_string(root.join("tests/data/plain_api.txt")).unwrap_or_default();
    let now = render();
    let current: std::collections::HashSet<&str> = now.lines().collect();
    let mut failures = Vec::new();
    for line in pinned
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        if !current.contains(line) {
            let name = line.split_whitespace().nth(1).unwrap_or(line);
            failures.push(format!("changed or missing: {name}: {line}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert!(
        pinned.lines().filter(|l| l.starts_with("sig ")).count() >= 60,
        "no pinned signatures"
    );
    assert!(
        pinned.lines().filter(|l| l.starts_with("capi ")).count() >= 100,
        "no pinned C functions"
    );
    assert!(
        pinned.lines().filter(|l| l.starts_with("bits ")).count() >= 100,
        "no pinned results"
    );
}

#[test]
fn a_changed_pin_is_found_and_named() {
    let now = render();
    let line = now
        .lines()
        .find(|l| l.starts_with("bits minor_loss f64 1 "))
        .unwrap_or("");
    assert_ne!(line, "");
    let altered = format!("{line}0");
    let current: std::collections::HashSet<&str> = now.lines().collect();
    assert!(!current.contains(altered.as_str()));
    assert_eq!(altered.split_whitespace().nth(1), Some("minor_loss"));
}

#[test]
fn every_public_function_is_in_the_scope_table() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let doc = fs::read_to_string(root.join("docs/uncertainty-scope.md")).unwrap_or_default();
    let rows: Vec<Vec<&str>> = doc
        .lines()
        .filter(|l| l.starts_with("| `"))
        .map(|l| l.split('|').map(str::trim).collect())
        .collect();
    let mut missing = Vec::new();
    let mut count = 0;
    for sig in signatures(root) {
        let Some(after) = sig.split(" pub ").nth(1) else {
            continue;
        };
        let after = after.trim_start_matches("const ").trim_start_matches("fn ");
        let name: String = after
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        count += 1;
        let has = rows.iter().any(|r| {
            let cell = r.get(1).copied().unwrap_or("").trim_matches('`');
            (cell == name || cell.ends_with(&format!("::{name}")))
                && r.get(2)
                    .is_some_and(|s| *s == "in scope" || *s == "not in scope")
                && r.get(3).is_some_and(|s| !s.is_empty())
        });
        if !has {
            missing.push(name);
        }
    }
    assert!(count >= 60, "no public functions found");
    assert!(
        missing.is_empty(),
        "not in docs/uncertainty-scope.md: {missing:?}"
    );
}

/// Writes the pin data again. Only the command in the header runs it; the checks never do.
#[test]
fn write_pin_data() {
    let Ok(out) = std::env::var("PLAIN_API_PIN_OUT") else {
        return;
    };
    assert!(fs::write(&out, render()).is_ok());
}

/// Each manifest that names `libm` pins the exact version, so every ricemath library uses one copy.
#[test]
fn libm_version_is_exact() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(root.join("Cargo.toml")).unwrap_or_default();
    let line = text
        .lines()
        .find(|l| l.trim_start().starts_with("libm"))
        .unwrap_or("");
    assert!(
        line.contains("\"=0.2.16\""),
        "the version of libm is not exact: {line:?}"
    );
    assert!(!line.contains("force-soft-floats"), "libm: {line:?}");
}
