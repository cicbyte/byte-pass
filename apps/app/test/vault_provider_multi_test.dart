import 'dart:convert';

import 'package:byte_pass_app/services/sync_service.dart';
import 'package:byte_pass_app/services/vault_provider.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shared_preferences/shared_preferences.dart';

Map<String, dynamic> _vaultJson(int revision) => {
      'header': {
        'version': 1,
        'revision': revision,
        'updated_at': 0,
        'kdf': {
          'algorithm': 'argon2id',
          'salt': [1, 2, 3, 4],
          'mem_cost': 65536,
          'time_cost': 3,
          'parallelism': 4,
        },
        'cipher': 'xchacha20poly1305',
        'nonce': List<int>.filled(24, 1),
        'hint': '',
      },
      'ciphertext': [9, 8, 7],
    };

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  test('多保险库缓存迁移与切换：各库保留各自缓存', () async {
    SharedPreferences.setMockInitialValues({
      'local_vault': jsonEncode(_vaultJson(3)),
      'active_vault': 'uittest',
    });
    final v = VaultProvider();
    // 等 _loadConfig/_loadVaults 异步完成
    await Future<void>.delayed(const Duration(milliseconds: 20));

    expect(v.activeVaultName, 'uittest');
    expect(v.hasCachedVault('uittest'), isTrue);
    expect(v.localRevision, 3);

    // 切换到未缓存库：当前未解锁，accept；切到新库后无本地缓存
    final err = await v.selectVault('work');
    expect(err, isNull);
    expect(v.activeVaultName, 'work');
    expect(v.hasCachedVault('work'), isFalse);
    expect(v.localVault, isNull);

    // 切回已缓存库：恢复该库加密缓存
    final err2 = await v.selectVault('uittest');
    expect(err2, isNull);
    expect(v.activeVaultName, 'uittest');
    expect(v.localVault, isNotNull);
    expect(v.localRevision, 3);
  });

  test('saveConfig 换服务器清空全部库缓存', () async {
    SharedPreferences.setMockInitialValues({
      'local_vault': jsonEncode(_vaultJson(5)),
      'active_vault': 'uittest',
      'sync_config': jsonEncode({
        'host': '1.1.1.1',
        'port': 8765,
        'pairing_key': 'aaaaaaaaaaaaaaaaaaaaaa',
        'server_device_id': 'dev-a',
        'mobile_device_id': 'mobile-1',
        'name': 'HOST-A',
      }),
    });
    final v = VaultProvider();
    await Future<void>.delayed(const Duration(milliseconds: 20));
    expect(v.hasCachedVault('uittest'), isTrue);

    await v.saveConfig(SyncConfig(
      host: '2.2.2.2',
      port: 8765,
      pairingKey: 'bbbbbbbbbbbbbbbbbbbbbb',
      serverDeviceId: 'dev-b',
      mobileDeviceId: 'mobile-1',
      name: 'HOST-B',
    ));

    expect(v.hasCachedVault('uittest'), isFalse);
    expect(v.localVault, isNull);
    expect(v.activeVaultName, isEmpty);
  });
}
