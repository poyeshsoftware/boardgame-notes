# Chess square center

Position arrows, dots and annotations on a responsive chess diagram. Give `center` a square and the side facing the viewer. It returns percentages measured from the top-left corner of the playing area, so the same coordinates work on a phone and a desktop.

## Install

```sh
npm install chess-square-center
# Alternatively, from JSR
npx jsr add @poyeshsoftware/chess-square-center
```

The package is an ES module with TypeScript declarations. It has no runtime dependencies and needs no browser APIs. In a source checkout you can import from `./index.js`.

## Mark a square

For JSR installations, use `@poyeshsoftware/chess-square-center` as the import name.

```js
import { center } from "chess-square-center";

const white = center("e4");          // { x: 56.25, y: 56.25 }
const black = center("e4", "black"); // { x: 43.75, y: 43.75 }
```

When reviewing a [chess game](https://boardgammon.com/chess/), try marking the start and end of the last move. Place the markers inside a positioned wrapper whose edges coincide with the 64 squares. Keep the border, rank labels and file labels outside the wrapper.

```js
function placeMarker(element, square, side) {
  const { x, y } = center(square, side);
  Object.assign(element.style, {
    position: "absolute",
    left: x + "%",
    top: y + "%",
    transform: "translate(-50%, -50%)",
    pointerEvents: "none"
  });
}
```

Give the wrapper `position: relative`. Recalculate the two markers after a board flip. A resize alone needs no recalculation because CSS resolves the percentages.

## Convert to pixels or SVG coordinates

For a canvas with a 640 × 640 drawing area, multiply x and y by 6.4. With White at the bottom, e4 is at (360, 360). For an SVG overlay with `viewBox="0 0 100 100"`, use x and y directly as the circle's cx and cy.

| Square | White at bottom | Black at bottom |
|---|---|---|
| a1 | (6.25, 93.75) | (93.75, 6.25) |
| h8 | (93.75, 6.25) | (6.25, 93.75) |
| e4 | (56.25, 56.25) | (43.75, 43.75) |

Use lowercase a1 through h8 and either "white" or "black". White is the default. A malformed square or unknown side throws RangeError. The helper assumes a flat, evenly spaced board. It has no knowledge of pieces or legal moves.

Run `npm test` to check all 64 squares, rotation and invalid input.
