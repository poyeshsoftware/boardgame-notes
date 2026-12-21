# Board game notes

Independent utilities for teachers, club organizers and developers who work with game records. Each directory contains a small library, examples and checks you can run locally. No account, network service or game engine is needed at runtime.

## Chess

| When you need to… | Start here | What to watch for |
|---|---|---|
| Draw a marker over a square | [JavaScript and TypeScript](squares) · [JSR](https://jsr.io/@poyeshsoftware/chess-square-center) | Exclude coordinate labels from the playing area |
| Import a clock setting | [Go](go) · [Go documentation](https://pkg.go.dev/github.com/poyeshsoftware/boardgame-notes/go) | A 5+3 club setting means 300+3 in PGN seconds |
| Total completed results | [Dart](dart) · [pub.dev](https://pub.dev/packages/chess_result_pair) | Count half-points and leave unfinished games out |
| Index an annotated game | [C#](dotnet) | Subtract the starting ply for a fragment |
| Print a text diagram | [PHP](https://github.com/poyeshsoftware/fen-rows) | Extract the placement field first |

## Backgammon

| When you need to… | Start here | What to watch for |
|---|---|---|
| Compare two races | [Python](python) | Count each side from its own one-point |
| Count rolls for a set of distances | [Rust](rust) | Some pairs satisfy multiple targets |
| Write a match report | [Ruby](ruby) | An overshoot still leaves zero points to go |
| Print a worksheet and answer key | [Pipfolio](typst) | Use the local import while the package is under review |
| Check a line of moves | [Haskell](haskell) | Expand repeated and chained moves first |
| Translate a pointer into a point | [Haxe](haxe) | Reserve the middle column for the bar |

## Try a lesson

Record an opening 3–1 in [backgammon](https://boardgammon.com/). The Python example starts at 167 pips. Haskell's distance function gives four for 8/5 6/5. Subtracting the distance gives 163. Pipfolio can print the position and its explanation on different pages.

For a [chess](https://boardgammon.com/chess/) lesson, start with a FEN position and expand it to eight rows with PHP. Use the JavaScript example to mark the same square from both sides. Flipping the screen changes the coordinates while the square name stays the same.

## Source and releases

Open an individual folder for installation, input conventions and limitations. [Release archives](https://github.com/poyeshsoftware/boardgame-notes/releases) keep each package at its own version. When reporting a problem, include the package name, version, smallest example that reproduces it and what you expected to see. Remove private annotations and player details first.

Published by poyeshsoftware under the MIT license.
