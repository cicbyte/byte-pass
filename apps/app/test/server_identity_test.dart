import 'package:flutter_test/flutter_test.dart';
import 'package:byte_pass_app/services/sync_service.dart';
import 'package:byte_pass_app/services/vault_provider.dart';

void main() {
  SyncConfig cfg({
    String host = '192.168.1.42',
    int port = 8765,
    String key = 'QUFBQUFBQUFBQUFBQUFBQQ',
    String dev = 'desktop-1',
    String name = '',
  }) =>
      SyncConfig(
        host: host,
        port: port,
        pairingKey: key,
        serverDeviceId: dev,
        mobileDeviceId: 'mobile-1',
        name: name,
      );

  test('名称一致即同一服务器（IP/端口/密钥/设备 ID 变化都保留本地库）', () {
    expect(
      serverIdentityChanged(cfg(name: 'CICBYTE-PC'), cfg(host: '10.0.2.2', name: 'CICBYTE-PC')),
      false,
    );
    expect(
      serverIdentityChanged(
        cfg(name: 'CICBYTE-PC'),
        cfg(key: 'QUFBQUFBQUFBQUFBQUFBQw', dev: 'desktop-2', name: 'CICBYTE-PC'),
      ),
      false,
    );
  });

  test('名称不同视为换服务器（清空本地库）', () {
    expect(serverIdentityChanged(cfg(name: 'PC-A'), cfg(name: 'PC-B')), true);
  });

  test('无名称（旧配对）退回按密钥/设备 ID 判断', () {
    expect(serverIdentityChanged(cfg(), cfg(host: '10.0.2.2')), false);
    expect(serverIdentityChanged(cfg(), cfg(port: 8766)), false);
    expect(serverIdentityChanged(cfg(), cfg(key: 'QUFBQUFBQUFBQUFBQUFBQw')), true);
    expect(serverIdentityChanged(cfg(), cfg(dev: 'desktop-2')), true);
  });

  test('QR 配对串解析出 name 参数并随配置持久化', () {
    const uri =
        'bp-sync://pair?host=192.168.1.100&port=8765&key=QUFBQUFBQUFBQUFBQUFBQQ&device=dev-uuid-1&name=CICBYTE-PC';
    final c = SyncConfig.fromQrData(uri, 'mobile-1');
    expect(c, isNotNull);
    expect(c!.name, 'CICBYTE-PC');
    final restored = SyncConfig.fromJson(c.toJson());
    expect(restored.name, 'CICBYTE-PC');
  });
}
