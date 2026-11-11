/// 密码生成器：密码学安全随机源，保证至少含四类字符各一个
library;

import 'dart:math';

class PasswordGenerator {
  PasswordGenerator._();

  static const _upper = 'ABCDEFGHJKLMNPQRSTUVWXYZ';
  static const _lower = 'abcdefghijkmnpqrstuvwxyz';
  static const _digits = '23456789';
  static const _symbols = r'!@#$%^&*-_=+?';

  /// 生成 [length] 位密码（至少 8）：大小写/数字/符号各保底一个，其余全池随机
  static String generate({int length = 16}) {
    final n = length < 8 ? 8 : length;
    final random = Random.secure();
    final pool = _upper + _lower + _digits + _symbols;

    // 每类先取一个，再从全池补齐，最后洗牌打散位置
    final chars = [
      _upper[random.nextInt(_upper.length)],
      _lower[random.nextInt(_lower.length)],
      _digits[random.nextInt(_digits.length)],
      _symbols[random.nextInt(_symbols.length)],
      for (var i = 4; i < n; i++) pool[random.nextInt(pool.length)],
    ]..shuffle(random);

    return chars.join();
  }
}
