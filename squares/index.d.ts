/** Return a square's center as percentages from the top left of the board.
 * @example
 * ```ts
 * import { center } from "@poyeshsoftware/chess-square-center";
 * const { x, y } = center("e4", "black"); // 43.75, 43.75
 * ```
 */
export declare function center(square: string, side?: "white" | "black"): { x: number; y: number };
