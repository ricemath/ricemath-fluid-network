//! The fixture reader, the argument decoders and the replay helper, shared by every test file
//! (`mod common;`).
//!
//! [`replay`] runs one function over all its rows of `tests/fixtures/values.tsv` (f64) or
//! `values_f32.tsv` (f32). The rules of the routes O, X and P are written in the header of
//! each fixture file and in the doc of [`replay`]. The helper collects every failed check and
//! panics at the end with the text `failed rows` and the list. `tests/replay_guard.rs` proves
//! that the helper rejects wrong results.
//!
//! A function under test is given as a closure of the arguments of the row (`a`, in the
//! layout of `PLAN.md`, section "Fixture layout"). The first argument of a function with a
//! vector result is the entry: [`at`] picks it. The decoders turn the other arguments into
//! the arguments of the function: [`int`] (a count, an index or a code), [`tank`] (five
//! values), [`loss_pipe`] (the pipe of a `pipe_loss` row), [`network`] (a `gga_solve` row),
//! [`eps`] (an `eps_run` row), [`inp_text`] (the text of an input file by its number).
//! Examples: `|a| hazen_williams_loss(a[1], a[2], a[3], a[4]).map(|v| common::at(v, a[0]))`,
//! `|a| tank_area(&common::tank(&a[0..5]))`.
//!
//! Every item here is reachable from [`replay`] (it checks the decoders on a fixed probe), so
//! a test file that calls it uses them all (no dead code in any test crate).

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use ricemath_fluid_network::{Error, FixedHead, Float, Junction, Network, Pipe, Tank};

/// One data row of a fixture file.
#[derive(Clone, Debug)]
pub(crate) struct Row {
    /// The function name.
    pub(crate) function: String,
    /// The arguments, as `f64` (exact values of the type).
    pub(crate) args: Vec<f64>,
    /// `None`, or the expected error: `NoValue`, `Singular`, `Parse:<line>` or
    /// `InvalidInput:<name>`.
    pub(crate) error: Option<String>,
    /// Route O: the oracle value (rounded to `f64`).
    pub(crate) o: f64,
    /// The scale of the bound.
    pub(crate) scale: f64,
    /// The tolerance factor of the bound.
    pub(crate) k: f64,
    /// Route X: the independent float64 value, where the row has one.
    pub(crate) x: Option<f64>,
    /// Route P: `up`, `down` or `-`.
    pub(crate) mono: String,
    /// The group of the monotonic check.
    pub(crate) group: String,
}

fn num(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?}: {e}"))
}

fn opt(field: &str) -> Option<f64> {
    (field != "-").then(|| num(field))
}

fn fixture_path(name: &str) -> PathBuf {
    [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
        .iter()
        .collect()
}

/// The name of the fixture file of the type `T`.
pub(crate) fn file_of<T: Float>() -> &'static str {
    if T::MANTISSA_DIGITS == 53 {
        "values.tsv"
    } else {
        "values_f32.tsv"
    }
}

/// Reads every data row of the fixture file of the type `T` (the `#` lines are the header).
pub(crate) fn rows<T: Float>() -> Vec<Row> {
    let name = file_of::<T>();
    let path = fixture_path(name);
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns = "function\targs\terror\to\tscale\tk\tx\tmono\tgroup";
    assert_eq!(lines.next(), Some(columns), "{name}: column line");
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 9, "{name}: bad row {l:?}");
            let value = f[2] == "-";
            Row {
                function: f[0].to_string(),
                args: if f[1] == "-" {
                    Vec::new()
                } else {
                    f[1].split(',').map(num).collect()
                },
                error: (!value).then(|| f[2].to_string()),
                o: if value { num(f[3]) } else { f64::NAN },
                scale: if value { num(f[4]) } else { f64::NAN },
                k: if value { num(f[5]) } else { f64::NAN },
                x: opt(f[6]),
                mono: f[7].to_string(),
                group: f[8].to_string(),
            }
        })
        .collect()
}

/// A count, an index or a code of the fixture arguments (a small non-negative integer).
pub(crate) fn int<T: Float>(v: T) -> usize {
    let text = format!("{}", v.to_f64());
    text.parse()
        .unwrap_or_else(|e| panic!("not a count: {text}: {e}"))
}

/// The entry `index` of a vector result.
pub(crate) fn at<T: Float, const N: usize>(v: [T; N], index: T) -> T {
    v[int(index)]
}

/// A tank from five values: elevation, init level, min level, max level, diameter.
pub(crate) fn tank<T: Float>(v: &[T]) -> Tank<T> {
    Tank {
        elevation: v[0],
        init_level: v[1],
        min_level: v[2],
        max_level: v[3],
        diameter: v[4],
    }
}

/// The pipe of a `pipe_loss` row from four values: length, diameter, roughness, minor loss
/// (start 0, end 1, open).
pub(crate) fn loss_pipe<T: Float>(v: &[T]) -> Pipe<T> {
    Pipe {
        start: 0,
        end: 1,
        length: v[0],
        diameter: v[1],
        roughness: v[2],
        minor_loss: v[3],
        open: true,
    }
}

fn pipe7<T: Float>(p: &[T]) -> Pipe<T> {
    Pipe {
        start: int(p[0]),
        end: int(p[1]),
        length: p[2],
        diameter: p[3],
        roughness: p[4],
        minor_loss: p[5],
        open: int(p[6]) != 0,
    }
}

fn junction<T: Float>(p: &[T]) -> Junction<T> {
    Junction {
        elevation: p[0],
        demand: p[1],
    }
}

/// Splits `a` into `counts.len()` groups of `count * width` values after the head `skip`.
fn groups<'a, T: Float>(
    a: &'a [T],
    skip: usize,
    counts: &[usize],
    widths: &[usize],
) -> Vec<&'a [T]> {
    let mut pos = skip;
    let mut out = Vec::new();
    for (c, w) in counts.iter().zip(widths) {
        out.push(&a[pos..pos + c * w]);
        pos += c * w;
    }
    out
}

/// A decoded network row (`gga_solve`): the kind (0 head, 1 flow), the entry and the parts.
#[derive(Clone, Debug)]
pub(crate) struct NetData<T> {
    /// The kind of the row.
    pub(crate) kind: usize,
    /// The entry (junction or pipe).
    pub(crate) index: usize,
    /// The junctions.
    pub(crate) junctions: Vec<Junction<T>>,
    /// The fixed-head nodes.
    pub(crate) fixed: Vec<FixedHead<T>>,
    /// The pipes.
    pub(crate) pipes: Vec<Pipe<T>>,
}

impl<T: Float> NetData<T> {
    /// The network of the row.
    pub(crate) fn network(&self) -> Network<'_, T> {
        Network {
            junctions: &self.junctions,
            fixed: &self.fixed,
            pipes: &self.pipes,
        }
    }

    /// The value of the row: `heads[index]` (kind 0) or `flows[index]` (kind 1).
    pub(crate) fn pick(&self, heads: &[T], flows: &[T]) -> T {
        match self.kind {
            0 => heads[self.index],
            1 => flows[self.index],
            k => panic!("not a network row: kind {k}"),
        }
    }
}

/// Decodes a `gga_solve` row: `kind, entry, nj, nf, np, junctions (elevation, demand),
/// fixed (head), pipes (start, end, length, diameter, roughness, minor, open)`.
pub(crate) fn network<T: Float>(a: &[T]) -> NetData<T> {
    let counts: Vec<usize> = a[2..5].iter().map(|&v| int(v)).collect();
    let g = groups(a, 5, &counts, &[2, 1, 7]);
    NetData {
        kind: int(a[0]),
        index: int(a[1]),
        junctions: g[0].chunks_exact(2).map(junction).collect(),
        fixed: g[1].iter().map(|&head| FixedHead { head }).collect(),
        pipes: g[2].chunks_exact(7).map(pipe7).collect(),
    }
}

/// A decoded `eps_run` row: the kind (0 head, 1 flow, 2 level), the entry and the model.
#[derive(Clone, Debug)]
pub(crate) struct EpsData<T> {
    /// The kind of the row.
    pub(crate) kind: usize,
    /// The entry in the flat result slice of its kind.
    pub(crate) index: usize,
    /// The number of hydraulic steps.
    pub(crate) steps: usize,
    /// The hydraulic step (s).
    pub(crate) hydraulic_step: T,
    /// The pattern step (s).
    pub(crate) pattern_step: T,
    /// The junctions (base demands).
    pub(crate) junctions: Vec<Junction<T>>,
    /// The reservoirs.
    pub(crate) reservoirs: Vec<FixedHead<T>>,
    /// The tanks.
    pub(crate) tanks: Vec<Tank<T>>,
    /// The pipes.
    pub(crate) pipes: Vec<Pipe<T>>,
    /// The demand pattern.
    pub(crate) pattern: Vec<T>,
}

impl<T: Float> EpsData<T> {
    /// The value of the row from the three result slices.
    pub(crate) fn pick(&self, heads: &[T], flows: &[T], levels: &[T]) -> T {
        match self.kind {
            0 => heads[self.index],
            1 => flows[self.index],
            2 => levels[self.index],
            k => panic!("not an eps row: kind {k}"),
        }
    }
}

/// Decodes an `eps_run` row: `kind, entry, nj, nr, nt, np, steps, hydraulic step, pattern
/// step, npat, junctions (elevation, demand), reservoirs (head), tanks (5 values), pipes
/// (7 values as in [`network`]), pattern (npat values)`.
pub(crate) fn eps<T: Float>(a: &[T]) -> EpsData<T> {
    let counts: Vec<usize> = [a[2], a[3], a[4], a[5], a[9]]
        .iter()
        .map(|&v| int(v))
        .collect();
    let g = groups(a, 10, &counts, &[2, 1, 5, 7, 1]);
    EpsData {
        kind: int(a[0]),
        index: int(a[1]),
        steps: int(a[6]),
        hydraulic_step: a[7],
        pattern_step: a[8],
        junctions: g[0].chunks_exact(2).map(junction).collect(),
        reservoirs: g[1].iter().map(|&head| FixedHead { head }).collect(),
        tanks: g[2].chunks_exact(5).map(tank).collect(),
        pipes: g[3].chunks_exact(7).map(pipe7).collect(),
        pattern: g[4].to_vec(),
    }
}

/// The input files of the fixtures, by the file number of the `inp_*` rows.
const INP_FILES: [&str; 8] = [
    "net_1.inp",
    "net_2.inp",
    "bad_node.inp",
    "bad_number.inp",
    "bad_status.inp",
    "before_section.inp",
    "few_fields.inp",
    "bad_units.inp",
];

/// The text of the input file with the number `file` (1 to 8) of an `inp_*` row.
pub(crate) fn inp_text<T: Float>(file: T) -> String {
    let name = INP_FILES[int(file) - 1];
    let path = fixture_path(name);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Checks the decoders on a fixed probe (this keeps every decoder in use in each test crate).
fn check_decoders<T: Float>() {
    let f = |v: &[f64]| -> Vec<T> { v.iter().map(|&x| T::from_f64(x)).collect() };
    let n = network(&f(&[
        1.0, 0.0, 1.0, 1.0, 1.0, 5.0, 0.25, 40.0, 1.0, 0.0, 100.0, 0.2, 120.0, 0.0, 1.0,
    ]));
    assert_eq!((n.kind, n.index, n.pipes[0].start), (1, 0, 1));
    assert_eq!(n.network().nodes(), 2);
    let probe = f(&[3.0, 4.0]);
    assert_eq!(n.pick(&probe, &probe).to_f64().to_bits(), 3.0_f64.to_bits());
    let e = eps(&f(&[
        2.0, 1.0, 1.0, 0.0, 1.0, 1.0, 2.0, 60.0, 120.0, 2.0, 5.0, 0.1, 30.0, 1.0, 0.0, 4.0, 2.0,
        1.0, 0.0, 50.0, 0.3, 130.0, 0.0, 0.0, 1.0, 0.5,
    ]));
    assert_eq!(
        (e.steps, e.junctions.len(), e.tanks.len(), e.pattern.len()),
        (2, 1, 1, 2)
    );
    assert!(!e.pipes[0].open && e.reservoirs.is_empty());
    assert_eq!(
        e.pick(&probe, &probe, &probe).to_f64().to_bits(),
        4.0_f64.to_bits()
    );
    assert_eq!(e.hydraulic_step.to_f64().to_bits(), 60.0_f64.to_bits());
    assert_eq!(e.pattern_step.to_f64().to_bits(), 120.0_f64.to_bits());
    let p = loss_pipe(&f(&[1.0, 2.0, 3.0, 4.0]));
    assert_eq!(p.minor_loss.to_f64().to_bits(), 4.0_f64.to_bits());
    assert!(inp_text(T::ONE).contains("[PIPES]"));
    assert_eq!(
        at([T::ZERO, T::ONE], T::ONE).to_f64().to_bits(),
        1.0_f64.to_bits()
    );
}

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Report {
    /// The rows of the function.
    pub(crate) rows: usize,
    /// The rows that must give an error.
    pub(crate) error_rows: usize,
    /// The rows with a route X value.
    pub(crate) x_rows: usize,
    /// The largest error of route O, in units of `eps * scale + tiny` of its row (the bound
    /// is `k`).
    pub(crate) worst: f64,
}

impl Report {
    /// `(rows, error_rows, x_rows)`: the counts that a test compares with the fixture.
    pub(crate) fn counts(&self) -> (usize, usize, usize) {
        (self.rows, self.error_rows, self.x_rows)
    }
}

/// `err <= bound`, false for NaN: the form of every bound check of the helper.
fn within(err: f64, bound: f64) -> bool {
    err <= bound
}

fn error_matches(want: &str, got: Result<f64, Error>) -> bool {
    if let Some(name) = want.strip_prefix("InvalidInput:") {
        return matches!(got, Err(Error::InvalidInput { name: n, .. }) if n == name);
    }
    if let Some(line) = want.strip_prefix("Parse:") {
        return matches!(got, Err(Error::Parse { line: l, .. }) if l.to_string() == line);
    }
    match want {
        "Singular" => matches!(got, Err(Error::Singular { .. })),
        _ => matches!(got, Err(Error::NoValue { .. })),
    }
}

/// Replays every row of `function` through `f(args)`, in the type `T`.
///
/// - Column `error`: `NoValue` must give `Error::NoValue`, `Singular` `Error::Singular`,
///   `Parse:<line>` `Error::Parse` at that line; `InvalidInput:<name>` must give
///   `Error::InvalidInput` with that name.
/// - Route O, other rows: `|y - o| <= k * (eps * scale + tiny)` (`tiny` the smallest normal
///   value of `T`).
/// - Route X: `|y - x| <= bound + |x - o|` where the row has an `x`.
/// - Route P, column `mono` (`up` or `down`): over the rows of one `group` in the order of
///   the file, no step against the direction larger than `2 * bound` (the larger bound of
///   the two rows).
pub(crate) fn replay<T: Float, F: Fn(&[T]) -> Result<T, Error>>(function: &str, f: F) -> Report {
    check_decoders::<T>();
    let file = file_of::<T>();
    let eps = T::EPSILON.to_f64();
    let tiny = T::MIN_POSITIVE.to_f64();
    let mut report = Report::default();
    let mut failures = Vec::new();
    let mut last: HashMap<String, (f64, f64)> = HashMap::new();
    for r in rows::<T>().iter().filter(|r| r.function == function) {
        report.rows += 1;
        let at = format!("{file} {function}{:?}", r.args);
        let a: Vec<T> = r.args.iter().map(|&v| T::from_f64(v)).collect();
        let got = f(&a).map(Float::to_f64);
        if let Some(want) = &r.error {
            report.error_rows += 1;
            if !error_matches(want, got) {
                failures.push(format!("{at}: expected {want}, got {got:?}"));
            }
            continue;
        }
        let y = match got {
            Ok(y) => y,
            Err(err) => {
                failures.push(format!("{at}: expected {:e}, got the error {err:?}", r.o));
                continue;
            }
        };
        let unit = eps * r.scale + tiny;
        let bound = r.k * unit;
        report.worst = report.worst.max((y - r.o).abs() / unit);
        if !within((y - r.o).abs(), bound) {
            failures.push(format!(
                "{at}: route O: got {y:e}, oracle {:e}, error {:e}, bound {bound:e}",
                r.o,
                (y - r.o).abs()
            ));
        }
        if let Some(x) = r.x {
            report.x_rows += 1;
            if !within((y - x).abs(), bound + (x - r.o).abs()) {
                failures.push(format!("{at}: route X: got {y:e}, float64 {x:e}"));
            }
        }
        if r.mono != "-" {
            if let Some(&(py, pb)) = last.get(&r.group) {
                let step = if r.mono == "up" { y - py } else { py - y };
                if !within(-step, 2.0 * bound.max(pb)) {
                    failures.push(format!("{at}: route P: not {}: {py:e} then {y:e}", r.mono));
                }
            }
            last.insert(r.group.clone(), (y, bound));
        }
    }
    assert!(report.rows > 0, "{file}: no rows of {function}");
    assert!(
        failures.is_empty(),
        "{file} {function}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
    report
}
