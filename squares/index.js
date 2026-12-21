// @ts-self-types="./index.d.ts"
/** Return the square centre in percentages from the board's upper left. */
export function center(square, side = "white") {
  if (typeof square !== "string" || !/^[a-h][1-8]$/.test(square))
    throw new RangeError("Expected a square from a1 to h8");
  if (side !== "white" && side !== "black")
    throw new RangeError("Expected white or black");
  const x = (square.charCodeAt(0) - 97 + 0.5) * 12.5;
  const y = (8.5 - Number(square[1])) * 12.5;
  return side === "white" ? { x, y } : { x: 100 - x, y: 100 - y };
}
