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
        pump_curve_three_points([[q0, h0], [q1, h1], [q2, h2]]).and_then(|v| get(&v, common::int(i)?))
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
