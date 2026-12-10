# Install

## Requirements

- Go 1.24 or later (the `go` line of `go.mod`).
- No C compiler. The package is pure Go.

## Add the module

Get the latest version:

```text
go get ricemath.com/fluid-channel@latest
```

Or get a fixed version:

```text
go get ricemath.com/fluid-channel@v0.1.1
```

Import the package:

```go
import "ricemath.com/fluid-channel"
```

## Check the install

```go
package main

import (
	"fmt"

	fc "ricemath.com/fluid-channel"
)

func main() {
	area, err := fc.FlowArea(fc.NewSectionRectangular(3.0), 1.0)
	fmt.Println(area, err)
}
```

The program prints `3 <nil>`.

## GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or later. The `ricemath.com` go-import page names the `go/` folder of the repository, which Go reads from version 1.25.

## Offline builds

Run `go mod vendor` in your project while you have a network. Then build with `go build -mod=vendor`.

## Work from a clone

```text
git clone https://github.com/ricemath/ricemath-fluid-channel
cd ricemath-fluid-channel/go
go test ./...
```

Some tests read files of the repository. They run only in a clone.

## For maintainers

The folder `cgo/` holds the package `fluidchannelcgo`. It calls the Rust C library. It builds only with cgo and the build tag `ricemath_capi`. Build the C library first with `cargo build --release -p ricemath-fluid-channel-capi`. Then run `go test -tags ricemath_capi ./cgo/...`.
