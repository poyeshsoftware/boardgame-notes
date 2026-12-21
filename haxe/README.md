# GammonPoints

For a [backgammon](https://boardgammon.com/) teaching diagram, divide the inner board into 13 equal columns with the central column reserved for the bar. Exclude trays and margins before normalizing the pointer position.

`GammonPoints.point(0.99, 0.75)` returns point 1. Coordinates begin at the top left and run from 0 inclusive to 1 exclusive. A click on the horizontal midline belongs to the lower half. Pass true as a third argument to rotate the numbering 180 degrees. The bar returns 0 and outside clicks return −1.

Run `haxe -cp src -cp test -main Test --interp`.

## Translate a pointer event

Suppose a diagram starts at pixel (40, 20) and has a playable area 650 pixels wide and 400 high. Convert a click into fractions before asking for the point.

```haxe
class Example {
    static function main() {
        var x = (665 - 40) / 650;
        var y = (320 - 20) / 400;
        trace(GammonPoints.point(x, y));       // 1
        trace(GammonPoints.point(x, y, true)); // 24
    }
}
```

Save as Example.hx beside the src folder and run `haxe -cp src -main Example --interp`. The same code works with touch input once you convert the event to coordinates relative to the inner board.

| Location | Normal | Rotated |
|---|---:|---:|
| Upper left | 13 | 12 |
| Lower right | 1 | 24 |
| Center bar | 0 | 0 |
| Outside | −1 | −1 |

This assumes a bar exactly one point wide. For unequal bar widths, map the left half, bar and right half to their respective normalized ranges before calling point. The result identifies a board region. Your application decides whether a move is legal.
