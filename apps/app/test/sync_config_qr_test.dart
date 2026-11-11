import 'package:flutter_test/flutter_test.dart';
import 'package:byte_pass_app/services/sync_service.dart';

void main() {
  // 16 字节（22 字符无填充 URL-safe base64），满足 HMAC 密钥长度校验
  const key16 = 'QUFBQUFBQUFBQUFBQUFBQQ';
  const uri =
      'bp-sync://pair?host=192.168.1.100&port=8765&key=$key16&device=dev-uuid-1';

  test('QR 解析：完整字段全部读出', () {
    final cfg = SyncConfig.fromQrData(uri, 'mobile-abc');
    expect(cfg, isNotNull);
    expect(cfg!.host, '192.168.1.100');
    expect(cfg.port, 8765);
    expect(cfg.pairingKey, key16);
    expect(cfg.serverDeviceId, 'dev-uuid-1');
    expect(cfg.mobileDeviceId, 'mobile-abc');
    expect(cfg.baseUrl, 'http://192.168.1.100:8765');
  });

  test('QR 解析：首尾空白容忍', () {
    expect(SyncConfig.fromQrData('  $uri\n', 'm'), isNotNull);
  });

  test('QR 解析：拒绝非 bp-sync 前缀', () {
    expect(
      SyncConfig.fromQrData('http://pair?host=1.2.3.4&port=1&key=$key16&device=d', 'm'),
      isNull,
    );
  });

  test('QR 解析：拒绝非法/越界端口', () {
    for (final bad in ['abc', '0', '70000', '']) {
      final u = 'bp-sync://pair?host=1.2.3.4&port=$bad&key=$key16&device=d';
      expect(SyncConfig.fromQrData(u, 'm'), isNull, reason: 'port=$bad');
    }
  });

  test('QR 解析：拒绝过短/非法密钥', () {
    for (final bad in ['', 'QQ', '!!!not-base64###']) {
      final u = 'bp-sync://pair?host=1.2.3.4&port=8765&key=$bad&device=d';
      expect(SyncConfig.fromQrData(u, 'm'), isNull, reason: 'key=$bad');
    }
  });

  test('QR 解析：拒绝缺失 device', () {
    const u = 'bp-sync://pair?host=1.2.3.4&port=8765&key=$key16';
    expect(SyncConfig.fromQrData(u, 'm'), isNull);
  });

  test('配置序列化：toJson/fromJson 往返一致', () {
    final cfg = SyncConfig.fromQrData(uri, 'mobile-abc')!;
    final restored = SyncConfig.fromJson(cfg.toJson());
    expect(restored.host, cfg.host);
    expect(restored.port, cfg.port);
    expect(restored.pairingKey, cfg.pairingKey);
    expect(restored.serverDeviceId, cfg.serverDeviceId);
    expect(restored.mobileDeviceId, cfg.mobileDeviceId);
  });
}
