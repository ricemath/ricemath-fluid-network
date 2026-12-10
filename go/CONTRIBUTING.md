# Contributing

The Go code is a port. The behaviour comes from the Rust crate and from spec/ in the repository. A change starts there. Then change the Go code to match.

## Test

- In go/, run `go test ./...`.
- In the repository root, run `tools/gate.sh` for everything. The last line must be `GATE GREEN`.

## Format and lint

The Go steps of tools/gate.sh run these tools in go/:

- `gofumpt -l .` and `goimports -l .`
- `go vet ./...`
- `staticcheck ./...`
- `golangci-lint run ./...` (configuration in [.golangci.yml](.golangci.yml))

## Fixtures

The files in testdata/fixtures are copies of tests/fixtures of the repository. The gate checks this. Do not edit them.

## Problems

Report problems at https://github.com/ricemath/ricemath-fluid-network/issues.
