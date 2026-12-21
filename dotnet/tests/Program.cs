using System;
using Boardgammon;
foreach (int m in new[] {1, 2, 43, int.MaxValue})
    foreach (bool black in new[] {true,false})
        if (ChessTurn.FromPly(ChessTurn.Ply(m,black)) != (m,black)) throw new Exception();
if (ChessTurn.Ply(12,true) != 23) throw new Exception();
try { ChessTurn.FromPly(-1); throw new Exception(); } catch (ArgumentOutOfRangeException) {}
