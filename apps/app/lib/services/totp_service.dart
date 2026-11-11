/// TOTP 验证码生成（与桌面端 crates/core/commands/totp.rs 规格对齐）
///
/// 支持两种存储格式：
/// - `otpauth://totp/...` URI：完整解析 algorithm（SHA1/SHA256/SHA512）、
///   digits（6/8）、period；`otpauth://hotp/` 不支持（基于计数器，与实时
///   验证码场景不符）
/// - 纯 Base32 字符串：按业界默认 SHA1 / 6 位 / 30 秒
library;

import 'dart:typed_data';
import 'package:crypto/crypto.dart' as crypto;

class TotpInfo {
  final Uint8List secret;
  final crypto.Hash hash;
  final int digits;
  final int period;

  const TotpInfo({
    required this.secret,
    required this.hash,
    required this.digits,
    required this.period,
  });
}

class TotpResult {
  final String code;
  final int remainingSeconds;

  const TotpResult(this.code, this.remainingSeconds);
}

const _base32Alphabet = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ234567';

/// Base32 解码（RFC 4648，容忍小写、空白与填充符）
Uint8List _base32Decode(String input) {
  final clean = input.toUpperCase().replaceAll('=', '').replaceAll(RegExp(r'\s'), '');
  final bytes = <int>[];
  var buffer = 0;
  var bits = 0;
  for (final ch in clean.codeUnits) {
    final val = _base32Alphabet.indexOf(String.fromCharCode(ch));
    if (val < 0) throw const FormatException('TOTP secret 含非法 Base32 字符');
    buffer = (buffer << 5) | val;
    bits += 5;
    if (bits >= 8) {
      bits -= 8;
      bytes.add((buffer >> bits) & 0xff);
    }
  }
  return Uint8List.fromList(bytes);
}

crypto.Hash _hashByName(String name) {
  switch (name.toUpperCase()) {
    case 'SHA256':
      return crypto.sha256;
    case 'SHA512':
      return crypto.sha512;
    case 'SHA1':
    case '':
      return crypto.sha1;
    default:
      throw FormatException('不支持的 TOTP 算法: $name');
  }
}

/// 由存储的 secret 字段构建 TOTP 实例；解析失败返回 null（字段为空或非法）
TotpInfo? parseTotpSecret(String stored) {
  final trimmed = stored.trim();
  if (trimmed.isEmpty) return null;

  if (trimmed.startsWith('otpauth://')) {
    if (trimmed.startsWith('otpauth://hotp/')) {
      throw const FormatException('仅支持 otpauth://totp/ 格式的 URI');
    }
    final uri = Uri.parse(trimmed);
    final secretStr = uri.queryParameters['secret'];
    if (secretStr == null || secretStr.isEmpty) {
      throw const FormatException('otpauth URI 缺少 secret 参数');
    }
    return TotpInfo(
      secret: _base32Decode(secretStr),
      hash: _hashByName(uri.queryParameters['algorithm'] ?? 'SHA1'),
      digits: int.tryParse(uri.queryParameters['digits'] ?? '') ?? 6,
      period: int.tryParse(uri.queryParameters['period'] ?? '') ?? 30,
    );
  }

  return TotpInfo(
    secret: _base32Decode(trimmed),
    hash: crypto.sha1,
    digits: 6,
    period: 30,
  );
}

/// RFC 4226 动态截断 → 指定位数十进制码
String _hotp(TotpInfo info, int counter) {
  final msg = Uint8List(8);
  var c = counter;
  for (var i = 7; i >= 0; i--) {
    msg[i] = c & 0xff;
    c >>= 8;
  }
  final hmac = crypto.Hmac(info.hash, info.secret).convert(msg).bytes;
  final offset = hmac.last & 0x0f;
  final bin = ((hmac[offset] & 0x7f) << 24) |
      (hmac[offset + 1] << 16) |
      (hmac[offset + 2] << 8) |
      hmac[offset + 3];
  return (bin % _pow10(info.digits)).toString().padLeft(info.digits, '0');
}

int _pow10(int n) {
  var v = 1;
  for (var i = 0; i < n; i++) {
    v *= 10;
  }
  return v;
}

/// 生成当前验证码与剩余秒数（兼容非 30 秒周期）
TotpResult generateTotp(TotpInfo info, [DateTime? now]) {
  final ts = (now ?? DateTime.now()).millisecondsSinceEpoch ~/ 1000;
  final counter = ts ~/ info.period;
  final remaining = info.period - (ts % info.period);
  return TotpResult(_hotp(info, counter), remaining);
}
