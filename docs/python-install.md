# Install pyrmathactivity

```sh
pip install pyrmathactivity
```

## Python versions

You need Python 3.11 or newer (`requires-python = ">=3.11"`).
Each wheel has the tag `cp311-abi3`.
Thus one wheel for a platform serves CPython 3.11 and newer.
The [wheel notes](python-wheels.md) list the platforms.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install pyrmathactivity
```

On Windows (PowerShell):

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
python -m pip install pyrmathactivity
```

## Check the installation

Run this code:

```python
import pyrmathactivity as activity

interaction = activity.Interaction(2, [0, -0.3, 0.2, 0], [0, -150, -420, 0])
ge = activity.wilson_gibbs_excess(interaction, 350, [0.4, 0.6])
print(f"gE/(R T): {ge:.6f}")
```

It prints `gE/(R T): 0.323574`.

## Build from source

Do this when no wheel matches your platform.
The wheel workflow makes no source distribution.
Thus you must build from a copy of the repository.

You need these tools:

- Rust. `rust-toolchain.toml` selects the `stable` channel. The release wheels use Rust 1.100.1.
- Python 3.11 or newer.
- maturin, version 1.9 or newer and below 2.

Run these commands from the repository root on Linux.
The two `cargo fetch` commands get the crates for the offline build.

```sh
python3 -m pip install "maturin>=1.9,<2"
cargo fetch --locked
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
cargo build --offline --locked --release -p ricemath-activity-capi
mkdir -p python/pyrmathactivity/_lib
cp target/release/libricemath_activity_capi.so capi/include/ricemath_activity.h python/pyrmathactivity/_lib/
cd python
python3 -m maturin build --quiet --release --offline --locked --target-dir ../target/pyo3 --out ../target/wheels/maturin
python3 -m pip install ../target/wheels/maturin/pyrmathactivity-*.whl
```

On macOS, copy `libricemath_activity_capi.dylib`.
On Windows, copy `ricemath_activity_capi.dll`.

## Use your own C library

Set `RICEMATH_ACTIVITY_LIB` to the full path of the C library that you built.
The package then loads only that file.
Run this command from the repository root:

```sh
RICEMATH_ACTIVITY_LIB="$PWD/target/release/libricemath_activity_capi.so" PYTHONPATH=python python3 python/examples/example.py
```

If the variable is not set, the package looks in two places:

1. The `_lib/` folder of the package.
2. The `target/release/` folder of the repository.

If no library loads, the import raises `LibraryNotFoundError`, a subclass of `OSError`.
The message has this form:

```text
RICEMATH_ACTIVITY_LIB=<value>; bundled library=<file>; repository library=<file>: <cause>
```

## Uninstall

```sh
python -m pip uninstall pyrmathactivity
```
