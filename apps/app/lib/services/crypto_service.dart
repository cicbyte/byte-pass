library crypto_service;

/// vault 解密/加密（简化版：桌面端返回 HChaCha20 子密钥，
/// 移动端用标准 ChaCha20-Poly1305 + 12 字节 nonce）

import 'dart:convert';
import 'package:cryptography/cryptography.dart';
import '../models/vault_models.dart';

class CryptoService {
  /// 标准 ChaCha20-Poly1305 AEAD
  static final _aead = Chacha20.poly1305Aead();

  /// 解密 vault：用桌面端提供的 HChaCha20 子密钥
  static Future<VaultData> decryptVault({
    required VaultFile vault,
    required String subkeyB64,
  }) async {
    final subkey = base64.decode(subkeyB64);
    final nonce24 = vault.header.nonce;

    // 12 字节 nonce：4 零 + nonce[16:24]
    final nonce12 = List<int>.filled(12, 0);
    nonce12.setRange(4, 12, nonce24.sublist(16, 24));

    // 分离密文和 MAC
    final ct = vault.ciphertext;
    final mac = ct.sublist(ct.length - 16);
    final encrypted = ct.sublist(0, ct.length - 16);

    final secretBox = SecretBox(encrypted, nonce: nonce12, mac: Mac(mac));
    final clearText = await _aead.decrypt(
      secretBox,
      secretKey: SecretKey(subkey),
    );

    final json = utf8.decode(clearText);
    return VaultData.fromJson(jsonDecode(json) as Map<String, dynamic>);
  }

  /// 加密 VaultData 为 VaultFile
  ///
  /// [nonce24]：每次推送必须传全新随机 24 字节 nonce（并配对 getSubkey(nonce16)
  /// 派生的子密钥），杜绝同 key 同 nonce 重用；缺省沿用 header.nonce 仅为兼容。
  static Future<VaultFile> encryptVault({
    required VaultData data,
    required String subkeyB64,
    required VaultHeader header,
    int? newRevision,
    List<int>? nonce24,
  }) async {
    final subkey = base64.decode(subkeyB64);
    final plaintext = utf8.encode(jsonEncode(data.toJson()));
    final nonce = nonce24 ?? header.nonce;

    final nonce12 = List<int>.filled(12, 0);
    nonce12.setRange(4, 12, nonce.sublist(16, 24));

    final secretBox = await _aead.encrypt(
      plaintext,
      nonce: nonce12,
      secretKey: SecretKey(subkey),
    );

    return VaultFile(
      header: VaultHeader(
        version: header.version,
        revision: newRevision ?? header.revision + 1,
        updatedAt: DateTime.now().millisecondsSinceEpoch ~/ 1000,
        kdf: header.kdf,
        cipher: 'xchacha20poly1305',
        nonce: List<int>.from(nonce),
        hint: header.hint,
      ),
      ciphertext: [...secretBox.cipherText, ...secretBox.mac.bytes],
    );
  }
}
