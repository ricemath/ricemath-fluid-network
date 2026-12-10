# Install fluidnetwork

## Requirements

- Go 1.24 or later (the `go` line of go.mod).
- No C compiler. The package is pure Go.

## Install

```text
go get ricemath.com/fluid-network@latest
```

To use a fixed version, write `@v0.1.1`:

```text
go get ricemath.com/fluid-network@v0.1.1
```

Import the package:

```go
import "ricemath.com/fluid-network"
```

## Check

```go
package main

import (
	"fmt"

	fluidnetwork "ricemath.com/fluid-network"
)

func main() { fmt.Println(fluidnetwork.Version) }
```

Run it with `go run .`. It prints the version.

## GOPROXY=direct

With GOPROXY=direct, use Go 1.25 or later. The ricemath.com go-import page names the go/ folder of the repository. Go reads this from version 1.25.

## Offline builds

Run `go mod vendor` while you have a network. Then build with `go build -mod=vendor`.

## Work from a clone

```text
git clone https://github.com/ricemath/ricemath-fluid-network
cd ricemath-fluid-network/go
go test ./...
```

The tests that need the files of the repository run only in a clone.

## Maintainers

The repository has no go/cgo folder in this release. When a cgo package is added, it is built with the tag `ricemath_capi`.
