import 'package:flutter_test/flutter_test.dart';
import 'package:byte_pass_app/utils/password_generator.dart';
import 'package:byte_pass_app/utils/uuid.dart';

void main() {
  test('生成器：长度正确且四类字符齐备', () {
    for (var i = 0; i < 50; i++) {
      final p = PasswordGenerator.generate(length: 16);
      expect(p.length, 16);
      expect(RegExp(r'[A-Z]').hasMatch(p), true, reason: p);
      expect(RegExp(r'[a-z]').hasMatch(p), true, reason: p);
      expect(RegExp(r'[0-9]').hasMatch(p), true, reason: p);
      expect(RegExp(r'[!@#$%^&*\-_=+?]').hasMatch(p), true, reason: p);
    }
  });

  test('生成器：过短/过长长度收敛到 8/40', () {
    expect(PasswordGenerator.generate(length: 4).length, 8);
    expect(PasswordGenerator.generate(length: 100).length, 40);
  });

  test('生成器：可关闭字符集，全部关闭回退四类全开', () {
    final digitsOnly = PasswordGenerator.generate(
      length: 12,
      upper: false,
      lower: false,
      symbols: false,
    );
    expect(RegExp(r'^[0-9]+$').hasMatch(digitsOnly), true, reason: digitsOnly);
    expect(digitsOnly.length, 12);

    final fallback = PasswordGenerator.generate(
      length: 16,
      upper: false,
      lower: false,
      digits: false,
      symbols: false,
    );
    expect(RegExp(r'[A-Z]').hasMatch(fallback), true);
    expect(RegExp(r'[0-9]').hasMatch(fallback), true);
  });

  test('熵估算：24 位四类全开 >140 bit 且判「很强」', () {
    final bits = PasswordGenerator.entropyBits(length: 24);
    expect(bits, greaterThan(140));
    expect(PasswordGenerator.strengthLabel(bits), '很强');
    expect(
      PasswordGenerator.strengthLabel(
        PasswordGenerator.entropyBits(length: 8, digits: false, symbols: false),
      ),
      '较弱',
    );
  });

  test('UUID v4：格式、版本位与随机性', () {
    final id = UuidV4.generate();
    expect(
      RegExp(r'^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$')
          .hasMatch(id),
      true,
      reason: id,
    );
    final ids = {for (var i = 0; i < 100; i++) UuidV4.generate()};
    expect(ids.length, 100);
  });
}
