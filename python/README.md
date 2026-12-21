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
