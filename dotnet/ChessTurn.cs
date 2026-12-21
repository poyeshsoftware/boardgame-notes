using System;

namespace Boardgammon;

public static class ChessTurn
{
    public static long Ply(int fullMove, bool blackToMove)
    {
        if (fullMove < 1) throw new ArgumentOutOfRangeException(nameof(fullMove));
        return 2L * (fullMove - 1) + (blackToMove ? 1 : 0);
    }

    public static (int FullMove, bool BlackToMove) FromPly(long ply)
    {
        if (ply < 0 || ply >= 2L * int.MaxValue)
            throw new ArgumentOutOfRangeException(nameof(ply));
        return ((int)(ply / 2 + 1), ply % 2 == 1);
    }
}
