# pyrmathactivity: notes for Python users

These notes show where the package has behaviour that is special to Python.

## Number types

Pass `float` or `int` values. A function raises `TypeError` for a string.
Each numerical function also has an `_f32` form, for example `margules_ln_gamma_f32`.
It narrows the inputs to 32-bit floats and rounds the results to 32-bit floats.
Python shows both results as `float`.

```python
import pyrmathactivity as activity

print(activity.margules_ln_gamma(1, 1, 0))
print(activity.margules_ln_gamma_f32(1, 1, 0))
```

## Sequences and buffers

For inputs, you can use a `list`, a `tuple`, an `array.array` or a `memoryview`.
Use an array or view of type `"d"` for plain functions.
Do not pass a generator.
NumPy is not a dependency, and no test covers NumPy arrays. Convert them with `.tolist()`.

## Output and work arguments

Use a `list` for each output and work argument.
A function writes into your list, and an `ln_gamma` function with `out` also returns a `tuple`.

```python
import pyrmathactivity as activity

out = [0.0, 0.0]
result = activity.regular_ln_gamma([1e-4, 1e-4], [1.5e4, 2e4], 350, (0.4, 0.6), out)
assert list(result) == out
```

## NaN and infinity

A NaN or infinite numerical input raises `InvalidInputError`.
An `_f32` function also rejects a number that is too large for a 32-bit float.

```python
import pyrmathactivity as activity

try:
    activity.margules_ln_gamma(1.0, 1.0, float("nan"))
except activity.InvalidInputError as error:
    print(error.name, error.reason, error.position)
```

## Exceptions

All numerical errors are subclasses of `ActivityError`.
The C status kind is the low byte of `error.status`.

| Kind | Exception | Also a subclass of | Rust error |
|---|---|---|---|
| 1 | `InvalidInputError` | `ValueError` | `Error::InvalidInput` |
| 2 | `NoValueError` | `ArithmeticError` | `Error::NoValue` |
| 3 | `NotConvergedError` | `ArithmeticError` | `Error::NotConverged` |
| 4 | `NullPointerError` | `ValueError` | none (C library) |
| 5 | `PanicError` | `Exception` | none (C library) |
| 6 | `UnknownError` | `Exception` | any other error |

An error has `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
`position` is the zero-based position of the C parameter, or `None`.
A missing argument raises `TypeError`.

## Keyword arguments and defaults

You can pass arguments by position or by name. Functions have no default values.
The Wilson table has the name `lambda_`, because `lambda` is a Python keyword.
In `Interaction`, each of `a`, `b`, `e` and `f` is empty by default, which means zero.

```python
import pyrmathactivity as activity

print(activity.margules_ln_gamma(a12=1.0, a21=1.0, x1=0.5))
```

## Callbacks

`bubble_pressure` and `dew_pressure` take a function `ln_gamma(x, out)`.
Your function writes the logarithms into `out`.
If it raises an exception, the pressure function raises the same exception.

```python
import pyrmathactivity as activity


def ideal(x, out):
    out[:] = [0.0] * len(out)


y = [0.0, 0.0]
print(activity.bubble_pressure([20.0, 80.0], [0.25, 0.75], ideal, y), y)
```

## Threads and the GIL

The pyo3 module releases the GIL during the calculation.
The `ctypes` layer also releases it during a call into the C library.
A callback gets the GIL again.
You can call functions from many threads. Give each call its own output and work lists.

## Source package and free-threaded Python

The source package holds the Rust sources and no built C library.
The pyo3 module links the C functions in, so the `ctypes` layer loads them from the module file when no `_lib/` folder exists, and `pip` builds the package on any system that has Rust.
The free-threaded build (Python 3.14t) uses `--no-default-features --features free-threaded`, because the abi3 wheels cannot serve it.

## pyo3 module or ctypes layer

In a wheel, the Margules, van Laar and regular solution functions use the compiled pyo3 module.
All other functions use the `ctypes` layer over the C library.
The `ctypes` layer also replaces the pyo3 module when that module does not import.
The package always loads the C library at import.
To see the layer of a function, print its module name.

```python
import pyrmathactivity as activity

print(activity.margules_ln_gamma.__module__)
print(activity.wilson_ln_gamma.__module__)
```

The name `pyrmathactivity._native_pyo3` shows the pyo3 module.
The name `pyrmathactivity._functions` shows the `ctypes` layer.

## Differences from the Rust API

- Python raises an exception where Rust returns `Result`.
- An `_f32` name replaces the generic float type of Rust.
- An `ln_gamma` function with `out` returns a `tuple` and also fills `out`.
- The binary Rust functions return an array. Python returns a `tuple`.
- `Interaction` and `Groups` are frozen dataclasses.
- The Python callback returns nothing. The Rust callback returns `Result`.

## Units

Temperature is in K. `ln gamma` and `gE/(R T)` have no units.
Molar volumes are in m^3/mol, and solubility parameters are in Pa^(1/2).
Use one pressure unit for the inputs of a pressure function. The result has that unit.

## Same bits as Rust

The tests compare the results of the package with the results of the Rust crate, bit for bit.
This does not mean that a result is exact.
For all signatures, read the [type stub](../python/pyrmathactivity/__init__.pyi).
