# GammonDistance

When transcribing a [backgammon](https://boardgammon.com/) lesson, check how far the recorded moves went. In GHCi run `:load src/GammonDistance.hs`, then `distance "8/5 6/5"` for `Just 4`.

Use descending points 1 through 24, separated by a slash, with an optional trailing hit marker. Separate moves with spaces. Chains, repetitions, bar entry and bearing off return Nothing. No legality check is performed. Run `cabal test`.

## Check a notebook of moves

```haskell
import GammonDistance

main :: IO ()
main = print (map distance ["24/18*", "13/8 6/5", "8/5/3", "bar/21"])
-- [Just 6,Just 6,Nothing,Nothing]
```

An asterisk marks a hit and contributes no extra distance. To transcribe a chained move, spell out each step. For example, 8/5 5/3 travels five points. A repeated move must appear once per checker. A single unsupported token makes the whole line return Nothing, so partial totals cannot slip into a report.

The input uses the moving player's perspective. Convert any fixed board numbering before calling the function. It cannot tell whether intermediate landing points were open or whether the player used the dice correctly.

From a checkout with GHC, save the example as Example.hs and run `runghc -isrc Example.hs`. The library depends only on base.
