# gammon-pips

Install from this directory with `python -m pip install .`. Run `python -m unittest` to check the examples.

In a [backgammon game](https://boardgammon.com/), count from your own one-point to your 24-point. Enter only your checkers. Each checker on the bar needs 25 pips and borne-off checkers need none.

```python
from gammon_pips import pip_count

points = [0] * 24
for point, men in [(6, 5), (8, 3), (13, 5), (24, 2)]:
    points[point - 1] = men
assert pip_count(points) == 167
assert pip_count([0] * 24, bar=1) == 25
```

Try 8/5 and 6/5 on the opening 3–1. Both men land on the five-point, leaving 163 pips. The count measures distance. It cannot tell you how valuable the new point is.

Use 24 nonnegative integer counts and at most 15 men including the bar. Invalid counts raise ValueError. Maintained by poyeshsoftware, the Boardgammon team.

## Compare a pair of race positions

```python
from gammon_pips import pip_count

home = [2, 3, 0, 1] + [0] * 20
away = [1, 2, 1, 2] + [0] * 20
mine, theirs = pip_count(home), pip_count(away)
print(mine, theirs, theirs - mine)  # 12 16 4
```

Each list starts at that player's own one-point. If both sides of a shared board use the same absolute numbering, reverse one player's counts before computing the difference. Remove the other side's pieces first. The function accepts counts for one player and never treats a negative value as an opposing checker.

The first position has six men still on the board. The remaining nine have borne off. A checker re-entering on your 22-point after a roll of three moves from a weight of 25 to 22. Remove it from the bar count when you add it to the board.

For a recorded game, keep the two counts alongside each move. An unexplained increase can reveal a hit or a transcription error. During bearing off a roll can use more pips than a checker needs, so the decrease can be smaller than the dice total.
