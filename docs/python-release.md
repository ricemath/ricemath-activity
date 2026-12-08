# Release the Python package pyrmathactivity to PyPI

The workflow `.github/workflows/wheels.yml` builds the wheels and publishes them to PyPI when a tag
`py-v<version>` is pushed. It uses PyPI trusted publishing: there is no token and no secret.

## One-time setup: the trusted publisher

On PyPI, add a trusted publisher to the project `pyrmathactivity` with these fields:

- PyPI project: `pyrmathactivity`
- Owner: `ricemath`
- Repository: `ricemath-activity`
- Workflow: `wheels.yml`
- Environment: `pypi`

It must exist before the first tag is pushed.

## Release steps

1. Bump `version` in `python/pyproject.toml`.
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main`, for example `py-v0.1.1`.
4. The workflow builds the wheels, checks that the version equals the tag, and publishes them.

The Python version follows the crate version: `version` in `python/pyproject.toml` is the same as
`version` in the root `Cargo.toml`. The first PyPI release is 0.1.1, the same as the crate, and its tag is
`py-v0.1.1`. The gate fails when the two versions differ (`tools/check_versions.py`).
The Rust crate tags (`v*`) do not start this workflow.

The gate (`.github/workflows/check-wheels-publish.mjs`) also fails when a workflow file names a macOS runner that GitHub retired.
