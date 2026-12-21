class GammonPoints {
    /** Left to right, the top row runs 13 to 24 and the bottom runs 12 to 1.
        Zero means bar. Minus one means outside the board. */
    public static function point(x:Float, y:Float, rotated:Bool = false):Int {
        if (!(x >= 0 && x < 1 && y >= 0 && y < 1)) return -1;
        var column = Math.floor(x * 13);
        if (column == 6) return 0;
        var index = column > 6 ? column - 1 : column;
        var n = y < 0.5 ? 13 + index : 12 - index;
        return rotated ? 25 - n : n;
    }
}
