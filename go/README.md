# chessclock

Convert a club time control such as 5+3 to two Go durations. A player starts with five minutes and receives three seconds per move. Keeping the two units explicit helps avoid displaying a five-second clock when importing an event list.

## Install and parse

```sh
go get github.com/poyeshsoftware/boardgame-notes/go@v0.1.1
```

```go
package main

import (
    "fmt"
    "log"

    "github.com/poyeshsoftware/boardgame-notes/go"
)

func main() {
    base, increment, err := chessclock.Parse("5+3")
    if err != nil {
        log.Fatal(err)
    }
    fmt.Println(base, increment) // 5m0s 3s
    fmt.Printf("%.0f+%.0f\n", base.Seconds(), increment.Seconds()) // 300+3
}
```

The package name is chessclock even though the import path ends in go. It uses only the standard library. Go 1.20 or newer is required.

## Club shorthand and PGN

If you save [chess](https://boardgammon.com/chess/) results alongside a clock setting, record which notation the source uses. In club shorthand 5+3 starts at 300 seconds. In a PGN TimeControl tag the same characters describe just five initial seconds. The example converts the club setting to seconds before writing it.

| Input | Initial time | Increment |
|---|---:|---:|
| 3+0 | 180 s | 0 s |
| 0+1 | 0 s | 1 s |
| 15+10 | 900 s | 10 s |

Each component is an unsigned decimal integer from 0 through 65535. At least one must be positive. Spaces, fractions, extra separators and missing fields return an error and two zero durations. Always check the error before using either duration.

The parser handles a single base time plus increment. Delays, staged controls and move quotas need a different representation. Run `go test ./...` from this directory.
