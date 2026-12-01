//! A reader for the core sections of the EPANET input file format (`.inp`): junctions,
//! reservoirs, tanks, pipes and the options `Units` and `Headloss`, into caller slices.
//!
//! Status: implemented. Row `INP-READER` writes this module and its test file `tests/inp.rs`, and
//! sets `status: implemented` in `spec/inp.yaml`.
//!
//! Types and functions to write (keep them exactly; the spec file holds the rules, the
//! citations and the routes):
//!
//! ```text
//! #[derive(Clone, Copy, Debug, PartialEq, Eq)]
//! pub enum FlowUnits { Cfs, Gpm, Mgd, Imgd, Afd, Lps, Lpm, Mld, Cmh, Cmd }
//! #[derive(Clone, Copy, Debug, PartialEq, Eq)]
//! pub enum HeadlossFormula { HazenWilliams, DarcyWeisbach, ChezyManning }
//! #[derive(Clone, Copy, Debug, PartialEq, Eq)]
//! pub struct InpCounts { pub junctions: usize, pub reservoirs: usize, pub tanks: usize,
//!     pub pipes: usize }
//! #[derive(Clone, Copy, Debug, PartialEq, Eq)]
//! pub struct InpOptions { pub units: FlowUnits, pub headloss: HeadlossFormula }
//! #[derive(Debug)]
//! pub struct InpTables<'t, 'a, T> {
//!     pub junction_ids: &'t mut [&'a str], pub junctions: &'t mut [Junction<T>],
//!     pub reservoir_ids: &'t mut [&'a str], pub reservoirs: &'t mut [FixedHead<T>],
//!     pub tank_ids: &'t mut [&'a str], pub tanks: &'t mut [Tank<T>],
//!     pub pipe_ids: &'t mut [&'a str], pub pipes: &'t mut [Pipe<T>] }
//! pub fn inp_counts(text: &str) -> Result<InpCounts, Error>
//! pub fn inp_read<'a, T: Float>(text: &'a str, tables: &mut InpTables<'_, 'a, T>)
//!     -> Result<InpOptions, Error>
//! pub fn flow_unit_factor<T: Float>(units: FlowUnits) -> T
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/inp.yaml` | `inp_counts`, `inp_read`, `flow_unit_factor` | `values.tsv inp_read`, `inp_counts`, `flow_unit_factor` and the files `tests/fixtures/*.inp` |
//!
//! Format rules (the subset of release 0.1; the independent parser of the generator,
//! `parse_inp` in `tools/oracle/formulas.py`, follows the same rules):
//!
//! ```text
//! - Lines end at '\n' (a '\r' before it is removed); line numbers start at 1. Text after
//!   ';' is a comment. Blank lines are skipped. Fields are split at spaces and tabs.
//! - '[NAME]' starts a section (NAME is not case sensitive). A '[' line without ']':
//!   Parse "bad section header". [END] ends the file. Sections other than TITLE,
//!   JUNCTIONS, RESERVOIRS, TANKS, PIPES, OPTIONS are skipped. A data line before the
//!   first section: Parse.
//! - JUNCTIONS: id elevation [demand [pattern]] (demand 0 when missing).
//!   RESERVOIRS: id head [pattern]. TANKS: id elevation init_level min_level max_level
//!   diameter [min_volume [curve]]. PIPES: id node1 node2 length diameter roughness
//!   [minor_loss [status]] (minor 0, status OPEN when missing; OPEN or CLOSED, not case
//!   sensitive; CV or another word: Parse). Too few fields: Parse. Extra fields are
//!   ignored. Pattern, min_volume and curve are read as text and not used.
//! - OPTIONS: 'UNITS <code>' with CFS GPM MGD IMGD AFD LPS LPM MLD CMH CMD, 'HEADLOSS
//!   <H-W|D-W|C-M>' (not case sensitive; another word or no word: Parse); other option
//!   lines are skipped. Defaults: GPM and H-W.
//! - A number is a decimal of Rust `str::parse::<f64>` that is finite, rounded to T;
//!   else Parse "bad number".
//! - Node numbers: junctions in file order, then reservoirs, then tanks. A pipe node id
//!   that is not a node id: Parse "unknown node". Pipe roughness and minor loss stay as
//!   written; `Pipe.open` is false for CLOSED.
//! - Values keep the units of the file (no conversion); flow_unit_factor gives m^3/s per
//!   flow unit (exact definitions: 1 ft = 0.3048 m, 1 US gallon = 3.785411784 L,
//!   1 imperial gallon = 4.54609 L, 1 acre-foot = 43560 ft^3, 1 day = 86400 s).
//! - inp_counts counts the data lines of the four sections (it reports only the section
//!   and order errors). inp_read: each slice of `tables` must have the length that
//!   inp_counts gives (else InvalidInput `tables`); pass 1 reads every section but PIPES,
//!   pass 2 reads PIPES (so a pipe may name a node of a later section); the first error
//!   in this order is returned.
//! ```

use crate::error::{Error, invalid};
use crate::float::Float;
use crate::model::{FixedHead, Junction, Pipe, Tank};

// Keep enum spellings, documentation and case-insensitive decoding together.
macro_rules! codes {
    ($name:ident, $doc:literal; $($variant:ident => $code:literal),+) => {
        #[doc = $doc]
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name { $(#[doc = $code] $variant),+ }
        impl $name {
            fn parse(word: &str, line: usize) -> Result<Self, Error> {
                [$(( $code, Self::$variant )),+].into_iter()
                    .find(|(code, _)| word.eq_ignore_ascii_case(code))
                    .map(|(_, value)| value).ok_or(parse_error(line, "unknown option value"))
            }
        }
    };
}
codes!(FlowUnits, "Flow units; factors are defined by the module's exact unit definitions.";
    Cfs => "CFS", Gpm => "GPM", Mgd => "MGD", Imgd => "IMGD", Afd => "AFD",
    Lps => "LPS", Lpm => "LPM", Mld => "MLD", Cmh => "CMH", Cmd => "CMD");
codes!(HeadlossFormula, "Head loss formula selected by the file.";
    HazenWilliams => "H-W", DarcyWeisbach => "D-W", ChezyManning => "C-M");

// These records share public field documentation and their specified derives.
macro_rules! record {
    ($(#[$attr:meta])* $name:ident [$($params:tt)*], $doc:literal; $($field:ident: $ty:ty => $description:literal),+) => {
        #[doc = $doc]
        $(#[$attr])*
        pub struct $name $($params)* { $(#[doc = $description] pub $field: $ty),+ }
    };
}
record!(#[derive(Clone, Copy, Debug, PartialEq, Eq)] InpCounts [], "Core section record counts.";
    junctions: usize => "Junction count.", reservoirs: usize => "Reservoir count.",
    tanks: usize => "Tank count.", pipes: usize => "Pipe count.");
record!(#[derive(Clone, Copy, Debug, PartialEq, Eq)] InpOptions [], "Options, defaulting to GPM and H-W.";
    units: FlowUnits => "Flow units.", headloss: HeadlossFormula => "Head loss formula.");
record!(#[derive(Debug)] InpTables [<'t, 'a, T>], "Caller storage; IDs borrow text and values retain file units.";
    junction_ids: &'t mut [&'a str] => "Junction identifiers.", junctions: &'t mut [Junction<T>] => "Junction values.",
    reservoir_ids: &'t mut [&'a str] => "Reservoir identifiers.", reservoirs: &'t mut [FixedHead<T>] => "Reservoir values.",
    tank_ids: &'t mut [&'a str] => "Tank identifiers.", tanks: &'t mut [Tank<T>] => "Tank values.",
    pipe_ids: &'t mut [&'a str] => "Pipe identifiers.", pipes: &'t mut [Pipe<T>] => "Pipe values.");
fn parse_error(line: usize, reason: &'static str) -> Error {
    Error::Parse { line, reason }
}
/// Visit rows: junction, reservoir, tank, pipe, options, other.
fn visit<'a>(
    text: &'a str,
    mut row: impl FnMut(usize, usize, &'a str) -> Result<(), Error>,
) -> Result<(), Error> {
    let mut section = None;
    for (i, raw) in text.lines().enumerate() {
        let line = i + 1;
        let data = raw.split(';').next().unwrap_or("").trim();
        if data.is_empty() {
            continue;
        }
        if let Some(header) = data.strip_prefix('[') {
            let (name, _) = header
                .split_once(']')
                .ok_or(parse_error(line, "bad section header"))?;
            if name.eq_ignore_ascii_case("END") {
                break;
            }
            let names = ["JUNCTIONS", "RESERVOIRS", "TANKS", "PIPES", "OPTIONS"];
            section = Some(
                names
                    .iter()
                    .position(|s| name.eq_ignore_ascii_case(s))
                    .unwrap_or(5),
            );
        } else {
            let section = section.ok_or(parse_error(line, "data before section"))?;
            row(line, section, data)?;
        }
    }
    Ok(())
}
/// Counts data lines in core sections, without numeric parsing or conversion.
/// # Errors
/// Returns `Error::Parse` for bad section headers or data before a section.
/// # Examples
/// ```
/// use ricemath_fluid_network::inp::inp_counts;
/// assert_eq!(inp_counts("[JUNCTIONS]\nj 2").unwrap().junctions, 1);
/// ```
pub fn inp_counts(text: &str) -> Result<InpCounts, Error> {
    let mut c = InpCounts {
        junctions: 0,
        reservoirs: 0,
        tanks: 0,
        pipes: 0,
    };
    visit(text, |_, section, _| {
        macro_rules! save {
            ($ids:ident, $records:ident, $index:ident, $value:expr) => {{
                let value = $value;
                put(tables.$ids, tables.$records, $index, id, value)?;
                $index += 1;
            }};
        }
        match section {
            0 => save!(
                junction_ids,
                junctions,
                j,
                Junction {
                    elevation,
                    demand: number(if b.is_empty() { "0" } else { b }, line)?
                }
            ),
            1 => save!(reservoir_ids, reservoirs, r, FixedHead { head: elevation }),
            _ => save!(
                tank_ids,
                tanks,
                t,
                Tank {
                    elevation,
                    init_level: number(b, line)?,
                    min_level: number(c, line)?,
                    max_level: number(d, line)?,
                    diameter: number(e, line)?
                }
            ),
        }
        Ok(())
    })?;
    Ok(c)
}
fn fields(text: &str, line: usize, minimum: usize) -> Result<[&str; 8], Error> {
    let mut out = [""; 8];
    let mut count = 0;
    for (slot, word) in out.iter_mut().zip(text.split_ascii_whitespace()) {
        *slot = word;
        count += 1;
    }
    if count < minimum {
        Err(parse_error(line, "too few fields"))
    } else {
        Ok(out)
    }
}
fn number<T: Float>(word: &str, line: usize) -> Result<T, Error> {
    let value = word
        .parse::<f64>()
        .map_err(|_| parse_error(line, "bad number"))?;
    let rounded = T::from_f64(value);
    if value.is_finite() && rounded.is_finite() {
        Ok(rounded)
    } else {
        Err(parse_error(line, "bad number"))
    }
}
fn put<'a, V>(
    ids: &mut [&'a str],
    values: &mut [V],
    i: usize,
    id: &'a str,
    value: V,
) -> Result<(), Error> {
    let error = || invalid("tables", "incorrect slice length");
    *ids.get_mut(i).ok_or_else(error)? = id;
    *values.get_mut(i).ok_or_else(error)? = value;
    Ok(())
}
fn option(data: &str, line: usize, o: &mut InpOptions) -> Result<(), Error> {
    let [key, word, ..] = fields(data, line, 1)?;
    if key.eq_ignore_ascii_case("UNITS") {
        o.units = FlowUnits::parse(word, line)?;
    } else if key.eq_ignore_ascii_case("HEADLOSS") {
        o.headloss = HeadlossFormula::parse(word, line)?;
    }
    Ok(())
}
fn node<T>(tables: &InpTables<'_, '_, T>, id: &str, line: usize) -> Result<usize, Error> {
    let nodes = tables
        .junction_ids
        .iter()
        .chain(tables.reservoir_ids.iter())
        .chain(tables.tank_ids.iter());
    nodes
        .into_iter()
        .position(|name| *name == id)
        .ok_or(parse_error(line, "unknown node"))
}
fn pipe<'a, T: Float>(
    data: &'a str,
    line: usize,
    tables: &mut InpTables<'_, 'a, T>,
    i: usize,
) -> Result<(), Error> {
    let [id, first, last, a, b, c, d, status] = fields(data, line, 6)?;
    let start = node(tables, first, line)?;
    let end = node(tables, last, line)?;
    let (length, diameter, roughness) = (number(a, line)?, number(b, line)?, number(c, line)?);
    let minor_loss = number(if d.is_empty() { "0" } else { d }, line)?;
    let status = if status.is_empty() { "OPEN" } else { status };
    let open = status.eq_ignore_ascii_case("OPEN");
    if !open && !status.eq_ignore_ascii_case("CLOSED") {
        return Err(parse_error(line, "bad status"));
    }
    let p = Pipe {
        start,
        end,
        length,
        diameter,
        roughness,
        minor_loss,
        open,
    };
    put(tables.pipe_ids, tables.pipes, i, id, p)
}
/// Reads finite decimal numbers rounded from f64 to T, without conversion.
/// All slice lengths must equal `inp_counts`; IDs borrow text.
/// Nodes/options precede pipes. On error, storage may be partially written.
/// # Errors
/// Returns `Error::InvalidInput` named `tables` for incorrect slice lengths,
/// or `Error::Parse` for format errors in the module doc, in pass order.
/// # Examples
/// ```
/// use ricemath_fluid_network::inp::{InpTables, inp_read, FlowUnits};
/// let mut t = InpTables::<f64> {
///     junction_ids: &mut [], junctions: &mut [], reservoir_ids: &mut [],
///     reservoirs: &mut [], tank_ids: &mut [], tanks: &mut [],
///     pipe_ids: &mut [], pipes: &mut [],
/// };
/// assert_eq!(inp_read("[OPTIONS]\nUNITS LPS", &mut t).unwrap().units, FlowUnits::Lps);
/// ```
pub fn inp_read<'a, T: Float>(
    text: &'a str,
    tables: &mut InpTables<'_, 'a, T>,
) -> Result<InpOptions, Error> {
    let c = inp_counts(text)?;
    macro_rules! lengths {
        ($($count:ident, $ids:ident),+) => { $(
            if tables.$count.len() != c.$count || tables.$ids.len() != c.$count {
                return Err(invalid("tables", "incorrect slice length"));
            }
        )+ };
    }
    lengths!(
        junctions,
        junction_ids,
        reservoirs,
        reservoir_ids,
        tanks,
        tank_ids,
        pipes,
        pipe_ids
    );
    let mut options = InpOptions {
        units: FlowUnits::Gpm,
        headloss: HeadlossFormula::HazenWilliams,
    };
    let (mut j, mut r, mut t, mut p) = (0, 0, 0, 0);
    visit(text, |line, section, data| {
        if section == 4 {
            return option(data, line, &mut options);
        }
        if section >= 3 {
            return Ok(());
        }
        let [id, a, b, c, d, e, ..] = fields(data, line, if section == 2 { 6 } else { 2 })?;
        let elevation = number(a, line)?;
        match section {
            0 => {
                let demand = number(if b.is_empty() { "0" } else { b }, line)?;
                put(
                    tables.junction_ids,
                    tables.junctions,
                    j,
                    id,
                    Junction { elevation, demand },
                )?;
                j += 1;
            }
            1 => {
                put(
                    tables.reservoir_ids,
                    tables.reservoirs,
                    r,
                    id,
                    FixedHead { head: elevation },
                )?;
                r += 1;
            }
            _ => {
                let tank = Tank {
                    elevation,
                    init_level: number(b, line)?,
                    min_level: number(c, line)?,
                    max_level: number(d, line)?,
                    diameter: number(e, line)?,
                };
                put(tables.tank_ids, tables.tanks, t, id, tank)?;
                t += 1;
            }
        }
        Ok(())
    })?;
    visit(text, |line, section, data| {
        if section == 3 {
            pipe(data, line, tables, p)?;
            p += 1;
        }
        Ok(())
    })?;
    Ok(options)
}
/// Returns m³/s per flow unit from the exact unit definitions in the module doc.
/// Multiply flow by this factor. Arithmetic uses f64 before rounding to T.
/// # Errors
/// None: every variant gives a finite positive factor.
/// # Examples
/// ```
/// use ricemath_fluid_network::inp::{FlowUnits, flow_unit_factor};
/// assert_eq!(flow_unit_factor::<f64>(FlowUnits::Lps).to_bits(), 0.001_f64.to_bits());
/// ```
#[must_use]
pub fn flow_unit_factor<T: Float>(units: FlowUnits) -> T {
    let foot3 = 0.3048 * 0.3048 * 0.3048;
    T::from_f64(match units {
        FlowUnits::Cfs => foot3,
        FlowUnits::Gpm => 0.003_785_411_784 / 60.0,
        FlowUnits::Mgd => 0.003_785_411_784 * 1e6 / 86400.0,
        FlowUnits::Imgd => 0.004_546_09 * 1e6 / 86400.0,
        FlowUnits::Afd => 43560.0 * foot3 / 86400.0,
        FlowUnits::Lps => 0.001,
        FlowUnits::Lpm => 0.001 / 60.0,
        FlowUnits::Mld => 1000.0 / 86400.0,
        FlowUnits::Cmh => 1.0 / 3600.0,
        FlowUnits::Cmd => 1.0 / 86400.0,
    })
}
