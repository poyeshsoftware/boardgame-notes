import unittest
from gammon_pips import pip_count


class Race(unittest.TestCase):
    def test_examples(self):
        points = [0] * 24
        self.assertEqual(pip_count(points), 0)
        self.assertEqual(pip_count(points, bar=1), 25)
        points[5], points[7], points[12], points[23] = 5, 3, 5, 2
        self.assertEqual(pip_count(points), 167)
        points[5] -= 1
        points[7] -= 1
        points[4] += 2
        self.assertEqual(pip_count(points), 163)

    def test_invalid(self):
        for bad in (-1, 16, True, 1.5, "1"):
            with self.assertRaises(ValueError):
                pip_count([0] * 24, bar=bad)
        for size in (23, 25):
            with self.assertRaises(ValueError):
                pip_count([0] * size)
