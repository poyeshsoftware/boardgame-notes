# gammon-rolls

For a [backgammon](https://boardgammon.com/) lesson, ask how often a six appears on either die or as their sum. Eleven ordered pairs include a six. Another five sum to six. The result is 16 out of 36.

```rust
assert_eq!(gammon_rolls::count_rolls(&[6]), Ok(16));
```

Run `cargo test` here. Supply any list of distances from 1 through 12. Overlapping targets count once per roll. An empty list returns zero. This is a dice event, not a legal hit probability. A blocked intermediate point can prevent a move and doubles can allow more than two steps.

## Combine overlapping targets

If either a one or a six would help, adding two probabilities double-counts rolls such as 1–6. Supply both targets in a single call. The result is the size of the union of matching outcomes.

```rust
use gammon_rolls::count_rolls;
assert_eq!(count_rolls(&[1, 6]), Ok(23));
assert_eq!(count_rolls(&[6, 6]), Ok(16));
assert_eq!(count_rolls(&[12]), Ok(1));
assert_eq!(count_rolls(&[0, 3]), Err(0));
```

There are 11 outcomes containing a one and 11 containing a six. Two occur in both sets, leaving 20 distinct outcomes. Of the five pairs that sum to six, 1–5 and 5–1 already contain a one. The other three bring the total to 23.

For a local project, add `gammon-rolls = { path = "../boardgame-notes/rust" }` under dependencies in Cargo.toml, adjusting the path for your checkout. Return values are integer counts. Divide by 36.0 after converting to floating point for a percentage display.
