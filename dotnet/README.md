# ChessTurn for .NET 8

When annotating a [chess game](https://boardgammon.com/chess/), the position before Black's 12th move follows 23 half-moves from the initial position.

```csharp
using Boardgammon;
long index = ChessTurn.Ply(12, blackToMove: true); // 23
var (number, black) = ChessTurn.FromPly(index);
```

This is an absolute index. For a fragment starting midgame subtract the first position's index. Fullmove numbers range from 1 to Int32.MaxValue. Run `dotnet run --project tests` and `dotnet pack`. Maintained by the Boardgammon team.
