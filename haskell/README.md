# GammonDistance

When transcribing a [backgammon](https://boardgammon.com/) lesson, check how far the recorded moves went. In GHCi run `:load src/GammonDistance.hs`, then `distance "8/5 6/5"` for `Just 4`.

Use descending points 1 through 24, separated by a slash, with an optional trailing hit marker. Separate moves with spaces. Chains, repetitions, bar entry and bearing off return Nothing. No legality check is performed. Run `cabal test`. Maintained by the Boardgammon team.
