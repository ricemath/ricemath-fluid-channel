# Methods: uncertain

## Measured::new

Calculates: a number with a standard deviation (`Measured`). Steps: the standard deviation must be finite and 0 or more, else `UncertainError::BadStdDev`; then the pair is stored.

Definition: a value and its standard deviation. No calculation is done.

## Measured::exact

Calculates: a number with standard deviation 0. Steps: stores `value` and 0. Definition; it cannot fail.

## Measured accessors

`Measured::value` returns the stored value and `Measured::std_dev` returns the stored standard deviation. Neither calculates anything and neither can fail.
