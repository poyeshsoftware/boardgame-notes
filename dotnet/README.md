# ChessTurn for .NET 8

When annotating a [chess game](https://boardgammon.com/chess/), the position before Black's 12th move follows 23 half-moves from the initial position.

```csharp
using Boardgammon;
long index = ChessTurn.Ply(12, blackToMove: true); // 23
var (number, black) = ChessTurn.FromPly(index);
```

This is an absolute index. For a fragment starting midgame subtract the first position's index. Fullmove numbers range from 1 to Int32.MaxValue. Run `dotnet run --project tests` and `dotnet pack`.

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
