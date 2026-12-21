import 'lib/chess_result_pair.dart';

void main() {
  if (halfPoints('1-0') != (2, 0) ||
      halfPoints('0-1') != (0, 2) ||
      halfPoints(' 1/2-1/2 ') != (1, 1) ||
      halfPoints('*') != null) {
    throw StateError('unexpected score');
  }
  try {
    halfPoints('1-1');
    throw StateError('invalid result accepted');
  } on FormatException {
    return;
  }
}
