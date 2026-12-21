import 'package:chess_result_pair/chess_result_pair.dart';

void main() {
  for (final result in ['1-0', '0-1', '1/2-1/2', '*']) {
    print('$result → ${halfPoints(result)}');
  }
}
