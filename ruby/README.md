# GammonScore

When writing up a [backgammon match](https://boardgammon.com/), convert 5–3 in a seven-point match to 2-away, 4-away.

```ruby
require 'gammon_score'
GammonScore.away(7, 5, 3) # => [2, 4]
```

A winner has zero left even if the last game overshoots the target. Negative scores, two winners and non-integers raise ArgumentError. Build with `gem build gammon_score.gemspec` and test with `ruby test.rb`. Maintained by the Boardgammon team.
