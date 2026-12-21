"""One-sided backgammon race distance."""


def pip_count(points, *, bar=0):
    """Count pips from the player's one-point through the 24-point.

    Off-board men contribute zero. This checks counts, not position legality.
    """
    counts = tuple(points)
    if len(counts) != 24:
        raise ValueError("expected 24 points in ascending order")
    counts += (bar,)
    if any(type(n) is not int or n < 0 for n in counts):
        raise ValueError("checker counts must be nonnegative integers")
    if sum(counts) > 15:
        raise ValueError("at most 15 checkers per player")
    return sum(distance * n for distance, n in enumerate(counts, 1))
