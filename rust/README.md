# gammon-rolls

How often can two dice show a six, either on a single die or as their sum? Eleven ordered pairs contain a six. Five more sum to six. That gives 16 of the 36 equally likely rolls, or about 44.44%.

This Rust library lists the pairs behind a probability. Use it for a probability lesson, a practice sheet or a small command-line tool. It enumerates the full sample space using integer counts. There is no random sampling and no runtime dependency.

## Get started

```sh
cargo add gammon-rolls
```

```rust
use gammon_rolls::{count_rolls, coverage};

let six = coverage(&[6]).unwrap();
assert_eq!(six.direct, 11);
assert_eq!(six.sum_only, 5);
assert_eq!(six.rolls.len(), 16);
assert_eq!(count_rolls(&[6]), Ok(16));
println!("{:.2}%", six.probability() * 100.0);
```

A direct match means at least one die shows a requested number. A sum-only match means neither die shows a target but their sum does. An outcome that satisfies both tests belongs to the direct group.

## See the outcomes

The order of the dice matters for counting probabilities. A 1–5 and a 5–1 count separately. A 3–3 appears once.

```rust
use gammon_rolls::coverage;

let seven = coverage(&[7]).unwrap();
let pairs: Vec<_> = seven.rolls.iter().map(|r| (r.first, r.second)).collect();
assert_eq!(pairs, [(1, 6), (2, 5), (3, 4), (4, 3), (5, 2), (6, 1)]);
```

For a [backgammon](https://boardgammon.com/) lesson, ask a player to mark the successful cells on a six-by-six grid before revealing the pairs. Targets above six can only match through the sum. The middle sums have more possible pairs than the extremes.

| Targets | Direct | Sum only | Total | Probability |
|---|---:|---:|---:|---:|
| 1 | 11 | 0 | 11 | 30.56% |
| 6 | 11 | 5 | 16 | 44.44% |
| 7 | 0 | 6 | 6 | 16.67% |
| 12 | 0 | 1 | 1 | 2.78% |
| 1 or 6 | 20 | 3 | 23 | 63.89% |

## Combine overlapping targets

If a one or a six would help, adding the two probabilities counts several outcomes twice. Two pairs contain both a one and a six. Of the five pairs that sum to six, 1–5 and 5–1 already contain a one. The remaining three bring the union to 23.

```rust
use gammon_rolls::{count_rolls, coverage};

let choices = coverage(&[1, 6]).unwrap();
assert_eq!((choices.direct, choices.sum_only), (20, 3));
assert_eq!(count_rolls(&[1, 6]), Ok(23));
assert_eq!(count_rolls(&[6, 6]), Ok(16));
assert_eq!(count_rolls(&[]), Ok(0));
assert_eq!(count_rolls(&[0, 3]), Err(0));
```

## Assumptions and limits

Inputs are integers from 1 through 12. Repeated targets have no effect. An invalid target returns the first offending value. The probability method returns a fraction from zero to one for an unmodified result.

This model describes two fair, independent six-sided dice. It does not check blocked points, bar entry or legal move order. For example, a 2–4 sums to six, but a checker may be unable to reach that destination if both intermediate points are blocked. Extra moves from doubles are also outside this model. Use a move generator when you need actual legal hit probabilities.

Run `cargo test` in the rust directory. The test suite checks all 4,096 subsets of the twelve possible targets against direct enumeration. The original count_rolls function remains available alongside the new breakdown and ordered pair list.
