import 'dart:convert';
import 'dart:io';

import 'package:byte_pass_app/models/vault_models.dart';
import 'package:byte_pass_app/services/crypto_service.dart';
import 'package:flutter_test/flutter_test.dart';

/// 与 Rust crates/core 兼容性测试：
/// - fixture 由 core 的 crypto::encrypt（Argon2id + XChaCha20-Poly1305）生成
/// - 移动端用同一主密码派生密钥并解密，必须还原 VaultData
void main() {
  final vector =
      jsonDecode(File('test/fixtures/core_vector.json').readAsStringSync()) as Map<String, dynamic>;
  final vault = VaultFile.fromJson(vector);

  test('主密码派生 + 解密 Rust core 生成的 vault', () async {
    final key = await CryptoService.deriveMasterKey('Test@12345678', vault.header.kdf);
    expect(key.length, 32);
    final data = await CryptoService.decryptVault(vault: vault, masterKey: key);
    expect(data.entries.length, 1);
    expect(data.entries.first.title, 'Vector Entry');
    expect(data.entries.first.password, 'P@ssw0rd!');
    expect(data.entries.first.username, 'alice');
    expect(data.entries.first.tags, ['t']);
  });

  test('错误主密码解密失败（认证标签校验）', () async {
    final key = await CryptoService.deriveMasterKey('Wrong@Password1', vault.header.kdf);
    expect(
      () => CryptoService.decryptVault(vault: vault, masterKey: key),
      throwsA(anything),
    );
  });

  test('加密后再解密可还原（随机 nonce，回传 core 兼容格式）', () async {
    final key = await CryptoService.deriveMasterKey('Test@12345678', vault.header.kdf);
    final data = await CryptoService.decryptVault(vault: vault, masterKey: key);
    final again = await CryptoService.encryptVault(
      data: data,
      masterKey: key,
      header: vault.header,
      newRevision: 6,
    );
    expect(again.header.revision, 6);
    expect(again.header.cipher, 'xchacha20poly1305');
    expect(again.header.nonce.length, 24);
    expect(again.header.nonce, isNot(equals(vault.header.nonce)));
    final restored = await CryptoService.decryptVault(vault: again, masterKey: key);
    expect(restored.entries.first.title, 'Vector Entry');
  });
}
