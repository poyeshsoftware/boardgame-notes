# ChessTurn for .NET 8

Use ChessTurn when a move list shows fullmove numbers but your replay UI, annotations or position cache uses a zero-based index. The library handles the numbering without requiring a position engine or a PGN parser.

```sh
dotnet add package Boardgammon.ChessTurn --version 0.2.0
```

When annotating a [chess game](https://boardgammon.com/chess/), the position before Black's 12th move follows 23 half-moves from the initial position.

```csharp
using Boardgammon;
long index = ChessTurn.Ply(12, blackToMove: true); // 23
var (number, black) = ChessTurn.FromPly(index);
```

This is an absolute index. For a fragment starting midgame subtract the first position's index. Fullmove numbers range from 1 to Int32.MaxValue. Run `dotnet run --project tests` and `dotnet pack`.

## Link a move label to a replay

A viewer may show 12... for Black’s move at the beginning of a variation. Use the three periods to distinguish it from 12. for White.

```csharp
using Boardgammon;

if (ChessTurn.TryParseLabel("12...", out long index))
{
    Console.WriteLine(index);                 // 23
    Console.WriteLine(ChessTurn.Label(index + 1)); // 13.
}
```

| Label | Side to move | Index |
|---|---|---:|
| 1. | White | 0 |
| 1... | Black | 1 |
| 12. | White | 22 |
| 12... | Black | 23 |
| 13. | White | 24 |

The parser trims outer whitespace and accepts a positive decimal number followed by one or three ASCII periods. It rejects leading zeros, overflow, a Unicode ellipsis and strings that include the move itself. On failure it returns false and sets the index to zero. Check the boolean because zero is also a valid index.

## Index a game fragment

An annotated line begins with Black to move on move 12. The starting position is stored at array index 0. You want to highlight the position just before White plays move 14.

```csharp
using Boardgammon;

long start = ChessTurn.Ply(12, true);     // 23
long target = ChessTurn.Ply(14, false);   // 26
long localIndex = target - start;         // 3
var (move, blackToMove) = ChessTurn.FromPly(start + localIndex);
```

The three half-moves in between are Black 12, White 13 and Black 13. If you store only positions after each move, the first position in that array has absolute index start + 1. Adjust the offset before indexing. Check the array bounds independently.

Ply counts are long integers. FromPly rejects negative values and anything beyond the Black turn of the largest supported fullmove. Both conversion functions throw ArgumentOutOfRangeException for inputs outside the supported range.

From an application directory, run `dotnet add reference ../boardgame-notes/dotnet/ChessTurn.csproj` with the appropriate relative path. No move parser or position engine is required.
