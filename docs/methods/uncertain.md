# Methods: uncertain

## Measured::new

Makes a `Measured` of a value and a standard deviation s. Steps: the value must be finite (else `UncertainError::Plain` with `InvalidInput`); s must be finite and >= 0 (else `UncertainError::InvalidStdDev`); the pair is stored. A definition (a constructor with a range check).

## Measured::exact

Makes a `Measured` with the given value and s = 0. No check is done. A definition.

## Output::available

Gives `Some(r)` for `Output::Available(r)` and `None` for `Output::Unavailable`. A definition.

## Output::is_available

True for `Output::Available` and false for `Output::Unavailable`. A definition.

## Output::into_uncertain

Turns an `Output<Propagated>` into an `Output<Uncertain>`. For `Available` it copies the value, the standard deviation and the warning and drops the gradient; for `Unavailable` it copies the reason and the input. No number changes. A definition.
