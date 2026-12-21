/// Returns the half-points earned by (White, Black), or null for *.
///
/// A draw awards one half-point per player. Throws [FormatException]
/// for an unknown result. This does not read an entire PGN file.
(int, int)? halfPoints(String token) => switch (token.trim()) {
      '1-0' => (2, 0),
      '0-1' => (0, 2),
      '1/2-1/2' => (1, 1),
      '*' => null,
      _ => throw FormatException('Unknown PGN result', token),
    };
