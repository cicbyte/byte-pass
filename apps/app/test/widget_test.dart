import 'package:flutter_test/flutter_test.dart';
import 'package:byte_pass_app/services/sync_service.dart';
import 'package:byte_pass_app/models/vault_models.dart';

void main() {
  test('SyncConfig fromQrData parses correctly', () {
    const uri = 'bp-sync://pair?host=192.168.1.100&port=8765&key=abc123&device=test-id';
    final config = SyncConfig.fromQrData(uri, 'mobile-1');
    expect(config, isNotNull);
    expect(config!.host, '192.168.1.100');
    expect(config.port, 8765);
    expect(config.pairingKey, 'abc123');
    expect(config.serverDeviceId, 'test-id');
  });

  test('VaultHeader parses with defaults', () {
    final json = {
      'version': 1,
      'kdf': {'algorithm': 'argon2id', 'salt': [1,2,3], 'mem_cost': 65536, 'time_cost': 3, 'parallelism': 4},
      'cipher': 'xchacha20poly1305',
      'nonce': [0,1,2],
    };
    final h = VaultHeader.fromJson(json);
    expect(h.revision, 0);
    expect(h.updatedAt, 0);
  });
}
