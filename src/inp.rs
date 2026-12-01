//! A reader for the core sections of the EPANET input file format (`.inp`): junctions,
//! reservoirs, tanks, pipes and the options `Units` and `Headloss`, into caller slices.
//!
//! Status: planned. Row `INP-READER` writes this module and its test file `tests/inp.rs`, and
//! sets `status: implemented` in `spec/inp.yaml`. Nothing else is in this file yet.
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
