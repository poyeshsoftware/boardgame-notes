class Test {
    static function main() {
        for (i in 0...13) {
            var x = (i + 0.5) / 13;
            var top = GammonPoints.point(x, 0.25);
            var bot = GammonPoints.point(x, 0.75);
            if (top != (i == 6 ? 0 : (i < 6 ? 13 + i : 12 + i))) throw "top";
            if (bot != GammonPoints.point(x, 0.25, true)) throw "rotation";
        }
        if (GammonPoints.point(1, 0) != -1 || GammonPoints.point(0, 0.5) != 12) throw "edge";
    }
}
