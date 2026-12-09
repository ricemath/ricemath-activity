# pyrmathactivity wheels

## Platforms

The workflow [wheels.yml](../.github/workflows/wheels.yml) builds these wheels.
In a tag, `*` is a version number that the build tools set.

| Operating system and CPU | Wheel platform tag | Python and ABI tag | Tested in the workflow |
|---|---|---|---|
| Linux (glibc) x86_64 | `manylinux_*_x86_64` | `cp311-abi3` | Yes |
| Linux (musl) x86_64 | `musllinux_1_2_x86_64` | `cp311-abi3` | No |
| Linux (glibc) aarch64 | `manylinux_*_aarch64` | `cp311-abi3` | Yes |
| Linux (musl) aarch64 | `musllinux_1_2_aarch64` | `cp311-abi3` | No |
| macOS x86_64 | `macosx_*_x86_64` | `cp311-abi3` | Yes |
| macOS arm64 | `macosx_*_arm64` | `cp311-abi3` | Yes |
| Windows x64 | `win_amd64` | `cp311-abi3` | Yes |

The musllinux wheels have the musl 1.2 tag.
For the musl targets, the workflow builds the C library as a shared library: the before-script sets
`RUSTFLAGS="-C target-feature=-crt-static"` only when `CARGO_BUILD_TARGET` ends in `-musl`.
Without this, cargo drops the `cdylib` crate type on musl and no `.so` is made.
The musllinux wheels are not tested in the workflow, so this fix is proved by a test build on GitHub.
The workflow and `pyproject.toml` set no minimum glibc version and no minimum macOS version.
The file name of each wheel shows its platform tag.

## Contents of a wheel

- The compiled pyo3 module `pyrmathactivity._native_pyo3`.
- The C library in `pyrmathactivity/_lib/`, with its header `ricemath_activity.h`.
- The Python files of the `ctypes` layer.
- The type stub `__init__.pyi` and the marker file `py.typed`.

The [Python notes](python-notes.md) tell you which functions use each layer.

## Runtime dependencies

The package has no runtime dependencies.
It uses only the Python standard library.

## Source distribution

The workflow builds wheels only.
It builds no source distribution.
For other platforms, [build from source](python-install.md#build-from-source).

## How a release is made

1. A pushed tag `v<version>` starts the workflow. A person can also start it by hand.
2. The workflow builds the wheels with maturin and Rust 1.100.1.
3. On the tested platforms, it installs the wheel and compares results with the Rust crate.
4. It saves the wheels as workflow artifacts.

The workflow does not upload to PyPI.
A person uploads the wheels to PyPI by hand.
