import 'package:flutter_test/flutter_test.dart';
import 'package:crypto/crypto.dart' as crypto;
import 'package:byte_pass_app/services/totp_service.dart';

void main() {
  // RFC 4226/6238 附录测试密钥 "12345678901234567890" 的 Base32
  const base32Secret = 'GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ';
  // RFC 4226 附录 D：HMAC-SHA1(counter) 的 6 位 HOTP 值
  const rfc4226Vectors = {
    0: '755224',
    1: '287082',
    2: '359152',
    3: '969429',
    8: '399871',
    9: '520489',
  };

  test('纯 Base32 默认 SHA1/6 位/30s，与 RFC 4226 向量一致', () {
    final info = parseTotpSecret(base32Secret);
    expect(info, isNotNull);
    expect(info!.digits, 6);
    expect(info.period, 30);
    for (final e in rfc4226Vectors.entries) {
      final t = DateTime.fromMillisecondsSinceEpoch(e.key * 30 * 1000);
      final r = generateTotp(info, t);
      expect(r.code, e.value, reason: 'counter=${e.key}');
    }
  });

  test('RFC 6238 SHA1 t=59s 生成 8 位 94287082', () {
    final uri =
        'otpauth://totp/Test:user%40test.com?secret=$base32Secret&issuer=Test&algorithm=SHA1&digits=8&period=30';
    final info = parseTotpSecret(uri);
    expect(info!.digits, 8);
    final t = DateTime.fromMillisecondsSinceEpoch(59000);
    expect(generateTotp(info, t).code, '94287082');
  });

  test('otpauth URI 解析 algorithm/digits/period', () {
    final uri =
        'otpauth://totp/Test?secret=$base32Secret&algorithm=SHA256&digits=8&period=60';
    final info = parseTotpSecret(uri)!;
    expect(info.hash, same(crypto.sha256));
    expect(info.digits, 8);
    expect(info.period, 60);
    // 周期 60：t=59 落在 counter 0，剩余 1 秒
    final r = generateTotp(info, DateTime.fromMillisecondsSinceEpoch(59000));
    expect(r.remainingSeconds, 1);
    expect(r.code.length, 8);
  });

  test('剩余秒数按周期计算（t=0 → 剩整周期）', () {
    final info = parseTotpSecret(base32Secret)!;
    final r = generateTotp(info, DateTime.fromMillisecondsSinceEpoch(0));
    expect(r.remainingSeconds, 30);
  });

  test('hotp URI 拒绝；非法 Base32 报错；空返回 null', () {
    expect(() => parseTotpSecret('otpauth://hotp/T?secret=$base32Secret'),
        throwsFormatException);
    expect(() => parseTotpSecret('otpauth://totp/T?secret=ABC!'),
        throwsFormatException);
    expect(parseTotpSecret('  '), isNull);
  });
}
