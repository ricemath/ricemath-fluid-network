//! Writes the validation report as JSON to the path that is the first argument.
//!
//! Each public function is replayed over its fixture rows in `f64` and `f32`. The replay
//! helper panics on a failed row, so a written report means that every row passed.

use ricemath_fluid_network::{
    EpsBuffers, EpsModel, EpsResults, Error, FixedHead, Float, FlowUnits, GRAVITY, InpTables,
    Junction, Law, Options, Pipe, darcy_friction_factor, darcy_weisbach_loss, emitter_flow,
    eps_run, flow_unit_factor, gga_solve, hazen_williams_loss, hazen_williams_resistance,
    inp_counts, inp_read, manning_loss, minor_loss, pattern_factor, pipe_loss, pressure_demand,
    pump_curve_one_point, pump_curve_three_points, pump_gain, reynolds, tank_area, tank_step,
    tank_volume, work_len,
};

const UNITS: [FlowUnits; 10] = {
    use FlowUnits::{Afd, Cfs, Cmd, Cmh, Gpm, Imgd, Lpm, Lps, Mgd, Mld};
    [Cfs, Gpm, Mgd, Imgd, Afd, Lps, Lpm, Mld, Cmh, Cmd]
};

fn missing() -> Error {
    Error::InvalidInput {
        name: "code",
        reason: "no such entry",
    }
}

/// The entry `i` of a slice, or an error for an entry that the slice does not have.
fn get<V: Copy>(v: &[V], i: usize) -> Result<V, Error> {
    v.get(i).copied().ok_or_else(missing)
}

fn count<T: Float>(c: usize) -> T {
    T::from_f64(f64::from(u32::try_from(c).unwrap_or(u32::MAX)))
}

/// The first `N` arguments of a row as an array, so that a closure needs no slice index.
fn args<T: Float, const N: usize>(a: &[T]) -> Result<[T; N], Error> {
    a.first_chunk::<N>().copied().ok_or_else(missing)
}

/// `gga_solve` with the pipe law of `tests/gga.rs`: Hazen-Williams plus the minor loss.
fn gga<T: Float>(a: &[T]) -> Result<T, Error> {
    let d = common::network(a)?;
    let (nj, np) = (d.junctions.len(), d.pipes.len());
    let mut work = vec![T::ZERO; work_len(nj, np)];
    let (mut heads, mut flows) = (vec![T::ZERO; nj], vec![T::ZERO; np]);
    let law = |k: usize, q: T| {
        let p: Pipe<T> = get(&d.pipes, k)?;
        let [mut h, mut g] = hazen_williams_loss(q, p.length, p.diameter, p.roughness)?;
        if p.minor_loss > T::ZERO {
            let area = T::PI * p.diameter * p.diameter / T::from_f64(4.0);
            let v = q / area;
            let gravity = T::from_f64(GRAVITY);
            h = h + p.minor_loss * (v * v.abs()) / (T::TWO * gravity);
            g = g + p.minor_loss * v.abs() / (gravity * area);
        }
        Ok([h, g])
    };
    let options = Options::standard();
    gga_solve(
        &d.network(),
        law,
        &options,
        &mut work,
        &mut heads,
        &mut flows,
    )?;
    d.pick(&[&heads, &flows])
}

fn eps<T: Float>(a: &[T]) -> Result<T, Error> {
    let d = common::eps(a)?;
    let model = EpsModel {
        junctions: &d.junctions,
        reservoirs: &d.reservoirs,
        tanks: &d.tanks,
        pipes: &d.pipes,
        law: Law::HazenWilliams,
        pattern: &d.pattern,
        pattern_step: d.pattern_step,
        hydraulic_step: d.hydraulic_step,
        steps: d.steps,
    };
    let (nj, nt, np) = (d.junctions.len(), d.tanks.len(), d.pipes.len());
    let mut work = vec![T::ZERO; work_len(nj, np)];
    let mut junctions = d.junctions.clone();
    let mut fixed = vec![FixedHead { head: T::ZERO }; d.reservoirs.len() + nt];
    let mut heads = vec![T::ZERO; d.steps * nj];
    let mut flows = vec![T::ZERO; d.steps * np];
    let mut levels = vec![T::ZERO; (d.steps + 1) * nt];
    let buffers = EpsBuffers {
        work: &mut work,
        junctions: &mut junctions,
        fixed: &mut fixed,
    };
    let results = EpsResults {
        heads: &mut heads,
        flows: &mut flows,
        levels: &mut levels,
    };
    eps_run(&model, &Options::standard(), buffers, results)?;
    d.pick(&[&heads, &flows, &levels])
}

fn read<T: Float>(a: &[T]) -> Result<T, Error> {
    let [file, kind, entry] = args(a)?;
    let text = common::inp_text(file)?;
    let (kind, i) = (common::int(kind)?, common::int(entry)?);
    let c = inp_counts(&text)?;
    let zero = Junction {
        elevation: T::ZERO,
        demand: T::ZERO,
    };
    let mut junction_ids = vec![""; c.junctions];
    let mut junctions = vec![zero; c.junctions];
    let mut reservoir_ids = vec![""; c.reservoirs];
    let mut reservoirs = vec![FixedHead { head: T::ZERO }; c.reservoirs];
    let mut tank_ids = vec![""; c.tanks];
    let mut tanks = vec![common::tank(&[T::ZERO; 5])?; c.tanks];
    let mut pipe_ids = vec![""; c.pipes];
    let mut pipes = vec![common::loss_pipe(&[T::ZERO; 4])?; c.pipes];
    let o = inp_read(
        &text,
        &mut InpTables {
            junction_ids: &mut junction_ids,
            junctions: &mut junctions,
            reservoir_ids: &mut reservoir_ids,
            reservoirs: &mut reservoirs,
            tank_ids: &mut tank_ids,
            tanks: &mut tanks,
            pipe_ids: &mut pipe_ids,
            pipes: &mut pipes,
        },
    )?;
    Ok(match kind {
        0 => get(&junctions, i)?.elevation,
        1 => get(&junctions, i)?.demand,
        2 => get(&reservoirs, i)?.head,
        3 => get(&tanks, i)?.elevation,
        4 => get(&tanks, i)?.init_level,
        5 => get(&tanks, i)?.min_level,
        6 => get(&tanks, i)?.max_level,
        7 => get(&tanks, i)?.diameter,
        8 => count(get(&pipes, i)?.start),
        9 => count(get(&pipes, i)?.end),
        10 => get(&pipes, i)?.length,
        11 => get(&pipes, i)?.diameter,
        12 => get(&pipes, i)?.roughness,
        13 => get(&pipes, i)?.minor_loss,
        14 => count(usize::from(get(&pipes, i)?.open)),
        15 => count(o.units as usize),
        _ => count(o.headloss as usize),
    })
}

/// Appends one line for `function` in the type `T`.
fn line<T: Float>(
    out: &mut Vec<String>,
    function: &str,
    f: impl Fn(&[T]) -> Result<T, Error>,
) -> std::io::Result<()> {
    let r = common::replay::<T, _>(function, f)?;
    let (rows, error_rows, x_rows) = r.counts();
    let worst = r.worst;
    let kind = if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    };
    out.push(format!(
        "  {{\"function\": \"{function}\", \"type\": \"{kind}\", \"rows\": {rows}, \
         \"error_rows\": {error_rows}, \"x_rows\": {x_rows}, \"worst\": {worst:.3e}}}"
    ));
    Ok(())
}

/// Adds the f64 line and then the f32 line of one function.
macro_rules! both {
    ($out:ident, $name:literal, $f:expr) => {
        line::<f64>($out, $name, $f)?;
        line::<f32>($out, $name, $f)?;
    };
}

/// The report lines, in the order of the modules in `src/lib.rs`, f64 before f32.
fn report() -> std::io::Result<Vec<String>> {
    let mut out = Vec::new();
    darcy_to_law(&mut out)?;
    manning_to_tank(&mut out)?;
    Ok(out)
}

fn darcy_to_law(out: &mut Vec<String>) -> std::io::Result<()> {
    // darcy
    both!(out, "reynolds", |a| {
        let [q, d, nu] = args(a)?;
        reynolds(q, d, nu)
    });
    both!(out, "darcy_friction_factor", |a| {
        let [re, rr] = args(a)?;
        darcy_friction_factor(re, rr)
    });
    both!(out, "darcy_weisbach_loss", |a| {
        let [i, q, l, d, e, nu] = args(a)?;
        darcy_weisbach_loss(q, l, d, e, nu).and_then(|v| get(&v, common::int(i)?))
    });
    // demand
    both!(out, "emitter_flow", |a| {
        let [i, c, g, p] = args(a)?;
        emitter_flow(c, g, p).and_then(|v| get(&v, common::int(i)?))
    });
    both!(out, "pressure_demand", |a| {
        let [i, d, p, lo, hi, e] = args(a)?;
        pressure_demand(d, p, lo, hi, e).and_then(|v| get(&v, common::int(i)?))
    });
    // eps, gga
    both!(out, "eps_run", eps);
    both!(out, "gga_solve", gga);
    // headloss
    both!(out, "hazen_williams_resistance", |a| {
        let [l, d, c] = args(a)?;
        hazen_williams_resistance(l, d, c)
    });
    both!(out, "hazen_williams_loss", |a| {
        let [i, q, l, d, c] = args(a)?;
        hazen_williams_loss(q, l, d, c).and_then(|v| get(&v, common::int(i)?))
    });
    // inp
    both!(out, "inp_counts", |a| {
        let [file, which] = args(a)?;
        let c = inp_counts(&common::inp_text(file)?)?;
        let all = [c.junctions, c.reservoirs, c.tanks, c.pipes];
        get(&all, common::int(which)?).map(count)
    });
    both!(out, "inp_read", read);
    both!(out, "flow_unit_factor", |a| {
        let [code] = args(a)?;
        get(&UNITS, common::int(code)?).map(flow_unit_factor)
    });
    // law
    both!(out, "pipe_loss", |a| {
        let [i, kind, nu, q, l, d, r, k] = args(a)?;
        let law = match common::int(kind)? {
            0 => Law::HazenWilliams,
            1 => Law::DarcyWeisbach { viscosity: nu },
            _ => Law::ChezyManning,
        };
        pipe_loss(law, &common::loss_pipe(&[l, d, r, k])?, q).and_then(|v| get(&v, common::int(i)?))
    });
    Ok(())
}

fn manning_to_tank(out: &mut Vec<String>) -> std::io::Result<()> {
    // manning, minor
    both!(out, "manning_loss", |a| {
        let [i, q, l, d, n] = args(a)?;
        manning_loss(q, l, d, n).and_then(|v| get(&v, common::int(i)?))
    });
    both!(out, "minor_loss", |a| {
        let [i, q, d, k] = args(a)?;
        minor_loss(q, d, k).and_then(|v| get(&v, common::int(i)?))
    });
    // pump
    both!(out, "pump_curve_one_point", |a| {
        let [i, q, h] = args(a)?;
        pump_curve_one_point(q, h).and_then(|v| get(&v, common::int(i)?))
    });
    both!(out, "pump_curve_three_points", |a| {
        let [i, q0, h0, q1, h1, q2, h2] = args(a)?;
        pump_curve_three_points([[q0, h0], [q1, h1], [q2, h2]])
            .and_then(|v| get(&v, common::int(i)?))
    });
    both!(out, "pump_gain", |a| {
        let [i, c0, c1, c2, speed, q] = args(a)?;
        pump_gain([c0, c1, c2], speed, q).and_then(|v| get(&v, common::int(i)?))
    });
    // tank
    both!(out, "tank_area", |a| {
        tank_area(&common::tank(&args::<_, 5>(a)?)?)
    });
    both!(out, "tank_volume", |a| {
        let [e, i, lo, hi, d, level] = args(a)?;
        tank_volume(&common::tank(&[e, i, lo, hi, d])?, level)
    });
    both!(out, "tank_step", |a| {
        let [e, i, lo, hi, d, level, inflow, dt] = args(a)?;
        tank_step(&common::tank(&[e, i, lo, hi, d])?, level, inflow, dt)
    });
    both!(out, "pattern_factor", |a| {
        let n = common::int(get(a, 0)?)?;
        let factors = a.get(1..=n).ok_or_else(missing)?;
        pattern_factor(factors, get(a, n + 1)?, get(a, n + 2)?)
    });
    Ok(())
}

fn main() -> std::io::Result<()> {
    let path = std::env::args_os().nth(1).ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, "no output path argument")
    })?;
    std::fs::write(path, format!("[\n{}\n]\n", report()?.join(",\n")))
}

// The report uses checked decoders because it is an executable, outside the test harness.
mod common {
    use super::{args, get, missing};
    use ricemath_fluid_network::{Error, FixedHead, Float, Junction, Network, Pipe, Tank};
    use std::collections::HashMap;
    use std::fs;
    use std::path::PathBuf;

    fn fixture_path(name: &str) -> PathBuf {
        [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
            .iter()
            .collect()
    }

    pub(super) fn file_of<T: Float>() -> &'static str {
        if T::MANTISSA_DIGITS == 53 {
            "values.tsv"
        } else {
            "values_f32.tsv"
        }
    }

    fn num(field: &str) -> std::io::Result<f64> {
        field.parse().map_err(|e| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("bad number {field:?}: {e}"),
            )
        })
    }

    fn rows<T: Float>() -> std::io::Result<Vec<Row>> {
        let name = file_of::<T>();
        let text = fs::read_to_string(fixture_path(name))?;
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns = "function\targs\terror\to\tscale\tk\tx\tmono\tgroup";
        assert_eq!(lines.next(), Some(columns), "{name}: column line");
        lines
            .map(|l| {
                let f: Vec<&str> = l.split('\t').collect();
                let [function, arguments, error, o, scale, k, x, mono, group] = f
                    .as_slice()
                    .first_chunk::<9>()
                    .copied()
                    .filter(|_| f.len() == 9)
                    .ok_or_else(|| {
                        std::io::Error::new(
                            std::io::ErrorKind::InvalidData,
                            format!("{name}: bad row {l:?}"),
                        )
                    })?;
                let value = error == "-";
                Ok(Row {
                    function: function.to_string(),
                    args: if arguments == "-" {
                        Vec::new()
                    } else {
                        arguments
                            .split(',')
                            .map(num)
                            .collect::<std::io::Result<_>>()?
                    },
                    error: (!value).then(|| error.to_string()),
                    o: if value { num(o)? } else { f64::NAN },
                    scale: if value { num(scale)? } else { f64::NAN },
                    k: if value { num(k)? } else { f64::NAN },
                    x: if x == "-" { None } else { Some(num(x)?) },
                    mono: mono.to_string(),
                    group: group.to_string(),
                })
            })
            .collect()
    }

    pub(super) fn int<T: Float>(v: T) -> Result<usize, Error> {
        format!("{}", v.to_f64()).parse().map_err(|_| missing())
    }

    pub(super) fn tank<T: Float>(v: &[T]) -> Result<Tank<T>, Error> {
        let [elevation, init_level, min_level, max_level, diameter] = args(v)?;
        Ok(Tank {
            elevation,
            init_level,
            min_level,
            max_level,
            diameter,
        })
    }

    pub(super) fn loss_pipe<T: Float>(v: &[T]) -> Result<Pipe<T>, Error> {
        let [length, diameter, roughness, minor_loss] = args(v)?;
        Ok(Pipe {
            start: 0,
            end: 1,
            length,
            diameter,
            roughness,
            minor_loss,
            open: true,
        })
    }

    fn pipe7<T: Float>(v: &[T]) -> Result<Pipe<T>, Error> {
        let [start, end, length, diameter, roughness, minor_loss, open] = args(v)?;
        Ok(Pipe {
            start: int(start)?,
            end: int(end)?,
            length,
            diameter,
            roughness,
            minor_loss,
            open: int(open)? != 0,
        })
    }

    fn junction<T: Float>(v: &[T]) -> Result<Junction<T>, Error> {
        let [elevation, demand] = args(v)?;
        Ok(Junction { elevation, demand })
    }

    fn groups<T: Float, const N: usize>(
        a: &[T],
        mut pos: usize,
        counts: [T; N],
        widths: [usize; N],
    ) -> Result<[&[T]; N], Error> {
        let mut out = [&[][..]; N];
        for ((slot, c), w) in out.iter_mut().zip(counts).zip(widths) {
            let end = int(c)?
                .checked_mul(w)
                .and_then(|n| pos.checked_add(n))
                .ok_or_else(missing)?;
            *slot = a.get(pos..end).ok_or_else(missing)?;
            pos = end;
        }
        Ok(out)
    }

    #[derive(Debug)]
    pub(super) struct Data<T> {
        kind: usize,
        index: usize,
        pub(super) steps: usize,
        pub(super) hydraulic_step: T,
        pub(super) pattern_step: T,
        pub(super) junctions: Vec<Junction<T>>,
        pub(super) reservoirs: Vec<FixedHead<T>>,
        pub(super) tanks: Vec<Tank<T>>,
        pub(super) pipes: Vec<Pipe<T>>,
        pub(super) pattern: Vec<T>,
    }

    impl<T: Float> Data<T> {
        pub(super) fn network(&self) -> Network<'_, T> {
            Network {
                junctions: &self.junctions,
                fixed: &self.reservoirs,
                pipes: &self.pipes,
            }
        }
        pub(super) fn pick(&self, results: &[&[T]]) -> Result<T, Error> {
            get(get(results, self.kind)?, self.index)
        }
    }

    pub(super) fn network<T: Float>(a: &[T]) -> Result<Data<T>, Error> {
        let [kind, index, nj, nf, np] = args(a)?;
        let [junctions, fixed, pipes] = groups(a, 5, [nj, nf, np], [2, 1, 7])?;
        Ok(Data {
            kind: int(kind)?,
            index: int(index)?,
            steps: 0,
            hydraulic_step: T::ZERO,
            pattern_step: T::ZERO,
            junctions: junctions
                .chunks_exact(2)
                .map(junction)
                .collect::<Result<_, _>>()?,
            reservoirs: fixed.iter().map(|&head| FixedHead { head }).collect(),
            pipes: pipes.chunks_exact(7).map(pipe7).collect::<Result<_, _>>()?,
            tanks: Vec::new(),
            pattern: Vec::new(),
        })
    }

    pub(super) fn eps<T: Float>(a: &[T]) -> Result<Data<T>, Error> {
        let [
            kind,
            index,
            nj,
            nr,
            nt,
            np,
            steps,
            hydraulic_step,
            pattern_step,
            npat,
        ] = args(a)?;
        let [junctions, reservoirs, tanks, pipes, pattern] =
            groups(a, 10, [nj, nr, nt, np, npat], [2, 1, 5, 7, 1])?;
        Ok(Data {
            kind: int(kind)?,
            index: int(index)?,
            steps: int(steps)?,
            hydraulic_step,
            pattern_step,
            junctions: junctions
                .chunks_exact(2)
                .map(junction)
                .collect::<Result<_, _>>()?,
            reservoirs: reservoirs.iter().map(|&head| FixedHead { head }).collect(),
            tanks: tanks.chunks_exact(5).map(tank).collect::<Result<_, _>>()?,
            pipes: pipes.chunks_exact(7).map(pipe7).collect::<Result<_, _>>()?,
            pattern: pattern.to_vec(),
        })
    }

    pub(super) fn inp_text<T: Float>(file: T) -> Result<String, Error> {
        let files = [
            "net_1.inp",
            "net_2.inp",
            "bad_node.inp",
            "bad_number.inp",
            "bad_status.inp",
            "before_section.inp",
            "few_fields.inp",
            "bad_units.inp",
        ];
        let index = int(file)?.checked_sub(1).ok_or_else(missing)?;
        fs::read_to_string(fixture_path(get(&files, index)?)).map_err(|_| missing())
    }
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
    pub(crate) fn replay<T: Float, F: Fn(&[T]) -> Result<T, Error>>(
        function: &str,
        f: F,
    ) -> std::io::Result<Report> {
        let file = file_of::<T>();
        let eps = T::EPSILON.to_f64();
        let tiny = T::MIN_POSITIVE.to_f64();
        let mut report = Report::default();
        let mut failures = Vec::new();
        let mut last: HashMap<String, (f64, f64)> = HashMap::new();
        for r in rows::<T>()?.iter().filter(|r| r.function == function) {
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
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_replay_report_is_byte_identical() {
        // Given the fixtures, when replayed, then the checked report keeps every report byte.
        let actual = format!("[\n{}\n]\n", report().expect("replay fixtures").join(",\n"));
        assert_eq!(actual, include_str!("../docs/validation-report.json"));
    }

    #[test]
    #[should_panic(expected = "failed rows")]
    fn replay_rejects_wrong_values() {
        // Given incorrect values, when replayed, then the report rejects the failed rows.
        common::replay::<f64, _>("hazen_williams_loss", |a| {
            let [i, q, l, d, c] = args(a)?;
            hazen_williams_loss(q, l, d, c)
                .and_then(|v| get(&v, common::int(i)?))
                .map(|v| v * (1.0 + 1e-12))
        })
        .expect("read fixtures");
    }

    #[test]
    #[should_panic(expected = "failed rows")]
    fn replay_rejects_wrong_f32_values() {
        // Given incorrect f32 values, when replayed, then its type-specific bounds reject them.
        common::replay::<f32, _>("hazen_williams_loss", |a| {
            let [i, q, l, d, c] = args(a)?;
            hazen_williams_loss(q, l, d, c)
                .and_then(|v| get(&v, common::int(i)?))
                .map(|v| v * (1.0 + 1e-5))
        })
        .expect("read fixtures");
    }

    #[test]
    #[should_panic(expected = "failed rows")]
    fn replay_rejects_wrong_error_names() {
        // Given a mismatched input error, when replayed, then the expected error name is enforced.
        common::replay::<f64, _>("hazen_williams_loss", |a| {
            let [i, q, l, d, c] = args(a)?;
            hazen_williams_loss(q, l, d, c)
                .and_then(|v| get(&v, common::int(i)?))
                .map_err(|e| match e {
                    Error::InvalidInput { .. } => missing(),
                    other => other,
                })
        })
        .expect("read fixtures");
    }

    #[test]
    fn malformed_arguments_return_errors() {
        // Given incomplete or invalid arguments, when decoded, then no index can panic.
        assert!(args::<f64, 2>(&[1.0]).is_err());
        assert!(get::<f64>(&[], 0).is_err());
        assert!(common::int(-1.0_f64).is_err());
        assert!(common::int(f64::NAN).is_err());
        assert!(common::tank::<f64>(&[]).is_err());
        assert!(common::loss_pipe::<f64>(&[]).is_err());
        assert!(common::network::<f64>(&[]).is_err());
        assert!(common::network(&[0.0_f64, 0.0, 1.0, 0.0, 0.0]).is_err());
        assert!(common::eps::<f64>(&[]).is_err());
        assert!(common::inp_text(0.0_f64).is_err());
        assert!(common::inp_text(9.0_f64).is_err());
        let empty = common::network(&[0.0_f64; 5]).expect("empty network");
        assert!(empty.pick(&[&[], &[]]).is_err());
        let bad_kind = common::network(&[2.0_f64, 0.0, 0.0, 0.0, 0.0])
            .expect("network with invalid result kind");
        assert!(bad_kind.pick(&[&[1.0], &[2.0]]).is_err());
    }
}
