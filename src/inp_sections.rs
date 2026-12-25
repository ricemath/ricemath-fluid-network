//! The other `.inp` sections (patterns, curves, pumps, valves, times), the unit conversion of a
//! read network to SI, and a writer of the six core sections.
//!
//! Format rules are those of `src/inp.rs`: `;` starts a comment, fields split at spaces and tabs,
//! section names are not case sensitive, `[END]` ends the file. No allocation: the caller gives
//! the output slices. Source: the plain-text layout rules in `src/inp.rs`; no source text of a
//! solver was read. Unit definitions: 1 inch = 25.4 mm exactly and 1 ft = 0.3048 m exactly
//! (the 1959 international yard and pound agreement).

use crate::error::{Error, invalid};
use crate::float::Float;
use crate::inp::{FlowUnits, HeadlossFormula, InpOptions, InpTables, flow_unit_factor};
use core::fmt::Write;

fn parse_error(line: usize, reason: &'static str) -> Error {
    Error::Parse { line, reason }
}

/// Calls `row(line, words)` for each data line of the section `name`.
fn rows<'a>(
    text: &'a str,
    name: &str,
    mut row: impl FnMut(usize, &mut dyn Iterator<Item = &'a str>) -> Result<(), Error>,
) -> Result<(), Error> {
    let mut inside = false;
    for (i, raw) in text.lines().enumerate() {
        let data = raw
            .split(';')
            .next()
            .unwrap_or("")
            .trim_matches([' ', '\t', '\r']);
        if data.is_empty() {
            continue;
        }
        if let Some(header) = data.strip_prefix('[') {
            let (word, _) = header
                .split_once(']')
                .ok_or(parse_error(i + 1, "bad section header"))?;
            if word.eq_ignore_ascii_case("END") {
                break;
            }
            inside = word.eq_ignore_ascii_case(name);
        } else if inside {
            row(
                i + 1,
                &mut data.split([' ', '\t']).filter(|s| !s.is_empty()),
            )?;
        }
    }
    Ok(())
}

fn word<'a>(w: &mut dyn Iterator<Item = &'a str>, line: usize) -> Result<&'a str, Error> {
    w.next().ok_or(parse_error(line, "too few fields"))
}

fn number<T: Float>(word: Option<&str>, line: usize) -> Result<T, Error> {
    let value = word
        .ok_or(parse_error(line, "too few fields"))?
        .parse::<f64>()
        .map_err(|_| parse_error(line, "bad number"))?;
    let rounded = T::from_f64(value);
    (value.is_finite() && rounded.is_finite())
        .then_some(rounded)
        .ok_or(parse_error(line, "bad number"))
}

/// Reads one demand pattern from a network file into your buffer. The pattern is a list of
/// multipliers that repeats over time.
///
/// Reads the multipliers of the pattern `id` from `[PATTERNS]` into `out`; returns their count.
///
/// # Usage
/// A pattern may span several lines (`id v1 v2 ...`); the values join in file order. An id that
/// is absent gives `Ok(0)`. Multipliers are dimensionless; any finite number is kept.
///
/// # Errors
/// [`Error::Parse`] for a bad number or a line with only an id; [`Error::InvalidInput`] named
/// `out` when `out` is too short.
///
/// # Examples
/// ```
/// use ricemath_fluid_network::inp_sections::inp_pattern_read;
/// let mut out = [0.0_f64; 4];
/// let n = inp_pattern_read("[PATTERNS]\nP1 1.0 0.5\nP1 2.0", "P1", &mut out).unwrap();
/// assert_eq!((n, out[2]), (3, 2.0));
/// ```
/// # How it fits
/// Use the values with [`pattern_factor`](crate::tank::pattern_factor). Read the nodes and
/// pipes of the file with [`inp_read`](crate::inp::inp_read).
/// # See also
/// - [`crate::inp_read`]: reads the core sections.
/// # References
/// - Rossman (2020), algorithm; locator: missing; not read by the authors; the formula is used as published elsewhere.
/// - Method: docs/methods/inp_sections.md#inp_pattern_read
/// - Gap: the format subset is written from memory; EPANET manual not read.
pub fn inp_pattern_read<T: Float>(text: &str, id: &str, out: &mut [T]) -> Result<usize, Error> {
    let mut count = 0;
    rows(text, "PATTERNS", |line, words| {
        if words.next() != Some(id) {
            return Ok(());
        }
        let mut any = false;
        for word in words {
            let slot = out.get_mut(count).ok_or(invalid("out", "too short"))?;
            *slot = number(Some(word), line)?;
            count += 1;
            any = true;
        }
        any.then_some(()).ok_or(parse_error(line, "too few fields"))
    })?;
    Ok(count)
}

/// Reads one table of points (a curve) from a network file into your buffer. Use it for a pump
/// curve or a tank volume curve.
///
/// Reads the `(x, y)` points of the curve `id` from `[CURVES]` into `out`; returns their count.
///
/// # Usage
/// Lines are `id x y`. Units stay those of the file; the caller converts. An absent id gives
/// `Ok(0)`. Order and monotonicity are not checked here.
///
/// # Errors
/// [`Error::Parse`] for a bad number or too few fields; [`Error::InvalidInput`] named `out`
/// when `out` is too short.
///
/// # Examples
/// ```
/// use ricemath_fluid_network::inp_sections::inp_curve_read;
/// let mut out = [[0.0_f64; 2]; 3];
/// let n = inp_curve_read("[CURVES]\nC1 0 30\nC1 10 20", "C1", &mut out).unwrap();
/// assert_eq!((n, out[1]), (2, [10.0, 20.0]));
/// ```
/// # How it fits
/// [`inp_pump_read`] gives the pump data of the same file.
/// [`pump_curve_three_points`](crate::pump::pump_curve_three_points) makes a pump curve from
/// three points.
/// # See also
/// - [`crate::inp_read`]: reads the core sections.
/// # References
/// - Rossman (2020), algorithm; locator: missing; not read by the authors; the formula is used as published elsewhere.
/// - Method: docs/methods/inp_sections.md#inp_curve_read
/// - Gap: the format subset is written from memory; EPANET manual not read.
pub fn inp_curve_read<T: Float>(text: &str, id: &str, out: &mut [[T; 2]]) -> Result<usize, Error> {
    let mut count = 0;
    rows(text, "CURVES", |line, words| {
        if words.next() != Some(id) {
            return Ok(());
        }
        let point = [number(words.next(), line)?, number(words.next(), line)?];
        *out.get_mut(count).ok_or(invalid("out", "too short"))? = point;
        count += 1;
        Ok(())
    })?;
    Ok(count)
}

/// One row of `[PUMPS]`: `id node1 node2 [HEAD curve] [POWER p] [SPEED s]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InpPump<'a, T> {
    /// Pump identifier.
    pub id: &'a str,
    /// Start node identifier.
    pub node1: &'a str,
    /// End node identifier.
    pub node2: &'a str,
    /// Identifier of the head curve, when given.
    pub curve: Option<&'a str>,
    /// Constant power, in the power unit of the file, when given.
    pub power: Option<T>,
    /// Relative speed; 1 when missing.
    pub speed: T,
}

/// Reads the data of one pump from a network file: the two nodes that it joins, the id of its
/// head curve (when given), its power (when given) and its relative speed.
///
/// Reads the pump at zero-based `index` of `[PUMPS]`; `Ok(None)` when there are fewer pumps.
///
/// # Usage
/// Keywords are not case sensitive. An unknown keyword is a parse error.
///
/// # Errors
/// [`Error::Parse`] for too few fields, a keyword without a value, an unknown keyword or a bad
/// number.
///
/// # Examples
/// ```
/// use ricemath_fluid_network::inp_sections::inp_pump_read;
/// let p = inp_pump_read::<f64>("[PUMPS]\nPU1 A B HEAD C1 SPEED 0.9", 0).unwrap().unwrap();
/// assert_eq!((p.curve, p.speed), (Some("C1"), 0.9));
/// ```
/// # How it fits
/// Read the points of its curve with [`inp_curve_read`]. [`inp_read`](crate::inp::inp_read)
/// reads the nodes and pipes.
/// # See also
/// - [`crate::inp_read`]: reads the core sections.
/// # References
/// - Rossman (2020), algorithm; locator: missing; not read by the authors; the formula is used as published elsewhere.
/// - Method: docs/methods/inp_sections.md#inp_pump_read
/// - Gap: the format subset is written from memory; EPANET manual not read.
pub fn inp_pump_read<T: Float>(text: &str, index: usize) -> Result<Option<InpPump<'_, T>>, Error> {
    let mut seen = 0;
    let mut found = None;
    rows(text, "PUMPS", |line, words| {
        seen += 1;
        if seen != index + 1 {
            return Ok(());
        }
        let mut pump = InpPump {
            id: word(words, line)?,
            node1: word(words, line)?,
            node2: word(words, line)?,
            curve: None,
            power: None,
            speed: T::from_f64(1.0),
        };
        while let Some(key) = words.next() {
            let value = word(words, line)?;
            if key.eq_ignore_ascii_case("HEAD") {
                pump.curve = Some(value);
            } else if key.eq_ignore_ascii_case("POWER") {
                pump.power = Some(number(Some(value), line)?);
            } else if key.eq_ignore_ascii_case("SPEED") {
                pump.speed = number(Some(value), line)?;
            } else {
                return Err(parse_error(line, "unknown keyword"));
            }
        }
        found = Some(pump);
        Ok(())
    })?;
    Ok(found)
}

/// The type of a valve in `[VALVES]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValveKind {
    /// Pressure reducing valve.
    Prv,
    /// Pressure sustaining valve.
    Psv,
    /// Pressure breaker valve.
    Pbv,
    /// Flow control valve.
    Fcv,
    /// Throttle control valve.
    Tcv,
    /// General purpose valve.
    Gpv,
}

/// One row of `[VALVES]`: `id node1 node2 diameter type setting [minor_loss]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InpValve<'a, T> {
    /// Valve identifier.
    pub id: &'a str,
    /// Start node identifier.
    pub node1: &'a str,
    /// End node identifier.
    pub node2: &'a str,
    /// Diameter, in the diameter unit of the file.
    pub diameter: T,
    /// Valve type.
    pub kind: ValveKind,
    /// Setting, as written (the unit depends on the type).
    pub setting: T,
    /// Minor loss coefficient; 0 when missing.
    pub minor_loss: T,
}

/// Reads the data of one valve from a network file: its nodes, type, size and setting.
///
/// Reads the valve at zero-based `index` of `[VALVES]`; `Ok(None)` when there are fewer valves.
///
/// # Usage
/// The type is one of PRV, PSV, PBV, FCV, TCV, GPV (not case sensitive). For a GPV the
/// setting is read as a number, not as a curve id.
///
/// # Errors
/// [`Error::Parse`] for too few fields, a bad number or an unknown type.
///
/// # Examples
/// ```
/// use ricemath_fluid_network::inp_sections::{ValveKind, inp_valve_read};
/// let v = inp_valve_read::<f64>("[VALVES]\nV1 A B 300 PRV 40", 0).unwrap().unwrap();
/// assert_eq!((v.kind, v.setting, v.minor_loss), (ValveKind::Prv, 40.0, 0.0));
/// ```
/// # How it fits
/// [`inp_read`](crate::inp::inp_read) reads the nodes and pipes of the same file.
/// # See also
/// - [`crate::inp_read`]: reads the core sections.
/// # References
/// - Rossman (2020), algorithm; locator: missing; not read by the authors; the formula is used as published elsewhere.
/// - Method: docs/methods/inp_sections.md#inp_valve_read
/// - Gap: the format subset is written from memory; EPANET manual not read.
pub fn inp_valve_read<T: Float>(
    text: &str,
    index: usize,
) -> Result<Option<InpValve<'_, T>>, Error> {
    let mut seen = 0;
    let mut found = None;
    rows(text, "VALVES", |line, words| {
        seen += 1;
        if seen != index + 1 {
            return Ok(());
        }
        let (id, node1, node2) = (word(words, line)?, word(words, line)?, word(words, line)?);
        let diameter = number(Some(word(words, line)?), line)?;
        let code = word(words, line)?;
        let kinds = [
            ("PRV", ValveKind::Prv),
            ("PSV", ValveKind::Psv),
            ("PBV", ValveKind::Pbv),
            ("FCV", ValveKind::Fcv),
            ("TCV", ValveKind::Tcv),
            ("GPV", ValveKind::Gpv),
        ];
        let kind = kinds
            .into_iter()
            .find(|(name, _)| code.eq_ignore_ascii_case(name))
            .map(|(_, kind)| kind)
            .ok_or(parse_error(line, "unknown valve type"))?;
        let setting = number(Some(word(words, line)?), line)?;
        let minor_loss = match words.next() {
            Some(w) => number(Some(w), line)?,
            None => T::from_f64(0.0),
        };
        found = Some(InpValve {
            id,
            node1,
            node2,
            diameter,
            kind,
            setting,
            minor_loss,
        });
        Ok(())
    })?;
    Ok(found)
}

/// The time settings of `[TIMES]`, in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InpTimes<T> {
    /// Total duration; 0 when missing.
    pub duration: T,
    /// Hydraulic time step; 3600 when missing.
    pub hydraulic_step: T,
    /// Pattern time step; 3600 when missing.
    pub pattern_step: T,
}

fn clock_seconds<'a>(mut words: impl Iterator<Item = &'a str>, line: usize) -> Result<f64, Error> {
    let first = words.next().ok_or(parse_error(line, "too few fields"))?;
    let bad = || parse_error(line, "bad number");
    let total = if first.contains(':') {
        let mut scale = 3600.0;
        let mut sum = 0.0;
        for part in first.split(':') {
            sum += part.parse::<f64>().map_err(|_| bad())? * scale;
            scale /= 60.0;
        }
        sum
    } else {
        let unit = words.next().unwrap_or("HOURS");
        let factor = [
            ("SEC", 1.0),
            ("SECONDS", 1.0),
            ("MIN", 60.0),
            ("MINUTES", 60.0),
        ]
        .into_iter()
        .chain([("HOURS", 3600.0), ("DAYS", 86400.0)])
        .find(|(code, _)| unit.eq_ignore_ascii_case(code))
        .map(|(_, f)| f)
        .ok_or(parse_error(line, "unknown time unit"))?;
        first.parse::<f64>().map_err(|_| bad())? * factor
    };
    (total.is_finite() && total >= 0.0)
        .then_some(total)
        .ok_or_else(bad)
}

/// Reads the run time and the time steps of a network file, in seconds. Use it to set up
/// [`eps_run`](crate::eps::eps_run).
///
/// Reads `Duration`, `Hydraulic Timestep` and `Pattern Timestep` of `[TIMES]` in seconds.
///
/// # Usage
/// A value is `H:MM`, `H:MM:SS`, or a number with a unit (SEC, MIN, HOURS, DAYS; hours when
/// no unit). Other keys are skipped. Valid range: finite and not negative.
///
/// # Errors
/// [`Error::Parse`] for a bad number, an unknown unit or a missing value.
///
/// # Examples
/// ```
/// use ricemath_fluid_network::inp_sections::inp_times_read;
/// let t = inp_times_read::<f64>("[TIMES]\nDuration 24:00\nHydraulic Timestep 15 min").unwrap();
/// assert_eq!((t.duration, t.hydraulic_step), (86400.0, 900.0));
/// ```
/// # How it fits
/// The values fit the `steps`, `hydraulic_step` and `pattern_step` of
/// [`eps_run`](crate::eps::eps_run).
/// # See also
/// - [`crate::inp_read`]: reads the core sections.
/// # References
/// - Rossman (2020), algorithm; locator: missing; not read by the authors; the formula is used as published elsewhere.
/// - Method: docs/methods/inp_sections.md#inp_times_read
/// - Gap: the format subset is written from memory; EPANET manual not read.
pub fn inp_times_read<T: Float>(text: &str) -> Result<InpTimes<T>, Error> {
    let mut out = [0.0, 3600.0, 3600.0];
    rows(text, "TIMES", |line, words| {
        let first = words.next().unwrap_or("");
        let slot = if first.eq_ignore_ascii_case("DURATION") {
            0
        } else if words
            .next()
            .is_some_and(|w| w.eq_ignore_ascii_case("TIMESTEP"))
        {
            if first.eq_ignore_ascii_case("HYDRAULIC") {
                1
            } else if first.eq_ignore_ascii_case("PATTERN") {
                2
            } else {
                return Ok(());
            }
        } else {
            return Ok(());
        };
        let value = clock_seconds(words, line)?;
        *out.get_mut(slot).ok_or(parse_error(line, "bad key"))? = value;
        Ok(())
    })?;
    Ok(InpTimes {
        duration: T::from_f64(out[0]),
        hydraulic_step: T::from_f64(out[1]),
        pattern_step: T::from_f64(out[2]),
    })
}

fn is_us(units: FlowUnits) -> bool {
    matches!(
        units,
        FlowUnits::Cfs | FlowUnits::Gpm | FlowUnits::Mgd | FlowUnits::Imgd | FlowUnits::Afd
    )
}

/// Gives the number that turns a length of a network file (such as an elevation or a pipe
/// length) into m. Which unit the file uses depends on its flow unit.
///
/// Metres per file length unit (elevation, head, length, tank dimensions): ft for the flow
/// units CFS, GPM, MGD, IMGD, AFD; m for the others.
///
/// # Usage
/// Multiply a file length by this factor to get metres.
///
/// # Errors
/// None.
///
/// # Examples
/// ```
/// use ricemath_fluid_network::{FlowUnits, inp_sections::inp_length_factor};
/// assert_eq!(inp_length_factor::<f64>(FlowUnits::Gpm), 0.3048);
/// ```
/// # How it fits
/// [`inp_diameter_factor`] does the same for pipe diameters. [`flow_unit_factor`] does it for
/// flows. [`inp_convert_si`] applies all of them.
/// # See also
/// - [`crate::inp_read`]: reads the core sections.
/// # References
/// - No outside source: the method is defined or derived in the method section.
/// - Method: docs/methods/inp_sections.md#inp_length_factor
#[must_use]
pub fn inp_length_factor<T: Float>(units: FlowUnits) -> T {
    T::from_f64(if is_us(units) { 0.3048 } else { 1.0 })
}

/// Gives the number that turns a pipe diameter of a network file into m. The file gives
/// diameters in inches or in mm, as its flow unit says.
///
/// Metres per file pipe-diameter unit: inch (0.0254 m) for the US flow units, mm (0.001 m)
/// for the others.
///
/// # Usage
/// Multiply a file pipe diameter by this factor to get metres.
///
/// # Errors
/// None.
///
/// # Examples
/// ```
/// use ricemath_fluid_network::{FlowUnits, inp_sections::inp_diameter_factor};
/// assert_eq!(inp_diameter_factor::<f64>(FlowUnits::Lps), 0.001);
/// ```
/// # How it fits
/// [`inp_length_factor`] does the same for lengths. [`inp_convert_si`] applies all the factors.
/// # See also
/// - [`crate::inp_read`]: reads the core sections.
/// # References
/// - No outside source: the method is defined or derived in the method section.
/// - Method: docs/methods/inp_sections.md#inp_diameter_factor
#[must_use]
pub fn inp_diameter_factor<T: Float>(units: FlowUnits) -> T {
    T::from_f64(if is_us(units) { 0.0254 } else { 0.001 })
}

/// Turns the numbers of a network that you read from a file into SI units (m and m^3/s), in
/// place. Call it once, after [`inp_read`](crate::inp::inp_read).
///
/// Converts the values of a read network to SI in place: lengths and heads to m, pipe
/// diameters to m, junction demands to m^3/s. Roughness and minor loss stay as written.
///
/// # Usage
/// Call once after `inp_read`, with `options.units`. A second call converts again.
///
/// # Errors
/// [`Error::NoValue`] when a converted value is not finite in `T`; the tables may be partly
/// converted then.
///
/// # Examples
/// ```
/// use ricemath_fluid_network::{FlowUnits, FixedHead, InpTables, inp_sections::inp_convert_si};
/// let mut r = [FixedHead { head: 100.0_f64 }];
/// let mut t = InpTables { junction_ids: &mut [], junctions: &mut [], reservoir_ids: &mut [""],
///     reservoirs: &mut r, tank_ids: &mut [], tanks: &mut [], pipe_ids: &mut [], pipes: &mut [] };
/// inp_convert_si(FlowUnits::Gpm, &mut t).unwrap();
/// assert!((r[0].head - 30.48).abs() < 1e-12);
/// ```
/// # How it fits
/// It uses [`inp_length_factor`], [`inp_diameter_factor`] and [`flow_unit_factor`].
/// # See also
/// - [`crate::inp_read`]: reads the core sections.
/// # References
/// - No outside source: the method is defined or derived in the method section.
/// - Method: docs/methods/inp_sections.md#inp_convert_si
pub fn inp_convert_si<T: Float>(
    units: FlowUnits,
    tables: &mut InpTables<'_, '_, T>,
) -> Result<(), Error> {
    let (len, dia, flow) = (
        inp_length_factor::<T>(units),
        inp_diameter_factor::<T>(units),
        flow_unit_factor::<T>(units),
    );
    let check = |v: T| {
        v.is_finite().then_some(v).ok_or(Error::NoValue {
            reason: "a result is not a finite value of the type",
        })
    };
    for j in tables.junctions.iter_mut() {
        j.elevation = check(j.elevation * len)?;
        j.demand = check(j.demand * flow)?;
    }
    for r in tables.reservoirs.iter_mut() {
        r.head = check(r.head * len)?;
    }
    for t in tables.tanks.iter_mut() {
        t.elevation = check(t.elevation * len)?;
        t.init_level = check(t.init_level * len)?;
        t.min_level = check(t.min_level * len)?;
        t.max_level = check(t.max_level * len)?;
        t.diameter = check(t.diameter * len)?;
    }
    for p in tables.pipes.iter_mut() {
        p.length = check(p.length * len)?;
        p.diameter = check(p.diameter * dia)?;
    }
    Ok(())
}

struct Cursor<'b> {
    buf: &'b mut [u8],
    len: usize,
}

impl Write for Cursor<'_> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let end = self.len + s.len();
        self.buf
            .get_mut(self.len..end)
            .ok_or(core::fmt::Error)?
            .copy_from_slice(s.as_bytes());
        self.len = end;
        Ok(())
    }
}

fn units_code(units: FlowUnits) -> &'static str {
    match units {
        FlowUnits::Cfs => "CFS",
        FlowUnits::Gpm => "GPM",
        FlowUnits::Mgd => "MGD",
        FlowUnits::Imgd => "IMGD",
        FlowUnits::Afd => "AFD",
        FlowUnits::Lps => "LPS",
        FlowUnits::Lpm => "LPM",
        FlowUnits::Mld => "MLD",
        FlowUnits::Cmh => "CMH",
        FlowUnits::Cmd => "CMD",
    }
}

fn formula_code(h: HeadlossFormula) -> &'static str {
    match h {
        HeadlossFormula::HazenWilliams => "H-W",
        HeadlossFormula::DarcyWeisbach => "D-W",
        HeadlossFormula::ChezyManning => "C-M",
    }
}

/// Writes a network as the text of a network file. Use it to save a network that you made or
/// changed, and to read it again later.
///
/// Writes the six core sections (JUNCTIONS, RESERVOIRS, TANKS, PIPES, OPTIONS, END) as text
/// into `out`; returns the number of bytes written.
///
/// # Usage
/// Values are written in the units they have (no conversion), with the shortest decimal that
/// reads back to the same f64. `inp_read` of the output gives the same tables and options.
/// Tank minimum volume and curve, patterns, pump and valve rows are not written. Node ids must
/// not contain spaces, tabs or `;`.
///
/// # Errors
/// [`Error::InvalidInput`] named `tables` for slices of unequal length, a pipe node index out of
/// range or an id that cannot be read back; named `out` when `out` is too short.
///
/// # Examples
/// ```
/// use ricemath_fluid_network::{InpTables, inp_read, inp_sections::inp_write};
/// let mut t = InpTables::<f64> { junction_ids: &mut [], junctions: &mut [], reservoir_ids: &mut [],
///     reservoirs: &mut [], tank_ids: &mut [], tanks: &mut [], pipe_ids: &mut [], pipes: &mut [] };
/// let o = inp_read("[OPTIONS]\nUNITS LPS", &mut t).unwrap();
/// let mut buf = [0u8; 256];
/// let n = inp_write(o, &t, &mut buf).unwrap();
/// assert!(core::str::from_utf8(&buf[..n]).unwrap().contains("UNITS LPS"));
/// ```
/// # How it fits
/// [`inp_read`](crate::inp::inp_read) reads the text that this function writes.
/// # See also
/// - [`crate::inp_read`]: reads the core sections.
/// # References
/// - Rossman (2020), algorithm; locator: missing; not read by the authors; the formula is used as published elsewhere.
/// - Method: docs/methods/inp_sections.md#inp_write
/// - Gap: the format subset is written from memory; EPANET manual not read.
pub fn inp_write<T: Float>(
    options: InpOptions,
    tables: &InpTables<'_, '_, T>,
    out: &mut [u8],
) -> Result<usize, Error> {
    let bad = || invalid("tables", "incorrect slice");
    if tables.junction_ids.len() != tables.junctions.len()
        || tables.reservoir_ids.len() != tables.reservoirs.len()
        || tables.tank_ids.len() != tables.tanks.len()
        || tables.pipe_ids.len() != tables.pipes.len()
    {
        return Err(bad());
    }
    let ids = [
        &*tables.junction_ids,
        &*tables.reservoir_ids,
        &*tables.tank_ids,
        &*tables.pipe_ids,
    ];
    let readable = |s: &&str| !s.is_empty() && !s.contains([' ', '\t', ';', '[', '\r', '\n']);
    if !ids.iter().all(|list| list.iter().all(readable)) {
        return Err(bad());
    }
    let node = |i: usize| ids[..3].iter().copied().flatten().nth(i).ok_or_else(bad);
    let mut w = Cursor { buf: out, len: 0 };
    let full = |_| invalid("out", "too short");
    let mut put = |args: core::fmt::Arguments<'_>| w.write_fmt(args).map_err(full);
    put(format_args!("[JUNCTIONS]\n"))?;
    for (id, j) in tables.junction_ids.iter().zip(tables.junctions.iter()) {
        put(format_args!(
            "{id} {:?} {:?}\n",
            j.elevation.to_f64(),
            j.demand.to_f64()
        ))?;
    }
    put(format_args!("[RESERVOIRS]\n"))?;
    for (id, r) in tables.reservoir_ids.iter().zip(tables.reservoirs.iter()) {
        put(format_args!("{id} {:?}\n", r.head.to_f64()))?;
    }
    put(format_args!("[TANKS]\n"))?;
    for (id, t) in tables.tank_ids.iter().zip(tables.tanks.iter()) {
        put(format_args!(
            "{id} {:?} {:?} {:?} {:?} {:?}\n",
            t.elevation.to_f64(),
            t.init_level.to_f64(),
            t.min_level.to_f64(),
            t.max_level.to_f64(),
            t.diameter.to_f64()
        ))?;
    }
    put(format_args!("[PIPES]\n"))?;
    for (id, p) in tables.pipe_ids.iter().zip(tables.pipes.iter()) {
        let status = if p.open { "OPEN" } else { "CLOSED" };
        put(format_args!(
            "{id} {} {} {:?} {:?} {:?} {:?} {status}\n",
            node(p.start)?,
            node(p.end)?,
            p.length.to_f64(),
            p.diameter.to_f64(),
            p.roughness.to_f64(),
            p.minor_loss.to_f64()
        ))?;
    }
    put(format_args!(
        "[OPTIONS]\nUNITS {}\nHEADLOSS {}\n[END]\n",
        units_code(options.units),
        formula_code(options.headloss)
    ))?;
    Ok(w.len)
}
