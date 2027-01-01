# Exact numbers in Rust

An exact number has no measurement in it: an integer, a fraction of integers in a
formula, a defined number, or a mathematical constant. Round it to the float type
one time only. This rule applies to new numbers; this task changes no existing
library number.

The owner rule has seven parts:

- a. Write a fraction as two integers and one division in the float type, such as
  `1.0 / 3.0`, never rounded decimal text such as `0.3333333333333333`.
- b. Combine exact factors before rounding: `(2/3) * (9/4)` becomes the single
  fraction `3/2`.
- c. Use the fewest roundings. For `1/q`, divide by the integer (`x / 3.0`);
  otherwise multiply by one constant.
- d. Use a product or `powi` for an integer exponent, `sqrt` for `1/2`, and `cbrt`
  for `1/3`. For another fixed `p/q`, use `pow` with the one constant.
- e. Take mathematical constants from `core::f64::consts` or `core::f32::consts`,
  or use one constant with 17 significant digits and its exact formula in a
  comment. A number defined by a standard has all its digits. This document
  supplies no standard's values or rules.
- f. Write powers of ten as `1eN` with nonnegative `N`. Divide for a negative
  power, such as `x / 1e7`.
- g. A measured, fitted or chosen number is not exact. Write it as its source
  prints it and mark it `cited` with the citation of its documentation.

## Marks and the check

Run `python3 -I tools/check_exact_numbers.py --self-test` for the in-memory cases,
and `python3 -I tools/check_exact_numbers.py` to check the scope. The tool uses
only the Python standard library. It resolves scope paths from the repository
root and fails if a listed path is not a file.

The lexer excludes comments (including nested block comments), strings, raw
strings and character literals, while preserving lifetimes. It stops before a
code line `#[cfg(test)]`. Integers, integer suffixes, base literals, tuple
indexes, ranges and method calls on integers are excluded. Decimal literals are
read as exact fractions, ignoring underscores and float suffixes. An integer
value or a fraction whose denominator is a power of two passes.

Other decimals require one of these Rust line comments. The mark must start the
comment after whitespace; `// note: cited: x` grants no permission.

| Mark | Permitted use |
| --- | --- |
| `// cited: <source>` | Measured, fitted or chosen values on this line, citing their documentation |
| `// cited-begin: <source>` through `// cited-end` | A block of those values |
| `// exact-ok: <reason>` | Only an algorithm tolerance or limit on this line, never a formula number |
| `// exact-ok-begin: <reason>` through `// exact-ok-end` | Only a table of mathematical constants; give the exact formula or generator |

A colon mark without source or reason fails even if there is no decimal on its
line. Single-line permission does not carry to the next line. End marks close
only their own kind of block. Marks inside quoted text or block comments have
no effect.

For an unmarked inexact literal, the diagnostic is
`<file>:<line>: literal <literal> is not exact; use a fraction or mark` and the
exit code is 1. A successful scope check prints `check_exact_numbers: ok`.
The self-test prints `check_exact_numbers self-test: ok`.

The automated check enforces the decimal-token and mark rules. Review must still
check algebraic simplification, operation choice, the provenance of a mark, and
whether its reason fits the permitted use. The check does not prove those facts.
The gate part `tools/gate.d/15-exact-numbers.sh` runs the self-test and then the
scope check before the gate's final `GATE GREEN`.

## Initial scope and deferred files

`tools/exact_scope.txt` contains 29 sorted paths. They are all tracked,
hand-written Rust source files that pass without source edits. Files in a
`generated` folder, or identified as tool-written by their first comment, stay
out. A task adding a source file with new functions must add its path to the
scope.

Of the 38 hand-written Rust source files scanned, the following 9 stay outside
scope. They contain 75 refused literals in total. Counts are token occurrences
before the unit-test cutoff, not counts of distinct values. Correction of these
files belongs to a later task.

| Source file | Refused literals |
| --- | ---: |
| `src/darcy.rs` | 15 |
| `src/headloss.rs` | 3 |
| `src/inp.rs` | 8 |
| `src/inp_sections.rs` | 3 |
| `src/law_variants.rs` | 9 |
| `src/model.rs` | 1 |
| `src/quality/uncertain_u.rs` | 2 |
| `src/uncertain.rs` | 4 |
| `src/uncertain_friction.rs` | 30 |
