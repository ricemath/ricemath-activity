# Install

## Requirements

- Go 1.24 or later (the `go` line of go.mod).
- No C compiler.

## Install the module

```sh
go get ricemath.com/activity@latest
```

For a fixed version, use `go get ricemath.com/activity@v0.1.1`.

Import the package:

```go
import "ricemath.com/activity"
```

## Check

```go
package main

import (
	"fmt"

	"ricemath.com/activity"
)

func main() {
	g, err := activity.MargulesLnGamma(1.2, 0.8, 0.0)
	fmt.Println(g, err)
}
```

## GOPROXY=direct

With GOPROXY=direct, use Go 1.25 or later. The ricemath.com go-import page names the go/ folder of the repository. Go reads this from 1.25.

## Offline builds

Run `go mod vendor` while you have network access. Then build with `-mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-activity
cd ricemath-activity/go
go test ./...
```

The tests that need the repository run only in a clone.

## For maintainers

The folder cgo holds an optional package. It needs a C compiler and the Rust C library. Its build tag is `ricemath_capi`.
