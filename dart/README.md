# Chess result pair

Build a standings table from [chess](https://boardgammon.com/chess/) results without rounding. Add integer half-points and divide the final totals by two for display.

```dart
import 'package:chess_result_pair/chess_result_pair.dart';

void main() {
  print(halfPoints('1/2-1/2')); // (1, 1)
}
```

White comes first. A win is worth two half-points. An unfinished game (*) returns null so it can be excluded from games played. Unknown tokens throw FormatException. Run `dart pub get`, then `dart run check.dart`. Maintained by the Boardgammon team.
