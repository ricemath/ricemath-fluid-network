//! Numbers with an uncertainty: the types and the shared core of the `_u` and `_propagate`
//! functions.
//!
//! A caller who wants no uncertainty never uses this module: the plain functions do not change.
//! `Measured<T>` holds one measured number (value, standard deviation). A `_u` function takes
//! one `Measured` for each real input, in the order of the plain function. A `_propagate`
//! function takes arrays of values and standard deviations and an optional correlation matrix,
//! and gives the full gradient too.
//!
//! The output variance is the sum over `i` and `j` of `g[i] g[j] u[i] u[j] r[i][j]`. The value of
//! an uncertain result has the bits of the plain result. The derivatives are exact. The
//! `f32` forms calculate the uncertainty in `f64` and round once at the end.

use core::fmt;

use crate::error::Error;
use crate::float::Float;

/// One measured number: a value and its standard deviation (same unit as the value).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measured<T> {
    /// The nominal value.
    pub value: T,
    /// The standard deviation: finite and not negative. 0 means an exact input.
    pub std_dev: T,
}

impl<T: Float> Measured<T> {
    /// Makes a measured number. The `std_dev` must be finite and not negative.
    ///
    /// # Usage
    ///
    /// Pass the value and its standard deviation, in the unit of the value.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_network::uncertain::Measured;
    /// let m = Measured::new(2.0_f64, 0.1).unwrap();
    /// assert_eq!(m.std_dev, 0.1);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Measured::exact`]: an input with no uncertainty.
    ///
    /// # Errors
    ///
    /// [`UncertainError::InvalidStdDev`] when `std_dev` is negative, infinite or NaN;
    /// [`UncertainError::Plain`] when `value` is not finite.
    /// # References
    /// - No outside source: defined or derived in the method section.
    /// - Method: `docs/methods/uncertain.md#measurednew`
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if !value.is_finite() {
            return Err(UncertainError::Plain(Error::InvalidInput {
                name: "value",
                reason: "must be finite",
            }));
        }
        if !std_dev.is_finite() || std_dev < T::ZERO {
            return Err(UncertainError::InvalidStdDev { name: "value" });
        }
        Ok(Self { value, std_dev })
    }

    /// Makes an exact number (`std_dev` 0).
    ///
    /// # Usage
    ///
    /// Use it for an input that has no uncertainty.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_network::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).std_dev, 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Measured::new`]: an input with an uncertainty.
    /// # References
    /// - No outside source: defined or derived in the method section.
    /// - Method: `docs/methods/uncertain.md#measuredexact`
    #[must_use]
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }
}

/// A warning that comes with a full result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Warning {
    /// The nominal value, plus or minus 2 standard deviations, leaves the range of the input
    /// (or reaches a seam of the formula). `input` names the input.
    NearLimit {
        /// The name of the input, as in the plain signature.
        input: &'static str,
    },
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NearLimit { input } => write!(f, "near_limit: {input}"),
        }
    }
}

/// A value with its standard deviation and an optional warning.
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub struct Uncertain<T> {
    /// The value, with the bits of the plain result.
    pub value: T,
    /// The standard deviation of the value.
    pub std_dev: T,
    /// The warning, when the point is near a limit or a corner.
    pub warning: Option<Warning>,
}

impl<T: Float> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = &self.warning {
            write!(f, " (warning: {w})")?;
        }
        Ok(())
    }
}

/// The result of a `_propagate` function for one output: the value, the standard deviation, the
/// full gradient (one partial derivative for each input, also for an exact input) and the
/// warning.
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub struct Propagated<T, const N: usize> {
    /// The value, with the bits of the plain result.
    pub value: T,
    /// The standard deviation of the value.
    pub std_dev: T,
    /// The partial derivatives of the value by each input.
    pub gradient: [T; N],
    /// The warning, when the point is near a limit or a corner.
    pub warning: Option<Warning>,
}

/// One output of a function with more outputs: available, or unavailable with a reason.
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub enum Output<R> {
    /// The output and its uncertainty.
    Available(R),
    /// The output has no correct standard deviation here.
    Unavailable {
        /// Why.
        reason: &'static str,
        /// The input that causes it.
        input: &'static str,
    },
}

impl<R> Output<R> {
    /// The result when it is available.
    ///
    /// # Usage
    ///
    /// Gives `None` for an unavailable output.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_network::uncertain::Output;
    /// let o: Output<f64> = Output::Available(1.0);
    /// assert_eq!(o.available(), Some(1.0));
    /// ```
    ///
    /// # See also
    ///
    /// - [`Output::is_available`]: the test only.
    /// # References
    /// - No outside source: defined or derived in the method section.
    /// - Method: `docs/methods/uncertain.md#outputavailable`
    #[must_use]
    pub fn available(self) -> Option<R> {
        match self {
            Self::Available(r) => Some(r),
            Self::Unavailable { .. } => None,
        }
    }

    /// True when the output is available.
    ///
    /// # Usage
    ///
    /// Use it before you read the result.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_network::uncertain::Output;
    /// let o: Output<f64> = Output::Available(1.0);
    /// assert!(o.is_available());
    /// ```
    ///
    /// # See also
    ///
    /// - [`Output::available`]: the result.
    /// # References
    /// - No outside source: defined or derived in the method section.
    /// - Method: `docs/methods/uncertain.md#outputis_available`
    #[must_use]
    pub fn is_available(&self) -> bool {
        matches!(self, Self::Available(_))
    }
}

impl<T: Float, const N: usize> Output<Propagated<T, N>> {
    /// Drops the gradient.
    ///
    /// # Usage
    ///
    /// Turns a propagated output into an uncertain output.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_network::emitter_flow_propagate;
    /// let [q, _] = emitter_flow_propagate([0.001_f64, 0.5, 25.0], [0.0, 0.0, 1.0], None).unwrap();
    /// assert!(q.into_uncertain().is_available());
    /// ```
    ///
    /// # See also
    ///
    /// - [`Output::available`]: the result.
    /// # References
    /// - No outside source: defined or derived in the method section.
    /// - Method: `docs/methods/uncertain.md#outputinto_uncertain`
    pub fn into_uncertain(self) -> Output<Uncertain<T>> {
        match self {
            Self::Available(p) => Output::Available(Uncertain {
                value: p.value,
                std_dev: p.std_dev,
                warning: p.warning,
            }),
            Self::Unavailable { reason, input } => Output::Unavailable { reason, input },
        }
    }
}

/// Why an uncertain call gave no result. A plain error is not changed: it is in `Plain`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum UncertainError {
    /// The plain function refused the nominal values.
    Plain(Error),
    /// A `std_dev` is negative, infinite or NaN.
    InvalidStdDev {
        /// The input of the `std_dev`.
        name: &'static str,
    },
    /// The correlation matrix is not symmetric, has a diagonal other than 1, or is not
    /// positive semidefinite.
    InvalidCorrelation {
        /// What is wrong.
        reason: &'static str,
    },
    /// No output is available.
    NoOutput {
        /// Why.
        reason: &'static str,
    },
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Plain(e) => write!(f, "{e}"),
            Self::InvalidStdDev { name } => {
                write!(
                    f,
                    "invalid std_dev of {name}: must be finite and not negative"
                )
            }
            Self::InvalidCorrelation { reason } => write!(f, "invalid correlation: {reason}"),
            Self::NoOutput { reason } => write!(f, "no output available: {reason}"),
        }
    }
}

impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}

/// One input in `f64`: name, value, standard deviation and the lower limit of its range.
#[derive(Clone, Copy, Default)]
pub(crate) struct Spec {
    pub name: &'static str,
    pub x: f64,
    pub u: f64,
    pub lo: f64,
}

/// The element `i` of a slice, or the default when `i` is out of range (it never is).
pub(crate) fn at<V: Copy + Default>(a: &[V], i: usize) -> V {
    a.get(i).copied().unwrap_or_default()
}

/// Sets the element `i` of a slice; nothing happens when `i` is out of range (it never is).
pub(crate) fn put<V>(a: &mut [V], i: usize, v: V) {
    if let Some(e) = a.get_mut(i) {
        *e = v;
    }
}

/// The entry `(i, j)` of a matrix.
pub(crate) fn at2<const N: usize>(m: &[[f64; N]; N], i: usize, j: usize) -> f64 {
    m.get(i).map_or(0.0, |row| at(row, j))
}

pub(crate) const NO_LIMIT: f64 = f64::NEG_INFINITY;

/// The product, with 0 when a factor is 0 (the limit of a vanishing factor times a growing one).
pub(crate) fn mul(a: f64, b: f64) -> f64 {
    if a == 0.0 || b == 0.0 { 0.0 } else { a * b }
}

pub(crate) fn specs<T: Float, const N: usize>(
    names: [&'static str; N],
    x: &[T; N],
    sd: &[T; N],
    lo: [f64; N],
) -> Result<[Spec; N], UncertainError> {
    let mut out = [Spec::default(); N];
    let all = out.iter_mut().zip(names).zip(x).zip(sd).zip(lo);
    for ((((o, name), xv), sv), l) in all {
        if !sv.is_finite() || *sv < T::ZERO {
            return Err(UncertainError::InvalidStdDev { name });
        }
        *o = Spec {
            name,
            x: xv.to_f64(),
            u: sv.to_f64(),
            lo: l,
        };
    }
    Ok(out)
}

/// Checks a correlation matrix and gives it in `f64`.
pub(crate) fn corr_f64<T: Float, const N: usize>(
    corr: Option<&[[T; N]; N]>,
) -> Result<[[f64; N]; N], UncertainError> {
    let mut r = [[0.0_f64; N]; N];
    let Some(m) = corr else {
        for (i, row) in r.iter_mut().enumerate() {
            put(row, i, 1.0);
        }
        return Ok(r);
    };
    for (rrow, mrow) in r.iter_mut().zip(m) {
        for (e, v) in rrow.iter_mut().zip(mrow) {
            *e = v.to_f64();
            if !e.is_finite() {
                return Err(UncertainError::InvalidCorrelation {
                    reason: "an entry is not finite",
                });
            }
        }
    }
    for i in 0..N {
        if (at2(&r, i, i) - 1.0).abs() > 0.0 {
            return Err(UncertainError::InvalidCorrelation {
                reason: "the diagonal is not 1",
            });
        }
        for j in 0..i {
            if (at2(&r, i, j) - at2(&r, j, i)).abs() > 0.0 {
                return Err(UncertainError::InvalidCorrelation {
                    reason: "the matrix is not symmetric",
                });
            }
        }
    }
    // Cholesky with a tolerance: a pivot below -1e-12 is not positive semidefinite.
    let mut l = [[0.0_f64; N]; N];
    for j in 0..N {
        let mut d = at2(&r, j, j);
        for k in 0..j {
            d -= at2(&l, j, k) * at2(&l, j, k);
        }
        if d < -1e-12 {
            return Err(UncertainError::InvalidCorrelation {
                reason: "the matrix is not positive semidefinite",
            });
        }
        let piv = if d > 1e-12 {
            <f64 as Float>::sqrt(d)
        } else {
            0.0
        };
        if let Some(e) = l.get_mut(j).and_then(|row| row.get_mut(j)) {
            *e = piv;
        }
        for i in (j + 1)..N {
            let mut s = at2(&r, i, j);
            for k in 0..j {
                s -= at2(&l, i, k) * at2(&l, j, k);
            }
            if piv > 0.0 {
                if let Some(e) = l.get_mut(i).and_then(|row| row.get_mut(j)) {
                    *e = s / piv;
                }
            } else if s.abs() > 1e-9 {
                return Err(UncertainError::InvalidCorrelation {
                    reason: "the matrix is not positive semidefinite",
                });
            }
        }
    }
    Ok(r)
}

pub(crate) fn variance<const N: usize>(g: &[f64; N], s: &[Spec; N], r: &[[f64; N]; N]) -> f64 {
    let mut v = 0.0;
    for (i, (gi, si)) in g.iter().zip(s).enumerate() {
        for (j, (gj, sj)) in g.iter().zip(s).enumerate() {
            if si.u > 0.0 && sj.u > 0.0 {
                v += gi * gj * si.u * sj.u * at2(r, i, j);
            }
        }
    }
    if v > 0.0 { v } else { 0.0 }
}

/// Combines the gradients of the sides near the point into one result.
///
/// `sides[0]` is the side of the nominal point. `step` is the largest step of this output across
/// the seams that are near. A corner (step at most 0.01 u) gives `u + step` and the gradient of
/// the side with the largest `u`, scaled by `(u + step) / u`; a jump makes the output
/// unavailable. `full` also refuses a derivative that is not finite for an exact input.
pub(crate) fn combine<T: Float, const N: usize>(
    value: T,
    s: &[Spec; N],
    r: &[[f64; N]; N],
    sides: &[[f64; N]],
    step: f64,
    seam: &'static str,
    full: bool,
) -> Output<Propagated<T, N>> {
    for g in sides {
        for (gi, si) in g.iter().zip(s) {
            if (full || si.u > 0.0) && !gi.is_finite() {
                return Output::Unavailable {
                    reason: "the slope is not finite here",
                    input: si.name,
                };
            }
        }
    }
    let mut best = 0;
    let mut u = 0.0_f64;
    for (k, g) in sides.iter().enumerate() {
        let sd = <f64 as Float>::sqrt(variance(g, s, r));
        if sd > u {
            u = sd;
            best = k;
        }
    }
    let mut warning = None;
    for sp in s {
        if sp.u > 0.0 && (sp.x - 2.0 * sp.u < sp.lo) {
            warning = Some(Warning::NearLimit { input: sp.name });
            break;
        }
    }
    let mut std = u;
    let mut grad = sides.get(best).copied().unwrap_or([0.0; N]);
    if s.iter().any(|sp| sp.u > 0.0) && sides.len() > 1 {
        if step > 0.01 * u || step.is_nan() {
            return Output::Unavailable {
                reason: "the output jumps within 2 standard deviations",
                input: seam,
            };
        }
        std = u + step;
        if u > 0.0 {
            for g in &mut grad {
                *g *= std / u;
            }
        }
        if warning.is_none() {
            warning = Some(Warning::NearLimit { input: seam });
        }
    }
    let mut gradient = [T::ZERO; N];
    for (o, g) in gradient.iter_mut().zip(grad.iter()) {
        *o = if g.is_finite() {
            T::from_f64(*g)
        } else {
            T::ZERO
        };
    }
    Output::Available(Propagated {
        value,
        std_dev: T::from_f64(std),
        gradient,
        warning,
    })
}

/// A function of two outputs gives an error when no output is available.
pub(crate) fn pair<R>(a: Output<R>, b: Output<R>) -> Result<[Output<R>; 2], UncertainError> {
    if !a.is_available() && !b.is_available() {
        return Err(UncertainError::NoOutput {
            reason: "no output has a correct standard deviation here",
        });
    }
    Ok([a, b])
}

/// A function of one output gives an error when it is not available.
pub(crate) fn single<R>(a: Output<R>) -> Result<R, UncertainError> {
    match a {
        Output::Available(r) => Ok(r),
        Output::Unavailable { reason, .. } => Err(UncertainError::NoOutput { reason }),
    }
}

/// Drops the gradients of a pair.
pub(crate) fn pair_u<T: Float, const N: usize>(
    p: [Output<Propagated<T, N>>; 2],
) -> [Output<Uncertain<T>>; 2] {
    let [a, b] = p;
    [a.into_uncertain(), b.into_uncertain()]
}

/// The inputs of a power law: values, standard deviations, correlation, names, lower limits and
/// exponents (input 0 is the flow `q`).
pub(crate) struct Law<'a, T, const N: usize> {
    pub x: &'a [T; N],
    pub sd: &'a [T; N],
    pub corr: Option<&'a [[T; N]; N]>,
    pub names: [&'static str; N],
    pub lo: [f64; N],
    pub exps: [f64; N],
    pub full: bool,
}

/// The pair `[h, dh/dq]` of a power law `h = sign(q) k |q|^e0 x1^e1 ...` (input 0 is `q`).
pub(crate) fn power_pair<T: Float, const N: usize>(
    plain: [T; 2],
    law: &Law<'_, T, N>,
) -> Result<[Output<Propagated<T, N>>; 2], UncertainError> {
    let s = specs(law.names, law.x, law.sd, law.lo)?;
    let r = corr_f64(law.corr)?;
    let [ph, pg] = plain;
    let (h, g, q) = (ph.to_f64(), pg.to_f64(), at(&s, 0).x);
    let mut gh = [0.0; N];
    let mut gg = [0.0; N];
    for (i, (sp, e)) in s.iter().zip(law.exps).enumerate().skip(1) {
        put(&mut gh, i, h * e / sp.x);
        put(&mut gg, i, g * e / sp.x);
    }
    put(&mut gh, 0, g);
    let e0 = at(&law.exps, 0);
    put(
        &mut gg,
        0,
        if q == 0.0 {
            f64::NAN
        } else {
            (e0 - 1.0) * g / q
        },
    );
    let near = at(&s, 0).u > 0.0 && q.abs() <= 2.0 * at(&s, 0).u;
    let out_h = if near {
        let mut other = gh;
        for v in other.iter_mut().skip(1) {
            *v = -*v;
        }
        combine(ph, &s, &r, &[gh, other], 0.0, at(&law.names, 0), law.full)
    } else {
        combine(ph, &s, &r, &[gh], 0.0, at(&law.names, 0), law.full)
    };
    let out_g = if near {
        Output::Unavailable {
            reason: "the slope depends on the direction near q = 0",
            input: at(&law.names, 0),
        }
    } else {
        combine(pg, &s, &r, &[gg], 0.0, at(&law.names, 0), law.full)
    };
    pair(out_h, out_g)
}

/// One output that is a product of powers of the inputs.
pub(crate) fn power_single<T: Float, const N: usize>(
    plain: T,
    law: &Law<'_, T, N>,
) -> Result<Propagated<T, N>, UncertainError> {
    let s = specs(law.names, law.x, law.sd, law.lo)?;
    let r = corr_f64(law.corr)?;
    let v = plain.to_f64();
    let mut g = [0.0; N];
    for ((gi, e), sp) in g.iter_mut().zip(law.exps).zip(&s) {
        *gi = v * e / sp.x;
    }
    single(combine(
        plain,
        &s,
        &r,
        &[g],
        0.0,
        at(&law.names, 0),
        law.full,
    ))
}
