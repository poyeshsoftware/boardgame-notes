# gammon-rolls

For a [backgammon](https://boardgammon.com/) lesson, ask how often a six appears on either die or as their sum. Eleven ordered pairs include a six. Another five sum to six. The result is 16 out of 36.

```rust
assert_eq!(gammon_rolls::count_rolls(&[6]), Ok(16));
```

Run `cargo test` here. Supply any list of distances from 1 through 12. Overlapping targets count once per roll. An empty list returns zero. This is a dice event, not a legal hit probability. A blocked intermediate point can prevent a move and doubles can allow more than two steps.

Maintained by the Boardgammon team.
