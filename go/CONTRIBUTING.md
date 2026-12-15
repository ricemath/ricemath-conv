# Contributing to conv for Go

## Where behaviour comes from

The Go code is a port. Behaviour comes from the Rust crate and from `spec/` in this repository. A change starts there. Then change the Go code to match.

## Test

- In `go/`, run `go test ./...`.
- In the repository root, run `tools/gate.sh` for all checks. The last line must be `GATE GREEN`.

## Format and lint

The gate runs `gofumpt`, `goimports`, `go vet`, `staticcheck` and `golangci-lint`. The settings of `golangci-lint` are in [.golangci.yml](.golangci.yml). Do not add a `require` line to `go.mod`. Do not add a `go.sum` file.

## Fixtures

The files in `go/testdata/fixtures` are copies of `tests/fixtures`. The gate checks that they are the same. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-conv/issues.
