# Contributing

The Go code is a port. The behaviour comes from the Rust crate and from spec/ of this repository. A change starts there.

## Test

- In go/, run `go test ./...`.
- In the repository root, run `tools/gate.sh` for everything.

## Format and lint

tools/gate.sh runs `go vet`, `gofumpt`, `goimports`, `staticcheck` and `golangci-lint`. The settings of golangci-lint are in .golangci.yml.

## Fixtures

The files in testdata/fixtures are copies of tests/fixtures. The gate checks this. Do not edit them.

## Problems

Report problems at https://github.com/ricemath/ricemath-activity/issues.
