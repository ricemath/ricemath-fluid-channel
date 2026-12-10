# Contributing

## The Go code is a port

The behaviour comes from the Rust crate and from `spec/` of this repository. A change starts there. Then port the change to Go.

## Test

- In `go/`, run `go test ./...`.
- For everything, run `tools/gate.sh` from the repository root. The last line must be `GATE GREEN`.

## Format and lint

`tools/gate.sh` runs these tools on `go/`: `gofumpt`, `goimports`, `go vet`, `staticcheck` and `golangci-lint`. The settings of `golangci-lint` are in `.golangci.yml`.

## Fixtures

The files in `testdata/fixtures` are copies of `tests/fixtures` of the repository. The gate checks this. Never edit them by hand.

## Dependencies

The Go code uses the standard library only. Add no `require` line and no `go.sum`.

## Problems

Report problems at https://github.com/ricemath/ricemath-fluid-channel/issues.
