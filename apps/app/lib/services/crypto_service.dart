/// vault 加解密：主密码 Argon2id 派生 + XChaCha20-Poly1305
///
/// 与 crates/core（Rust）完全一致：KDF 参数取 vault 头部 kdf（salt / mem_cost /
/// time_cost / parallelism），密文格式 = ciphertext || 16 字节 Poly1305 MAC，
/// nonce 为 24 字节 XChaCha20 nonce。主密钥只保存在内存，锁定即清除。
library;

import 'dart:convert';
import 'dart:math';
import 'dart:typed_data';

import 'package:cryptography/cryptography.dart';
import '../models/vault_models.dart';

class CryptoService {
  static final _aead = Xchacha20.poly1305Aead();
  static final _random = Random.secure();

  /// 用主密码按 vault 头部 KDF 参数派生 32 字节主密钥
  static Future<Uint8List> deriveMasterKey(String password, KdfParams kdf) async {
    final algo = Argon2id(
      parallelism: kdf.parallelism,
      memory: kdf.memCost,
      iterations: kdf.timeCost,
      hashLength: 32,
    );
    final key = await algo.deriveKey(
      secretKey: SecretKey(utf8.encode(password)),
      nonce: kdf.salt,
    );
    return Uint8List.fromList(await key.extractBytes());
  }

  /// 解密 vault（用已派生的主密钥，24 字节 nonce）
  static Future<VaultData> decryptVault({
    required VaultFile vault,
    required Uint8List masterKey,
  }) async {
    final ct = vault.ciphertext;
    if (ct.length < 16) throw const FormatException('密文长度不足');
    final encrypted = ct.sublist(0, ct.length - 16);
    final mac = Mac(ct.sublist(ct.length - 16));
    final box = SecretBox(encrypted, nonce: vault.header.nonce, mac: mac);
    final clear = await _aead.decrypt(box, secretKey: SecretKey(masterKey));
    return VaultData.fromJson(jsonDecode(utf8.decode(clear)) as Map<String, dynamic>);
  }

  /// 用主密钥加密 VaultData 为 VaultFile（每次生成全新 24 字节随机 nonce）
  static Future<VaultFile> encryptVault({
    required VaultData data,
    required Uint8List masterKey,
    required VaultHeader header,
    int? newRevision,
    List<int>? nonce24,
  }) async {
    final nonce = nonce24 ?? List<int>.generate(24, (_) => _random.nextInt(256));
    final plaintext = utf8.encode(jsonEncode(data.toJson()));
    final box = await _aead.encrypt(
      plaintext,
      secretKey: SecretKey(masterKey),
      nonce: nonce,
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
      ciphertext: [...box.cipherText, ...box.mac.bytes],
    );
  }
}
