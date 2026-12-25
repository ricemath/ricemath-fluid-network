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
type Parsed<T> = Result<T, Error>;
type Record<'a> = (usize, usize, &'a str);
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
codes!(HeadlossFormula, "Head loss formula selected by the file."; HazenWilliams => "H-W", DarcyWeisbach => "D-W", ChezyManning => "C-M");
macro_rules! record {
    ($(#[$attr:meta])* $name:ident [$($params:tt)*], $doc:literal; $($field:ident: $ty:ty => $description:literal),+) => {
        #[doc = $doc]
        $(#[$attr])*
        pub struct $name $($params)* { $(#[doc = $description] pub $field: $ty),+ }
    };
}
record!(#[derive(Clone, Copy, Debug, PartialEq, Eq)] InpCounts [], "Core section record counts.";
    junctions: usize => "Junction count.", reservoirs: usize => "Reservoir count.", tanks: usize => "Tank count.", pipes: usize => "Pipe count.");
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
fn visit<'a>(text: &'a str, mut row: impl FnMut(Record<'a>) -> Parsed<()>) -> Parsed<()> {
    let mut section = None;
    for (i, raw) in text.lines().enumerate() {
        let line = i + 1;
        let data = raw.split(';').next().unwrap_or("");
        let data = data.trim_matches([' ', '\t']);
        if data.is_empty() {
            continue;
        }
        if let Some(header) = data.strip_prefix('[') {
            let error = parse_error(line, "bad section header");
            let (name, _) = header.split_once(']').ok_or(error)?;
            if name.eq_ignore_ascii_case("END") {
                break;
            }
            let names = ["JUNCTIONS", "RESERVOIRS", "TANKS", "PIPES", "OPTIONS"];
            let index = names.iter().position(|s| name.eq_ignore_ascii_case(s));
            section = Some(index.unwrap_or(5));
        } else {
            let section = section.ok_or(parse_error(line, "data before section"))?;
            row((line, section, data))?;
        }
    }
    Ok(())
}
/// Counts the nodes and pipes in the text of a network file. You need it to know how big your
/// buffers must be before you read the file.
///
/// Counts data lines in core sections, without numeric parsing or conversion.
/// # Usage
/// Call first to size the [`InpTables`] slices; then call [`inp_read`].
/// `text` is the content of the file (UTF-8), not a path.
/// It does not check numbers, node names or options: success does not mean [`inp_read`] succeeds.
/// # Errors
/// Returns `Error::Parse` for bad section headers or data before a section.
/// # Examples
/// ```
/// use ricemath_fluid_network::inp_counts;
/// let c = inp_counts("[JUNCTIONS]\nj 2\n[RESERVOIRS]\nr 50").unwrap();
/// assert_eq!((c.junctions, c.reservoirs, c.pipes), (1, 1, 0));
/// ```
/// # How it fits
/// Call it first. Then give buffers of exactly these lengths to [`inp_read`].
/// # See also
/// - [`inp_read`]: parses the values into slices.
/// # References
/// - No outside source: the method is defined or derived in the method section.
/// - Method: docs/methods/inp.md#inp_counts
pub fn inp_counts(text: &str) -> Result<InpCounts, Error> {
    let mut counts = [0; 4];
    visit(text, |(_, section, _)| {
        if let Some(count) = counts.get_mut(section) {
            *count += 1;
        }
        Ok(())
    })?;
    let [junctions, reservoirs, tanks, pipes] = counts;
    Ok(InpCounts {
        junctions,
        reservoirs,
        tanks,
        pipes,
    })
}
fn fields(text: &str, line: usize, minimum: usize) -> Parsed<[&str; 8]> {
    let mut out = [""; 8];
    let mut count = 0;
    let words = text.split([' ', '\t']).filter(|s| !s.is_empty());
    for (slot, word) in out.iter_mut().zip(words) {
        *slot = word;
        count += 1;
    }
    (count >= minimum)
        .then_some(out)
        .ok_or(parse_error(line, "too few fields"))
}
fn number<T: Float>(word: &str, line: usize) -> Parsed<T> {
    let value = word
        .parse::<f64>()
        .map_err(|_| parse_error(line, "bad number"))?;
    let rounded = T::from_f64(value);
    (value.is_finite() && rounded.is_finite())
        .then_some(rounded)
        .ok_or(parse_error(line, "bad number"))
}
fn put<'a, V>(ids: &mut [&'a str], dst: &mut [V], i: usize, row: (&'a str, V)) -> Parsed<()> {
    let error = || invalid("tables", "incorrect slice length");
    *ids.get_mut(i).ok_or_else(error)? = row.0;
    *dst.get_mut(i).ok_or_else(error)? = row.1;
    Ok(())
}
fn option(data: &str, line: usize, o: &mut InpOptions) -> Parsed<()> {
    let [key, word, ..] = fields(data, line, 1)?;
    if key.eq_ignore_ascii_case("UNITS") {
        o.units = FlowUnits::parse(word, line)?;
    } else if key.eq_ignore_ascii_case("HEADLOSS") {
        o.headloss = HeadlossFormula::parse(word, line)?;
    }
    Ok(())
}
fn node<T>(tables: &InpTables<'_, '_, T>, id: &str, line: usize) -> Parsed<usize> {
    let ids = [
        &*tables.junction_ids,
        &*tables.reservoir_ids,
        &*tables.tank_ids,
    ];
    ids.into_iter()
        .flatten()
        .position(|name| *name == id)
        .ok_or(parse_error(line, "unknown node"))
}
fn pipe<'a, T: Float>(
    data: &'a str,
    line: usize,
    tables: &mut InpTables<'_, 'a, T>,
    i: usize,
) -> Parsed<()> {
    let [id, first, last, a, b, c, d, status] = fields(data, line, 6)?;
    let start = node(tables, first, line)?;
    let end = node(tables, last, line)?;
    let (length, diameter, roughness) = (number(a, line)?, number(b, line)?, number(c, line)?);
    let minor_loss = number(if d.is_empty() { "0" } else { d }, line)?;
    let open = status.is_empty() || status.eq_ignore_ascii_case("OPEN");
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
    put(tables.pipe_ids, tables.pipes, i, (id, p))
}
/// Reads a network from the text of a network file into your buffers. Use it to load a network
/// that you made in another tool.
///
/// Reads finite f64 decimals rounded to T, retaining units; IDs borrow text.
/// Slice lengths equal `inp_counts`. Nodes/options precede pipes; errors may leave partial writes.
/// # Usage
/// To load a network; call [`inp_counts`] first and give slices of exactly those lengths.
/// `text` is the file content. `T` is `f32` or `f64`; each number must be finite in `T`.
/// Values are not converted: apply [`flow_unit_factor`] to flows. The default units are GPM, not SI.
/// # Errors
/// Returns `Error::InvalidInput` named `tables` for incorrect slice lengths,
/// or `Error::Parse` for format errors in the module doc, in pass order.
/// # Examples
/// ```
/// use ricemath_fluid_network::{InpTables, inp_read, FlowUnits};
/// let mut t = InpTables::<f64> {
///     junction_ids: &mut [], junctions: &mut [], reservoir_ids: &mut [], reservoirs: &mut [],
///     tank_ids: &mut [], tanks: &mut [], pipe_ids: &mut [], pipes: &mut [],
/// };
/// assert_eq!(inp_read("[OPTIONS]\nUNITS LPS", &mut t).unwrap().units, FlowUnits::Lps);
/// ```
/// # How it fits
/// Get the buffer lengths from [`inp_counts`]. Turn the flows into m^3/s with
/// [`flow_unit_factor`]. Then solve the network with [`gga_solve`](crate::gga::gga_solve).
/// # See also
/// - [`inp_counts`]: slice lengths only.
/// - [`flow_unit_factor`]: converts file flows to m^3/s.
/// # References
/// - Rossman (2020), algorithm; locator: missing; not read by the authors; the formula is used as published elsewhere.
/// - Method: docs/methods/inp.md#inp_read
/// - Gap: the format subset is written from memory; EPANET manual not read.
pub fn inp_read<'a, T: Float>(
    text: &'a str,
    tables: &mut InpTables<'_, 'a, T>,
) -> Result<InpOptions, Error> {
    let c = inp_counts(text)?;
    macro_rules! lengths {
        ($($count:ident $ids:ident);+) => { $(
            if tables.$count.len() != c.$count || tables.$ids.len() != c.$count {
                return Err(invalid("tables", "incorrect slice length"));
            }
        )+ };
    }
    lengths!(junctions junction_ids; reservoirs reservoir_ids; tanks tank_ids; pipes pipe_ids);
    let mut options = InpOptions {
        units: FlowUnits::Gpm,
        headloss: HeadlossFormula::HazenWilliams,
    };
    let (mut j, mut r, mut t, mut p) = (0, 0, 0, 0);
    visit(text, |(line, section, data)| {
        if section == 4 {
            return option(data, line, &mut options);
        }
        if section >= 3 {
            return Ok(());
        }
        let [id, a, b, c, d, e, ..] = fields(data, line, if section == 2 { 6 } else { 2 })?;
        let elevation = number(a, line)?;
        macro_rules! save {
            ($ids:ident $records:ident $index:ident $ty:ident { $($field:ident: $value:expr),* }) => {{
                let value = $ty { $($field: $value),* };
                put(tables.$ids, tables.$records, $index, (id, value))?;
                $index += 1;
            }};
        }
        match section {
            0 => save!(junction_ids junctions j Junction {
                elevation: elevation, demand: number(if b.is_empty() { "0" } else { b }, line)?
            }),
            1 => save!(reservoir_ids reservoirs r FixedHead { head: elevation }),
            _ => save!(tank_ids tanks t Tank {
                elevation: elevation, init_level: number(b, line)?, min_level: number(c, line)?,
                max_level: number(d, line)?, diameter: number(e, line)?
            }),
        }
        Ok(())
    })?;
    visit(text, |(line, section, data)| {
        if section == 3 {
            pipe(data, line, tables, p)?;
            p += 1;
        }
        Ok(())
    })?;
    Ok(options)
}
/// Gives the number that turns a flow in a file unit into m^3/s. You need it because files
/// often use gallons or litres, not m^3/s.
///
/// Returns m³/s per unit from exact definitions above, using f64 arithmetic rounded to T.
/// # Usage
/// To convert a file flow to m^3/s: multiply it by this factor.
/// `units` is the value that [`inp_read`] returns. Only flows: not lengths or diameters.
/// Do not divide by the factor to get m^3/s.
/// # Errors
/// None: every variant gives a finite positive factor.
/// # Examples
/// ```
/// use ricemath_fluid_network::{FlowUnits, flow_unit_factor};
/// let q = 20.0 * flow_unit_factor::<f64>(FlowUnits::Lps);
/// assert!((q - 0.02).abs() < 1e-15);
/// ```
/// # How it fits
/// Use the unit that [`inp_read`] returns. It changes flows only, not lengths or diameters.
/// # See also
/// - [`inp_read`]: gives the file units.
/// # References
/// - No outside source: the method is defined or derived in the method section.
/// - Method: docs/methods/inp.md#flow_unit_factor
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
