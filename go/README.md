# chessclock

When a [chess](https://boardgammon.com/chess/) event lists 5+3, the initial time is in minutes and the increment is in seconds. Use this parser for club shorthand. PGN TimeControl uses a different convention.

```go
import "github.com/poyeshsoftware/boardgame-notes/go"
// Inside a function:
base, increment, err := chessclock.Parse("5+3")
```

Install with `go get github.com/poyeshsoftware/boardgame-notes/go@v0.1.0`. Run `go test ./...` in this folder. Both fields accept unsigned whole numbers through 65535, excluding 0+0. Maintained by the Boardgammon team.
