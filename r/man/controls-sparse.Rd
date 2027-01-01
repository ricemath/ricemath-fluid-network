\name{controls-sparse}
\alias{controls_apply_time}
\alias{controls_apply_pressure}
\alias{controls_apply_rules}
\alias{sparse_pcg_solve}
\title{Apply controls and solve sparse systems}
\description{Calls of the C control evaluator and sparse conjugate gradient solver. Inputs are kept unchanged.}
\usage{
controls_apply_time(elevations, fixed, simple, rules, time, links, previous = NULL)
controls_apply_pressure(elevations, fixed, simple, rules, heads, links)
controls_apply_rules(elevations, fixed, simple, rules, heads, time, links)
sparse_pcg_solve(row_ptr, col, val, b, x = numeric(length(b)),
                 tolerance = 1e-10, max_iterations = 100)
}
\arguments{
\item{elevations}{Junction elevations in m.}
\item{fixed}{Fixed heads in m.}
\item{simple, rules}{Flat C control records, using zero-based indices.}
\item{time, previous}{Current and previous times in s. NULL previous means the first step.}
\item{heads}{One head per junction, in m.}
\item{links}{Flat open (0 or 1), setting pairs.}
\item{row_ptr, col}{Zero-based CSR row pointers and column indices, nonnegative whole numbers.}
\item{val}{CSR matrix entries, both triangles of a symmetric positive definite matrix.}
\item{b}{Right-hand side.}
\item{x}{Initial guess, one value per right-hand-side entry.}
\item{tolerance}{Positive finite relative residual tolerance.}
\item{max_iterations}{Positive whole-number iteration limit.}
}
\value{Controls return a list with logical changed and numeric links. The sparse solver returns a list with solution x and iterations. Invalid native inputs signal ricemath_error. Invalid R argument shapes or fractional indices signal an R error.}
\details{Each call allocates its own native work storage. The flat encoding of controls is described in docs/expansion/x30-pumps-and-valves-in-the-solv.md in the source repository.}
