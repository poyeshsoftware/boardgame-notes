# Chess square center

Place a marker over a position from a [chess game](https://boardgammon.com/chess/). Use the inner board as the positioning container, excluding any coordinate labels.

```js
import { center } from "@poyeshsoftware/chess-square-center"; // JSR
const { x, y } = center("e4"); // 56.25, 56.25
```

Set left and top to x% and y% and translate the marker by −50% on both axes. Pass "black" as the second argument to flip the diagram. Lowercase a1 through h8 are accepted. Invalid squares and orientations throw RangeError.

Run `npm test` to check all 64 squares. Maintained by the Boardgammon team.
For a local checkout, import from `./index.js` instead.
