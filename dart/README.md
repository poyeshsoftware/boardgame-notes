# Chess result pair

Turn PGN result tokens into integer half-points for a standings table. A draw contributes one unit to each player. A win contributes two to the winner. Keeping totals in half-points makes it easy to sort players before formatting the scores for display.

Install with `dart pub add chess_result_pair`. Requires Dart 3 or later and works without Flutter.

| Result token | White | Black | Count as played? |
|---|---:|---:|---|
| 1-0 | 2 | 0 | Yes |
| 0-1 | 0 | 2 | Yes |
| 1/2-1/2 | 1 | 1 | Yes |
| * | — | — | No, returns null |

## Sum a player's results across colors

For a [chess](https://boardgammon.com/chess/) event with games still in progress, keep unfinished boards out of both the total and the number played. This player won as White, drew as Black and has one unfinished game.

```dart
import 'package:chess_result_pair/chess_result_pair.dart';

void main() {
  final games = [('1-0', true), ('1/2-1/2', false), ('*', true)];
  var score = 0;
  var played = 0;
  for (final (token, isWhite) in games) {
    final result = halfPoints(token);
    if (result == null) continue;
    final (white, black) = result;
    score += isWhite ? white : black;
    played++;
  }
  print('${score / 2} points in $played games'); // 1.5 points in 2 games
}
```

## Import behavior

Pass the result token alone after extracting it from a PGN tag or move list. Leading and trailing whitespace is ignored. The Unicode shorthand ½–½, an empty string and a complete PGN document all raise FormatException. Catch that exception at the import boundary if you want to flag one row and continue.

The returned pair is always in White, Black order. The library does not infer colors, parse moves, resolve tie-breaks or award byes. Apply event-specific rules separately.

After cloning the repository, run `dart pub get`, `dart run check.dart` and `dart run example/main.dart` from the dart folder.
