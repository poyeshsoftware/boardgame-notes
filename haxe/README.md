# GammonPoints

For a [backgammon](https://boardgammon.com/) teaching diagram, divide the inner board into 13 equal columns with the central column reserved for the bar. Exclude trays and margins before normalizing the pointer position.

`GammonPoints.point(0.99, 0.75)` returns point 1. Coordinates begin at the top left and run from 0 inclusive to 1 exclusive. A click on the horizontal midline belongs to the lower half. Pass true as a third argument to rotate the numbering 180 degrees. The bar returns 0 and outside clicks return −1.

Run `haxe -cp src -cp test -main Test --interp`. Maintained by the Boardgammon team.
