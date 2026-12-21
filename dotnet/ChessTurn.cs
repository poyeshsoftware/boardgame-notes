using System;
using System.Globalization;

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

    /// <summary>Format a zero-based ply as a PGN move-number indication.</summary>
    public static string Label(long ply)
    {
        var (move, black) = FromPly(ply);
        return move.ToString(CultureInfo.InvariantCulture) + (black ? "..." : ".");
    }

    /// <summary>Parse a standalone move label such as 12. or 12... without parsing moves.</summary>
    public static bool TryParseLabel(string? label, out long ply)
    {
        ply = 0;
        if (label is null) return false;
        var text = label.AsSpan().Trim();
        bool black = text.EndsWith("...", StringComparison.Ordinal);
        if (!black && !text.EndsWith(".", StringComparison.Ordinal)) return false;
        var digits = text[..^(black ? 3 : 1)];
        if (digits.IsEmpty || digits[0] == '0') return false;
        foreach (var ch in digits)
            if (ch < '0' || ch > '9') return false;
        if (!int.TryParse(digits, NumberStyles.None, CultureInfo.InvariantCulture, out var move))
            return false;
        ply = Ply(move, black);
        return true;
    }
}
