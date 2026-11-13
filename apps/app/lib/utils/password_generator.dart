/// 密码生成器：密码学安全随机源，可配置字符集，附熵估算
library;

import 'dart:math';

class PasswordGenerator {
  PasswordGenerator._();

  static const minLength = 8;
  static const maxLength = 40;

  static const _upper = 'ABCDEFGHJKLMNPQRSTUVWXYZ';
  static const _lower = 'abcdefghijkmnpqrstuvwxyz';
  static const _digits = '23456789';
  static const _symbols = r'!@#$%^&*-_=+?';

  /// 生成 [length] 位密码（8–40），按开关启用字符集且每类启用字符保底一个；
  /// 全部关闭时回退到四类全开。
  static String generate({
    int length = 16,
    bool upper = true,
    bool lower = true,
    bool digits = true,
    bool symbols = true,
  }) {
    final n = length.clamp(minLength, maxLength);
    if (!upper && !lower && !digits && !symbols) {
      upper = lower = digits = symbols = true;
    }
    final sets = <String>[
      if (upper) _upper,
      if (lower) _lower,
      if (digits) _digits,
      if (symbols) _symbols,
    ];
    final pool = sets.join();
    final random = Random.secure();
    final chars = [
      for (final s in sets) s[random.nextInt(s.length)],
      for (var i = sets.length; i < n; i++) pool[random.nextInt(pool.length)],
    ]..shuffle(random);
    return chars.take(n).join();
  }

  /// 估算熵值（bit）= 长度 × log2(字符池大小)
  static double entropyBits({
    int length = 16,
    bool upper = true,
    bool lower = true,
    bool digits = true,
    bool symbols = true,
  }) {
    if (!upper && !lower && !digits && !symbols) {
      upper = lower = digits = symbols = true;
    }
    final pool = (upper ? _upper.length : 0) +
        (lower ? _lower.length : 0) +
        (digits ? _digits.length : 0) +
        (symbols ? _symbols.length : 0);
    if (pool <= 0) return 0;
    return length.clamp(minLength, maxLength) * (log(pool) / ln2);
  }

  /// 强度文案（按熵值分档）
  static String strengthLabel(double bits) {
    if (bits >= 100) return '很强';
    if (bits >= 70) return '强';
    if (bits >= 45) return '中等';
    return '较弱';
  }
}
