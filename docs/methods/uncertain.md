# Methods: uncertain.rs

## Measured::new

Builds a number with a standard deviation. The standard deviation, converted to `f64`, must be finite and at least 0; else `UncertainError::BadStdDev`. The value is kept as given.

## Measured::exact

Builds a number whose standard deviation is 0. No error.

## Measured accessors

`value` and `std_dev` return the stored numbers. No calculation and no error.
