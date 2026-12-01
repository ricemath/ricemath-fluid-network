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

/// Flow unit codes; values in a file retain these units.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlowUnits {
    /// Cubic feet per second.
    Cfs,
    /// US gallons per minute.
    Gpm,
    /// Million US gallons per day.
    Mgd,
    /// Million imperial gallons per day.
    Imgd,
    /// Acre-feet per day.
    Afd,
    /// Litres per second.
    Lps,
    /// Litres per minute.
    Lpm,
    /// Million litres per day.
    Mld,
    /// Cubic metres per hour.
    Cmh,
    /// Cubic metres per day.
    Cmd,
}
/// Head loss option; the reader does not evaluate it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeadlossFormula {
    /// Hazen-Williams.
    HazenWilliams,
    /// Darcy-Weisbach.
    DarcyWeisbach,
    /// Chezy-Manning.
    ChezyManning,
}
/// Numbers of records required in the caller slices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InpCounts {
    /// Junction records.
    pub junctions: usize,
    /// Reservoir records.
    pub reservoirs: usize,
    /// Tank records.
    pub tanks: usize,
    /// Pipe records.
    pub pipes: usize,
}
/// Options read from the file, defaulting to GPM and H-W.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InpOptions {
    /// Flow units.
    pub units: FlowUnits,
    /// Head loss formula.
    pub headloss: HeadlossFormula,
}
/// Caller storage; identifiers borrow the input text. Values retain file units.
#[derive(Debug)]
pub struct InpTables<'t, 'a, T> {
    /// Junction identifiers.
    pub junction_ids: &'t mut [&'a str],
    /// Junction values.
    pub junctions: &'t mut [Junction<T>],
    /// Reservoir identifiers.
    pub reservoir_ids: &'t mut [&'a str],
    /// Reservoir values.
    pub reservoirs: &'t mut [FixedHead<T>],
    /// Tank identifiers.
    pub tank_ids: &'t mut [&'a str],
    /// Tank values.
    pub tanks: &'t mut [Tank<T>],
    /// Pipe identifiers.
    pub pipe_ids: &'t mut [&'a str],
    /// Pipe values.
    pub pipes: &'t mut [Pipe<T>],
}
const UNIT_CODES: [&str; 10] = [
    "CFS", "GPM", "MGD", "IMGD", "AFD", "LPS", "LPM", "MLD", "CMH", "CMD",
];
const UNITS: [FlowUnits; 10] = [
    FlowUnits::Cfs,
    FlowUnits::Gpm,
    FlowUnits::Mgd,
    FlowUnits::Imgd,
    FlowUnits::Afd,
    FlowUnits::Lps,
    FlowUnits::Lpm,
    FlowUnits::Mld,
    FlowUnits::Cmh,
    FlowUnits::Cmd,
];
fn parse_error(line: usize, reason: &'static str) -> Error {
    Error::Parse { line, reason }
}

/// Visit data lines with a section code: junction, reservoir, tank, pipe, options, other.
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
            section = Some(
                ["JUNCTIONS", "RESERVOIRS", "TANKS", "PIPES", "OPTIONS"]
                    .iter()
                    .position(|s| name.eq_ignore_ascii_case(s))
                    .unwrap_or(5),
            );
        } else {
            row(
                line,
                section.ok_or(parse_error(line, "data before section"))?,
                data,
            )?;
        }
    }
    Ok(())
}
/// Counts data lines in each core section; no numeric parsing or unit conversion.
/// # Errors
/// Returns `Error::Parse` for a bad section header or data before a section.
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
        match section {
            0 => c.junctions += 1,
            1 => c.reservoirs += 1,
            2 => c.tanks += 1,
            3 => c.pipes += 1,
            _ => {}
        }
        Ok(())
    })?;
    Ok(c)
}
fn required<'a>(fields: &mut impl Iterator<Item = &'a str>, line: usize) -> Result<&'a str, Error> {
    fields.next().ok_or(parse_error(line, "too few fields"))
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
fn store<V>(slots: &mut [V], index: usize, value: V) -> Result<(), Error> {
    *slots
        .get_mut(index)
        .ok_or(invalid("tables", "incorrect slice length"))? = value;
    Ok(())
}
fn option(data: &str, line: usize, options: &mut InpOptions) -> Result<(), Error> {
    let mut fields = data.split_ascii_whitespace();
    let key = required(&mut fields, line)?;
    if key.eq_ignore_ascii_case("UNITS") {
        let word = required(&mut fields, line)?;
        options.units = UNIT_CODES
            .iter()
            .zip(UNITS)
            .find(|(code, _)| word.eq_ignore_ascii_case(code))
            .map(|(_, unit)| unit)
            .ok_or(parse_error(line, "unknown units"))?;
    } else if key.eq_ignore_ascii_case("HEADLOSS") {
        let word = required(&mut fields, line)?;
        options.headloss = ["H-W", "D-W", "C-M"]
            .iter()
            .zip([
                HeadlossFormula::HazenWilliams,
                HeadlossFormula::DarcyWeisbach,
                HeadlossFormula::ChezyManning,
            ])
            .find(|(code, _)| word.eq_ignore_ascii_case(code))
            .map(|(_, law)| law)
            .ok_or(parse_error(line, "unknown headloss"))?;
    }
    Ok(())
}
fn node<T>(tables: &InpTables<'_, '_, T>, id: &str, line: usize) -> Result<usize, Error> {
    tables
        .junction_ids
        .iter()
        .chain(tables.reservoir_ids.iter())
        .chain(tables.tank_ids.iter())
        .position(|name| *name == id)
        .ok_or(parse_error(line, "unknown node"))
}
/// Reads finite decimal numbers rounded from f64 to T, without unit conversion.
/// Each slice must match `inp_counts`. IDs borrow `text`; nodes/options precede pipes.
/// On error, storage may contain the records already read.
/// # Errors
/// Returns `Error::InvalidInput` named `tables` for incorrect slice lengths.
/// Returns `Error::Parse` for the format errors defined in this module, in pass order.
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
    for (expected, ids, values) in [
        (
            c.junctions,
            tables.junction_ids.len(),
            tables.junctions.len(),
        ),
        (
            c.reservoirs,
            tables.reservoir_ids.len(),
            tables.reservoirs.len(),
        ),
        (c.tanks, tables.tank_ids.len(), tables.tanks.len()),
        (c.pipes, tables.pipe_ids.len(), tables.pipes.len()),
    ] {
        if expected != ids || expected != values {
            return Err(invalid("tables", "incorrect slice length"));
        }
    }
    let mut options = InpOptions {
        units: FlowUnits::Gpm,
        headloss: HeadlossFormula::HazenWilliams,
    };
    let (mut j, mut r, mut t, mut p) = (0, 0, 0, 0);
    visit(text, |line, section, data| {
        if section >= 3 {
            return if section == 4 {
                option(data, line, &mut options)
            } else {
                Ok(())
            };
        }
        let mut fields = data.split_ascii_whitespace();
        let id = required(&mut fields, line)?;
        let elevation = number(required(&mut fields, line)?, line)?;
        match section {
            0 => {
                let demand = fields.next().map_or(Ok(T::ZERO), |s| number(s, line))?;
                store(tables.junction_ids, j, id)?;
                store(tables.junctions, j, Junction { elevation, demand })?;
                j += 1;
            }
            1 => {
                store(tables.reservoir_ids, r, id)?;
                store(tables.reservoirs, r, FixedHead { head: elevation })?;
                r += 1;
            }
            _ => {
                let mut next = || number(required(&mut fields, line)?, line);
                let tank = Tank {
                    elevation,
                    init_level: next()?,
                    min_level: next()?,
                    max_level: next()?,
                    diameter: next()?,
                };
                store(tables.tank_ids, t, id)?;
                store(tables.tanks, t, tank)?;
                t += 1;
            }
        }
        Ok(())
    })?;
    visit(text, |line, section, data| {
        if section != 3 {
            return Ok(());
        }
        let mut fields = data.split_ascii_whitespace();
        let id = required(&mut fields, line)?;
        let start = node(tables, required(&mut fields, line)?, line)?;
        let end = node(tables, required(&mut fields, line)?, line)?;
        let length = number(required(&mut fields, line)?, line)?;
        let diameter = number(required(&mut fields, line)?, line)?;
        let roughness = number(required(&mut fields, line)?, line)?;
        let minor_loss = fields.next().map_or(Ok(T::ZERO), |s| number(s, line))?;
        let status = fields.next().unwrap_or("OPEN");
        let open = if status.eq_ignore_ascii_case("OPEN") {
            true
        } else if status.eq_ignore_ascii_case("CLOSED") {
            false
        } else {
            return Err(parse_error(line, "bad status"));
        };
        store(tables.pipe_ids, p, id)?;
        store(
            tables.pipes,
            p,
            Pipe {
                start,
                end,
                length,
                diameter,
                roughness,
                minor_loss,
                open,
            },
        )?;
        p += 1;
        Ok(())
    })?;
    Ok(options)
}
/// Returns m³/s per flow unit from the exact definitions in the module doc.
/// Arithmetic uses f64 before rounding to T; multiply a flow by this factor.
/// # Errors
/// None: every enum value has a finite positive factor.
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
