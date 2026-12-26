**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-network/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-network/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-network/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-network/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-network/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-network/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-network/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-network/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-fluid-network/blob/main/cobol/README.md)

# Numbers with an uncertainty

Use this page when you know how far each input can be wrong and you want to know how far the result can be wrong.
If you only want a number, you do not need this page. The plain calls of the library give it.

## When to use it

Use a number with an uncertainty when an input comes from a measurement, for example a flow meter or a pipe
diameter. Give each measured input as a pair: its value and its `std_dev`. The call gives the result and its `std_dev`.

- `std_dev` is the standard deviation of an input: about two thirds of the true values lie within one `std_dev` of the value.
- `std_dev` has the unit of its input. For a temperature it is a temperature difference.
- A `std_dev` of 0 means that the input is exact. When all inputs are exact, the `std_dev` of the result is 0.
- A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`.

## Without uncertainty nothing changes

The plain call keeps its name, its arguments, its result type, its error messages and its speed. It has no new
argument. You install nothing more. A program that only uses plain calls does not load any code for uncertainty. The
value of an uncertain result has the same bits as the plain result.

## The most used function, in two forms

The function `hazen_williams_loss` takes the flow, the pipe length, the inner diameter and the roughness C. To change
the call, give one measured number for each input, in the same order. In Rust the function has the ending `_u`, and
each measured number is `Measured::new(value, std_dev)`. `Measured::exact(value)` is an input with no uncertainty. The Rust `Measured` is the type of the shared number crate, `ricemath-core`. All ricemath libraries share it, so a measured number of one library goes into a `_u` function of another with no conversion. Its fields are private: read them with `value()` and `std_dev()`.

Plain call:

<!-- code guide_plain -->
```rust
fn plain_call() -> Result<String, Error> {
    let [h, slope] = hazen_williams_loss(0.1_f64, 1000.0, 0.3, 130.0)?;
    Ok(format!(
        "head loss = {h:.3} m\nslope = {slope:.1} m per m^3/s"
    ))
}
```

<!-- output guide_plain -->
```text
head loss = 6.433 m
slope = 119.1 m per m^3/s
```

Uncertain call, with the same flow, length, diameter and C:

<!-- code guide_uncertain -->
```rust
fn uncertain_call() -> Result<String, UncertainError> {
    let [h, slope] = hazen_williams_loss_u(
        Measured::new(0.1_f64, 0.005)?, // flow and its std_dev
        Measured::exact(1000.0),
        Measured::new(0.3, 0.003)?, // diameter and its std_dev
        Measured::new(130.0, 5.0)?, // C and its std_dev
    )?;
    let Some(h) = h.available() else {
        return Ok(String::from("head loss is unavailable"));
    };
    let mut lines = vec![format!("head loss = {:.3} +/- {:.3} m", h.value, h.std_dev)];
    if let Some(w) = h.warning {
        lines.push(format!("warning: {w}"));
    }
    lines.push(match slope.available() {
        Some(s) => format!("slope = {:.1} +/- {:.1}", s.value, s.std_dev),
        None => String::from("slope is unavailable"),
    });
    Ok(lines.join("\n"))
}
```

<!-- output guide_uncertain -->
```text
head loss = 6.433 +/- 0.814 m
slope = 119.1 +/- 11.5
```

The other languages have the same two calls. The plain call is on the left, the uncertain call on the right.

| Language | Plain call | Uncertain call |
|---|---|---|
| Python | `fn.reynolds(0.05, 0.2, 1.0e-6)` | `fn.reynolds(0.05, diameter, 1.0e-6)`, where `diameter` has `nominal` 0.2 and `std_dev` 0.002 |
| R | `reynolds(0.05, 0.2, 1e-6)` | `reynolds(0.05, diameter, 1e-6)`, where `diameter` is an `uncertain` object |
| Java | `FluidNetwork.reynolds(0.1, 0.2, 1e-6)` | `FluidNetwork.reynolds(new Measured(0.1, 0.002), new Measured(0.2, 0.001), Measured.exact(1e-6))` |
| JavaScript | `m.f64.reynolds(0.1, 0.2, 1e-6)` | `m.f64.reynolds({ value: 0.1, stdDev: 0.002 }, { value: 0.2, stdDev: 0.001 }, 1e-6)` |
| Perl | `reynolds(0.1, 0.2, 1e-6)` | `reynolds({ value => 0.1, std_dev => 0.002 }, { value => 0.2, std_dev => 0.001 }, 1e-6)` |
| MATLAB and Octave | `ricemath.fluidnetwork.reynolds(0.1, 0.2, 1e-6)` | `ricemath.fluidnetwork.reynolds(struct('value', 0.1, 'std_dev', 0.002), struct('value', 0.2, 'std_dev', 0.001), 1e-6)` |
| C# | `FluidNetwork.Reynolds(0.1, 0.2, 1e-6)` | `FluidNetwork.Reynolds(new Measured(0.1, 0.002), new Measured(0.2, 0.001), Measured.Exact(1e-6))` |

In JavaScript, Perl and MATLAB the inputs count as independent. To use linked inputs, take the gradient of the result and
combine it yourself (see "Linked inputs"). The page of each language has the full example and its output.

## Warnings

Near the limit of an input, you get the full result and a warning. It is not a failure.

A warning named `near_limit` is given when the value plus or minus 2 standard deviations of an input leaves the range
that the function accepts. The warning names the input. A value that is outside the range is an error, as in the plain call.

- Rust: the field `warning` of the result holds `Some(Warning::NearLimit { input })`. It prints as `near_limit: <input>`.
- Python: the call issues `NearLimitWarning`.
- R: the call signals a warning of class `near_limit`.
- Java: `warnings()` of the result holds the warning.
- C#: `Warnings` of the result holds the warning, and `ToString()` shows it.
- Other languages: the result has a warning field or a note; see the page of the language.

Some places have a corner: the formula changes there, but the result has no step. Near a corner you get the result with
the `near_limit` warning, and the larger `+/-` of the two sides is given. The std_dev is then a little larger than a
one-sided slope would give.

## An output that is unavailable

At a jump the result has a step across the place, so a `+/-` would be wrong. The call does not give a wrong `+/-`. That
output is unavailable, with the reason. The other outputs of the same call are normal. For example, the slope that
`hazen_williams_loss` gives is unavailable when the flow is within 2 standard deviations of 0.

- Rust: the output is `Output::Unavailable { reason, input }`. `available()` gives `None`.
- Python: the field is `None`, and `unavailable` gives the reason. R: the field is `NA`, and `unavailable()` gives the reason.
- A function with one output, or with no output left, gives an error.

What to do: use a smaller `std_dev`, move the nominal point away from the jump, or ask for the plain value only.

## Linked inputs

Two inputs can be linked: for example, two results from the same measured diameter. Then the errors do not add
independently. The variance of the result is the sum over `i` and `j` of `g[i] g[j] u[i] u[j] r[i][j]`, where `g` are the
partial derivatives, `u` the standard deviations and `r` the correlation matrix. With no matrix, `r` is the identity.

In Rust, the functions with the ending `_propagate` take arrays of values and standard deviations and an optional
correlation matrix, and they give the gradient. Python and R keep the link when one object is used in two calls.

## The method is first order

The `std_dev` of a result is found from the slope of the function at the nominal point. This is exact for a straight
line and close when the `std_dev` of each input is small against the size of the input. When an input has a large
`std_dev`, the result can have a wider spread than the `std_dev` says. Check such a case with a few plain calls.

## Which functions take it

The table [uncertainty-scope.md](../uncertainty-scope.md) lists them. [functions.md](../pages/functions.md) has one line
for each function. A function that is not in the table takes plain numbers only.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-network/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
