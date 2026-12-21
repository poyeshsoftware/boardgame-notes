# GammonScore

When writing up a [backgammon match](https://boardgammon.com/), convert 5–3 in a seven-point match to 2-away, 4-away.

```ruby
require 'gammon_score'
GammonScore.away(7, 5, 3) # => [2, 4]
```

A winner has zero left even if the last game overshoots the target. Negative scores, two winners and non-integers raise ArgumentError. Build with `gem build gammon_score.gemspec` and test with `ruby test.rb`.

## Print a match report

```ruby
require 'gammon_score'

[[0, 0], [3, 2], [6, 4], [8, 4]].each do |a, b|
  left, right = GammonScore.away(7, a, b)
  puts "#{a}–#{b}  #{left} away / #{right} away"
end
```

At 6–4 the report shows 1 away / 3 away. After the first player gains two points it shows 0 away / 3 away. Keeping the original 8–4 score is useful when reconciling a match log. There is no need to cap it before calling the function.

Use Ruby 3 or newer. In a checkout, run the example with `ruby -Ilib report.rb`. To install the built gem, run `gem install --local gammon_score-0.1.0.gem`.

The function takes one snapshot at a time. A one-away score alone cannot tell you whether the Crawford game has already been played. Keep match history separately for that decision.
