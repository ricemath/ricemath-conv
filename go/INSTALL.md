# Install conv for Go

## Requirements

- Go 1.24 or newer. This is the `go` line of `go.mod`.
- No C compiler. The package uses only the Go standard library.

## Install

Run this command in your module:

```sh
go get ricemath.com/conv@latest
```

To use a fixed version, run `go get ricemath.com/conv@v0.1.2`.

Import the package. Its name is `conv`:

```go
import "ricemath.com/conv"
```

## Check the install

```go
package main

import (
	"fmt"

	"ricemath.com/conv"
)

func main() {
	n, _ := conv.OutputLen(1, 1, conv.ModeFull)
	fmt.Println(n)
}
```

The program prints `1`.

## With GOPROXY=direct

Use Go 1.25 or later. The `ricemath.com` go-import page names the `go/` folder of the repository. Go reads this from version 1.25.

## Offline builds

Run `go mod vendor` in your module while you have network access. Then build with `go build -mod=vendor ./...`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-conv
cd ricemath-conv/go
go test ./...
```

Some tests read files of the repository outside `go/`. These tests run only in a clone.

## For maintainers

If the folder `go/cgo` exists, it holds the cgo package. Build it with the tag `ricemath_capi`. At this time, `go/cgo` does not exist.
