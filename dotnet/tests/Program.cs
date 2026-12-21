using System;
using Boardgammon;
foreach (int m in new[] {1, 2, 43, int.MaxValue})
    foreach (bool black in new[] {true,false})
        if (ChessTurn.FromPly(ChessTurn.Ply(m,black)) != (m,black)) throw new Exception();
if (ChessTurn.Ply(12,true) != 23) throw new Exception();
try { ChessTurn.FromPly(-1); throw new Exception(); } catch (ArgumentOutOfRangeException) {}

foreach (long ply in new long[] {0,1,22,23,24,2L*int.MaxValue-1})
{
    if (!ChessTurn.TryParseLabel(ChessTurn.Label(ply), out var actual) || actual != ply)
        throw new Exception("Round trip failed");
}
foreach (var invalid in new[] {null, "", "0.", "1..", "2....", "2…", "03.", "2147483648...", "1. e4"})
    if (ChessTurn.TryParseLabel(invalid, out var index) || index != 0) throw new Exception("Invalid input accepted");
if (!ChessTurn.TryParseLabel(" 12... ", out var turn) || turn != 23) throw new Exception("Example failed");
Console.WriteLine("ChessTurn checks passed");
