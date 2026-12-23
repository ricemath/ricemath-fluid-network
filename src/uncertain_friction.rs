//! Exact derivatives of the friction factors and of the Darcy-Weisbach loss, in `f64`, for the
//! uncertain forms of the module `darcy` and `law_variants` (private).
//!
//! A friction factor `f(re, rel)` has regions that join at `re = 2000` and `re = 4000`. Each
//! region has its own formula; this module gives the value and the partial derivatives of each
//! region, and the functions that combine the sides that are near the nominal point.

use crate::float::Float;
use crate::uncertain::{
    Output, Propagated, Spec, UncertainError, at, combine, corr_f64, pair, put, specs, variance,
};

const LN10: f64 = core::f64::consts::LN_10;
const KNOTS: [f64; 2] = [2000.0, 4000.0];

/// A friction factor with its derivatives by `re` and by `rel`.
#[derive(Clone, Copy)]
pub(crate) struct Fd {
    f: f64,
    re: f64,
    rel: f64,
    rere: f64,
    rerel: f64,
}

impl Fd {
    fn finite(self) -> Option<Self> {
        let all = [self.f, self.re, self.rel, self.rere, self.rerel];
        all.iter().all(|v| v.is_finite()).then_some(self)
    }
}

fn laminar(re: f64) -> Fd {
    Fd {
        f: 64.0 / re,
        re: -64.0 / (re * re),
        rel: 0.0,
        rere: 128.0 / (re * re * re),
        rerel: 0.0,
    }
}

fn swamee(re: f64, rel: f64) -> Fd {
    let n1 = 2.583 * <f64 as Float>::powf(re, -1.9);
    let y = rel / 3.7 + 5.74 * <f64 as Float>::powf(re, -0.9);
    let lg10 = <f64 as Float>::ln(y) / LN10;
    let q = lg10 * lg10 * lg10 * y * LN10;
    let qy = 3.0 * lg10 * lg10 + lg10 * lg10 * lg10 * LN10;
    let (y_re, y_rel) = (-2.0 * n1, 1.0 / 3.7);
    let n1_re = -1.9 * n1 / re;
    Fd {
        f: 0.25 / (lg10 * lg10),
        re: n1 / q,
        rel: -0.5 * y_rel / q,
        rere: n1_re / q - n1 * qy * y_re / (q * q),
        rerel: -n1 * qy * y_rel / (q * q),
    }
}

fn hermite(re: f64, rel: f64) -> Fd {
    let t = swamee(4000.0, rel);
    let (f0, m0, f1, m1) = (0.032, -0.032, t.f, t.re * 2000.0);
    let x = (re - 2000.0) / 2000.0;
    let (x2, x3) = (x * x, x * x * x);
    let m1_rel = t.rerel * 2000.0;
    Fd {
        f: (2.0 * x3 - 3.0 * x2 + 1.0) * f0
            + (x3 - 2.0 * x2 + x) * m0
            + (3.0 * x2 - 2.0 * x3) * f1
            + (x3 - x2) * m1,
        re: ((6.0 * x2 - 6.0 * x) * f0
            + (3.0 * x2 - 4.0 * x + 1.0) * m0
            + (6.0 * x - 6.0 * x2) * f1
            + (3.0 * x2 - 2.0 * x) * m1)
            / 2000.0,
        rel: (3.0 * x2 - 2.0 * x3) * t.rel + (x3 - x2) * m1_rel,
        rere: ((12.0 * x - 6.0) * f0
            + (6.0 * x - 4.0) * m0
            + (6.0 - 12.0 * x) * f1
            + (6.0 * x - 2.0) * m1)
            / 4.0e6,
        rerel: ((6.0 * x - 6.0 * x2) * t.rel + (3.0 * x2 - 2.0 * x) * m1_rel) / 2000.0,
    }
}

/// The Colebrook-White factor: the implicit derivative of `y + a ln(rel/3.7 + 2.51 y / re) = 0`
/// with `f = 1 / y^2`. The root is found again here, in `f64`.
fn cole(re: f64, rel: f64) -> Option<Fd> {
    let (a, c, k) = (2.0 / LN10, 2.51, 1.0 / 3.7);
    let mut y = 1.0 / <f64 as Float>::sqrt(swamee(re, rel).f);
    for _ in 0..80 {
        let w = rel * k + c * y / re;
        if w.partial_cmp(&0.0) != Some(core::cmp::Ordering::Greater) {
            return None;
        }
        let step = (y + a * <f64 as Float>::ln(w)) / (1.0 + a * c / (re * w));
        y -= step;
        if step.abs() <= 1e-15 * y.abs() {
            break;
        }
    }
    let z = rel * k + c * y / re;
    if !(z > 0.0 && y > 0.0) {
        return None;
    }
    let (re2, re3, re4) = (re * re, re * re * re, re * re * re * re);
    let (gy, gre, gk) = (1.0 + a * c / (re * z), -a * c * y / (re2 * z), a * k / z);
    let (y_re, y_k) = (-gre / gy, -gk / gy);
    let gy_y = -a * c * c / (re2 * z * z);
    let gy_re = -a * c / (re2 * z) + a * c * c * y / (re3 * z * z);
    let gy_k = -a * c * k / (re * z * z);
    let gre_y = -a * c / (re2 * z) + a * c * c * y / (re3 * z * z);
    let gre_re = 2.0 * a * c * y / (re3 * z) - a * c * c * y * y / (re4 * z * z);
    let gre_k = a * c * y * k / (re2 * z * z);
    let (dgre_re, dgy_re) = (gre_re + gre_y * y_re, gy_re + gy_y * y_re);
    let (dgre_k, dgy_k) = (gre_k + gre_y * y_k, gy_k + gy_y * y_k);
    let y_rere = -(dgre_re * gy - gre * dgy_re) / (gy * gy);
    let y_rek = -(dgre_k * gy - gre * dgy_k) / (gy * gy);
    let (y2, y3, y4) = (y * y, y * y * y, y * y * y * y);
    Fd {
        f: 1.0 / y2,
        re: -2.0 * y_re / y3,
        rel: -2.0 * y_k / y3,
        rere: 6.0 * y_re * y_re / y4 - 2.0 * y_rere / y3,
        rerel: 6.0 * y_k * y_re / y4 - 2.0 * y_rek / y3,
    }
    .finite()
}

/// The secant transition of `darcy_weisbach_loss_cw` between 2000 and 4000.
fn secant(re: f64, rel: f64) -> Option<Fd> {
    let t = cole(4000.0, rel)?;
    let s = (t.f - 0.032) / 2000.0;
    Fd {
        f: 0.032 + s * (re - 2000.0),
        re: s,
        rel: t.rel * (re - 2000.0) / 2000.0,
        rere: 0.0,
        rerel: t.rel / 2000.0,
    }
    .finite()
}

/// The region `kind` (0 laminar, 1 transition, 2 turbulent) of the scheme at `re`.
fn side(cw: bool, kind: usize, re: f64, rel: f64) -> Option<Fd> {
    match (kind, cw) {
        (0, _) => laminar(re).finite(),
        (1, false) => hermite(re, rel).finite(),
        (1, true) => secant(re, rel),
        (_, false) => swamee(re, rel).finite(),
        (_, true) => cole(re, rel),
    }
}

/// The sides near the nominal Reynolds number: the nominal side first, then the sides across
/// the seams that are within the window `[lo, hi]`; and the largest steps of the value of
/// `f` and of `2 f + re f'` across those seams.
struct Sides {
    fds: [Fd; 3],
    n: usize,
    df: f64,
    dg: f64,
}

fn sides(cw: bool, re: f64, rel: f64, lo: f64, hi: f64) -> Option<Sides> {
    let kind = if re <= KNOTS[0] {
        0
    } else if re >= KNOTS[1] {
        2
    } else {
        1
    };
    let first = side(cw, kind, re, rel)?;
    let mut out = Sides {
        fds: [first; 3],
        n: 1,
        df: 0.0,
        dg: 0.0,
    };
    let mut present = [false; 3];
    for (i, seam) in KNOTS.iter().enumerate() {
        if lo <= *seam && *seam <= hi {
            let (a, b) = (side(cw, i, *seam, rel)?, side(cw, i + 1, *seam, rel)?);
            out.df = out.df.max((a.f - b.f).abs());
            out.dg = out
                .dg
                .max(((2.0 * a.f + seam * a.re) - (2.0 * b.f + seam * b.re)).abs());
            put(&mut present, i, true);
            put(&mut present, i + 1, true);
        }
    }
    for k in 0..3 {
        if k != kind && at(&present, k) {
            let fd = side(cw, k, re, rel)?;
            put(&mut out.fds, out.n, fd);
            out.n += 1;
        }
    }
    Some(out)
}

fn unavailable<T: Float, const N: usize>(input: &'static str) -> Output<Propagated<T, N>> {
    Output::Unavailable {
        reason: "the slope of a neighbouring side is not finite at this point",
        input,
    }
}

/// The friction factor of the scheme `cw` (`false`: Swamee-Jain with the Hermite transition).
pub(crate) fn friction<T: Float>(
    plain: T,
    x: [T; 2],
    sd: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
    cw: bool,
    full: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let s = specs(["re", "rel_roughness"], &x, &sd, [0.0, 0.0])?;
    let r = corr_f64(corr)?;
    let (re, rel, ure) = (at(&s, 0).x, at(&s, 1).x, at(&s, 0).u);
    let Some(sd) = sides(cw, re, rel, re - 2.0 * ure, re + 2.0 * ure) else {
        return crate::uncertain::single(unavailable("re"));
    };
    let mut g = [[0.0; 2]; 3];
    for (o, fd) in g.iter_mut().zip(sd.fds.iter()) {
        *o = [fd.re, fd.rel];
    }
    crate::uncertain::single(combine(
        plain,
        &s,
        &r,
        g.get(..sd.n).unwrap_or(&[]),
        sd.df,
        "re",
        full,
    ))
}

/// The Reynolds number `4 |q| / (pi d nu)`.
pub(crate) fn reynolds<T: Float>(
    plain: T,
    x: [T; 3],
    sd: [T; 3],
    corr: Option<&[[T; 3]; 3]>,
    full: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let s = specs(
        ["q", "diameter", "viscosity"],
        &x,
        &sd,
        [f64::NEG_INFINITY, 0.0, 0.0],
    )?;
    let r = corr_f64(corr)?;
    let (q, d, nu) = (at(&s, 0).x, at(&s, 1).x, at(&s, 2).x);
    let re = plain.to_f64();
    let c4 = 4.0 / (core::f64::consts::PI * d * nu);
    let uq = at(&s, 0).u;
    let sg = if q > 0.0 {
        1.0
    } else if q < 0.0 {
        -1.0
    } else if uq > 0.0 {
        1.0
    } else {
        f64::NAN
    };
    let g = [sg * c4, -re / d, -re / nu];
    let mirror = [-g[0], g[1], g[2]];
    let sides = if uq > 0.0 && q.abs() <= 2.0 * uq {
        [g, mirror]
    } else {
        [g, g]
    };
    let n = if uq > 0.0 && q.abs() <= 2.0 * uq {
        2
    } else {
        1
    };
    crate::uncertain::single(combine(
        plain,
        &s,
        &r,
        sides.get(..n).unwrap_or(&[]),
        0.0,
        "q",
        full,
    ))
}

const LOSS_NAMES: [&str; 5] = ["q", "length", "diameter", "roughness", "viscosity"];

/// The inputs of the zero-flow case of `loss`.
struct Zero<'a, T: Float> {
    plain: [T; 2],
    s: &'a [Spec; 5],
    r: &'a [[f64; 5]; 5],
    near_knot: bool,
    dims: [f64; 3],
    full: bool,
}

/// The result of `loss` at `q` = 0, where the loss follows the linear law.
fn zero_flow<T: Float>(z: &Zero<'_, T>) -> Result<[Output<Propagated<T, 5>>; 2], UncertainError> {
    if z.near_knot {
        let u = unavailable("q");
        return pair(u, u);
    }
    let [len, d, nu] = z.dims;
    let g0 = z.plain[1].to_f64();
    let hg = [g0, 0.0, 0.0, 0.0, 0.0];
    let gg = [0.0, g0 / len, -4.0 * g0 / d, 0.0, g0 / nu];
    let a = combine(z.plain[0], z.s, z.r, &[hg], 0.0, "q", z.full);
    let b = combine(z.plain[1], z.s, z.r, &[gg], 0.0, "q", z.full);
    pair(a, b)
}

/// The state of a pipe at the nominal point, for `gradients`.
struct Pipe {
    q: f64,
    aq: f64,
    sg: f64,
    len: f64,
    d: f64,
    re: f64,
    w: f64,
    dre: [f64; 5],
    dk: [f64; 5],
}

type Grads = [[f64; 5]; 3];

/// The gradients of the loss and of its slope, for each side of the seams.
fn gradients(fds: &[Fd; 3], p: &Pipe) -> (Grads, Grads) {
    let Pipe {
        q,
        aq,
        sg,
        len,
        d,
        re,
        w,
        dre: dre_x,
        dk: dk_x,
    } = *p;
    let mut hg = [[0.0; 5]; 3];
    let mut gg = [[0.0; 5]; 3];
    for ((ho, go), fd) in hg.iter_mut().zip(gg.iter_mut()).zip(fds.iter()) {
        let fx: [f64; 5] = core::array::from_fn(|i| fd.re * at(&dre_x, i) + fd.rel * at(&dk_x, i));
        let big = 2.0 * fd.f + re * fd.re;
        let h = w * sg * fd.f * q * q;
        let h1 = w * aq * big;
        *ho = core::array::from_fn(|i| match i {
            0 => h1,
            1 => h / len,
            2 => -5.0 * h / d + w * sg * q * q * at(&fx, 2),
            _ => w * sg * q * q * at(&fx, i),
        });
        *go = core::array::from_fn(|i| match i {
            0 => w * sg * big + w * aq * at(&dre_x, 0) * (3.0 * fd.re + re * fd.rere),
            1 => h1 / len,
            _ => {
                let dg = 2.0 * at(&fx, i)
                    + at(&dre_x, i) * fd.re
                    + re * (fd.rere * at(&dre_x, i) + fd.rerel * at(&dk_x, i));
                w * aq * dg - if i == 2 { 5.0 * h1 / d } else { 0.0 }
            }
        });
    }
    (hg, gg)
}

/// The Darcy-Weisbach loss `[h, dh/dq]` of a pipe, for the scheme `cw`.
pub(crate) fn loss<T: Float>(
    plain: [T; 2],
    x: [T; 5],
    sd: [T; 5],
    corr: Option<&[[T; 5]; 5]>,
    cw: bool,
    gravity: f64,
    full: bool,
) -> Result<[Output<Propagated<T, 5>>; 2], UncertainError> {
    let lo = [f64::NEG_INFINITY, 0.0, 0.0, 0.0, 0.0];
    let s = specs(LOSS_NAMES, &x, &sd, lo)?;
    let r = corr_f64(corr)?;
    let (q, len, d, eps, nu) = (
        at(&s, 0).x,
        at(&s, 1).x,
        at(&s, 2).x,
        at(&s, 3).x,
        at(&s, 4).x,
    );
    let [ph, pg] = plain;
    let c4 = 4.0 / (core::f64::consts::PI * d * nu);
    let (aq, re, rel) = (q.abs(), c4 * q.abs(), eps / d);
    let sg = if q > 0.0 {
        1.0
    } else if q < 0.0 {
        -1.0
    } else {
        0.0
    };
    let dre_x = [sg * c4, 0.0, -re / d, 0.0, -re / nu];
    let dk_x = [0.0, 0.0, -rel / d, 1.0 / d, 0.0];
    let ure = <f64 as Float>::sqrt(variance(&dre_x, &s, &r));
    let (uq, w) = (
        at(&s, 0).u,
        8.0 / (gravity * core::f64::consts::PI * core::f64::consts::PI) * len
            / <f64 as Float>::powf(d, 5.0),
    );
    let lo_re = (re - 2.0 * ure).max(0.0);
    let hi_re = re + 2.0 * ure;
    if q == 0.0 {
        let z = Zero {
            plain,
            s: &s,
            r: &r,
            near_knot: uq > 0.0 && hi_re >= KNOTS[0],
            dims: [len, d, nu],
            full,
        };
        return zero_flow(&z);
    }
    let Some(sd) = sides(cw, re, rel, lo_re, hi_re) else {
        let u = unavailable("q");
        return pair(u, u);
    };
    let pipe = Pipe {
        q,
        aq,
        sg,
        len,
        d,
        re,
        w,
        dre: dre_x,
        dk: dk_x,
    };
    let (hg, gg) = gradients(&sd.fds, &pipe);
    let n = sd.n;
    let a = combine(
        ph,
        &s,
        &r,
        hg.get(..n).unwrap_or(&[]),
        w * q * q * sd.df,
        "q",
        full,
    );
    let b = combine(
        pg,
        &s,
        &r,
        gg.get(..n).unwrap_or(&[]),
        w * aq * sd.dg,
        "q",
        full,
    );
    pair(a, b)
}

/// The derivatives `[d/dre, d/drel]` of the Churchill factor `f` (the plain value).
pub(crate) fn churchill_grad(f: f64, re: f64, rel: f64) -> [f64; 2] {
    let w = <f64 as Float>::powf(7.0 / re, 0.9) + 0.27 * rel;
    let w_x = [-0.9 * <f64 as Float>::powf(7.0 / re, 0.9) / re, 0.27];
    let ll = -<f64 as Float>::ln(w);
    let sgn = if ll < 0.0 { -1.0 } else { 1.0 };
    let a = 2.457 * ll.abs();
    let b = 37530.0 / re;
    let b_x = [-b / re, 0.0];
    let p = <f64 as Float>::powf(a, 16.0) + <f64 as Float>::powf(b, 16.0);
    let u = 12.0 * <f64 as Float>::ln(8.0 / re);
    let v = -1.5 * <f64 as Float>::ln(p);
    let wu = 1.0 / (1.0 + <f64 as Float>::exp(v - u));
    core::array::from_fn(|i| {
        let a_x = 2.457 * sgn * (-at(&w_x, i) / w);
        let p_x = 16.0
            * (<f64 as Float>::powf(a, 15.0) * a_x + <f64 as Float>::powf(b, 15.0) * at(&b_x, i))
            / p;
        let u_x = if i == 0 { -12.0 / re } else { 0.0 };
        f / 12.0 * (wu * u_x - (1.0 - wu) * 1.5 * p_x)
    })
}

/// The derivatives `[d/dre, d/drel]` of the Haaland factor.
pub(crate) fn haaland_grad(re: f64, rel: f64) -> [f64; 2] {
    let r = rel / 3.7;
    let zz = <f64 as Float>::powf(r, 1.11) + 6.9 / re;
    let t = -1.8 * <f64 as Float>::ln(zz) / LN10;
    let z_rel = if r > 0.0 {
        1.11 * <f64 as Float>::powf(r, 0.11) / 3.7
    } else {
        0.0
    };
    [-6.9 / (re * re), z_rel].map(|z| -2.0 / (t * t * t) * (-1.8 * z / (zz * LN10)))
}

/// One explicit factor with a gradient `[d/dre, d/drel]`; there is no seam.
pub(crate) fn explicit<T: Float>(
    plain: T,
    x: [T; 2],
    sd: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
    haaland: bool,
    full: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let s = specs(["re", "rel_roughness"], &x, &sd, [0.0, 0.0])?;
    let r = corr_f64(corr)?;
    let (re, rel) = (at(&s, 0).x, at(&s, 1).x);
    let g = if haaland {
        haaland_grad(re, rel)
    } else {
        churchill_grad(plain.to_f64(), re, rel)
    };
    let mut out = crate::uncertain::single(combine(plain, &s, &r, &[g], 0.0, "re", full))?;
    upper_limit(&mut out.warning, &s, 1, 1.0);
    Ok(out)
}

/// Adds the `near_limit` warning when input `i` plus 2 standard deviations passes `hi`.
pub(crate) fn upper_limit(
    warning: &mut Option<crate::uncertain::Warning>,
    s: &[Spec],
    i: usize,
    hi: f64,
) {
    let sp = at(s, i);
    if warning.is_none() && sp.u > 0.0 && sp.x + 2.0 * sp.u > hi {
        *warning = Some(crate::uncertain::Warning::NearLimit { input: sp.name });
    }
}

/// The Colebrook-White factor and its slope `[f, df/dre]`.
pub(crate) fn colebrook<T: Float>(
    plain: [T; 2],
    x: [T; 2],
    sd: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
    full: bool,
) -> Result<[Output<Propagated<T, 2>>; 2], UncertainError> {
    let s = specs(["re", "rel_roughness"], &x, &sd, [4000.0, 0.0])?;
    let r = corr_f64(corr)?;
    let (re, rel) = (at(&s, 0).x, at(&s, 1).x);
    let Some(fd) = cole(re, rel) else {
        let u = unavailable("re");
        return pair(u, u);
    };
    let [pf, ps] = plain;
    let mut a = combine(pf, &s, &r, &[[fd.re, fd.rel]], 0.0, "re", full);
    let mut b = combine(ps, &s, &r, &[[fd.rere, fd.rerel]], 0.0, "re", full);
    for o in [&mut a, &mut b] {
        if let Output::Available(p) = o {
            upper_limit(&mut p.warning, &s, 1, 1.0);
        }
    }
    pair(a, b)
}
