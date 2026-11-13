/// 生物识别快速解锁（指纹 / 面容 / 系统 PIN）
///
/// 参考桌面端 Windows Hello 的做法：主密码解锁后，把 Argon2id 派生的 32 字节
/// 主密钥用系统安全存储封存（Android Keystore / iOS Keychain）；再次解锁时先弹
/// 系统 BiometricPrompt，验证通过后取出主密钥直接解密本地 vault。
/// 生物识别本身不参与密钥派生，只是解锁封存副本的授权门槛。
library;

import 'dart:convert';

import 'package:flutter/services.dart';
import 'package:flutter_secure_storage/flutter_secure_storage.dart';
import 'package:local_auth/local_auth.dart';

class BiometricService {
  BiometricService._();

  static const _storageKey = 'bp_master_key_v1';
  static const _storage = FlutterSecureStorage(
    aOptions: AndroidOptions(encryptedSharedPreferences: true),
    iOptions: IOSOptions(accessibility: KeychainAccessibility.first_unlock_this_device),
  );
  static final _auth = LocalAuthentication();

  /// 每个保险库单独封存主密钥（不同库主密码不同，不能混用）
  static String _keyFor(String vault) => '$_storageKey:${vault.isEmpty ? 'default' : vault}';

  /// 设备是否有可用的生物识别（或有系统锁屏凭据可回退）
  static Future<bool> isAvailable() async {
    try {
      final supported = await _auth.isDeviceSupported();
      final canCheck = await _auth.canCheckBiometrics;
      if (!supported && !canCheck) return false;
      final enrolled = await _auth.getAvailableBiometrics();
      return enrolled.isNotEmpty || supported;
    } on PlatformException {
      return false;
    } catch (_) {
      return false;
    }
  }

  /// 是否已封存主密钥（可免主密码解锁）
  static Future<bool> hasEnrolledKey({String vault = ''}) async {
    try {
      final v = await _storage.read(key: _keyFor(vault));
      return v != null && v.isNotEmpty;
    } catch (_) {
      return false;
    }
  }

  /// 主密码解锁成功后调用：封存主密钥
  static Future<bool> storeKey(Uint8List key, {String vault = ''}) async {
    try {
      await _storage.write(key: _keyFor(vault), value: base64Encode(key));
      return true;
    } catch (_) {
      return false;
    }
  }

  /// 清除某库封存的密钥（取消配对 / 关闭生物解锁）
  static Future<void> clearKey({String vault = ''}) async {
    try {
      await _storage.delete(key: _keyFor(vault));
    } catch (_) {}
  }

  /// 旧版单库密钥迁移到指定库名下（升级后保留已启用的生物解锁）
  static Future<void> migrateLegacyKey(String vault) async {
    if (vault.isEmpty) return;
    try {
      final legacy = await _storage.read(key: _storageKey);
      if (legacy == null || legacy.isEmpty) return;
      final named = _keyFor(vault);
      if (await _storage.read(key: named) == null) {
        await _storage.write(key: named, value: legacy);
      }
      await _storage.delete(key: _storageKey);
    } catch (_) {}
  }

  /// 清除全部封存密钥（切换服务器 / 取消配对）
  static Future<void> clearAll() async {
    try {
      final all = await _storage.readAll();
      for (final k in all.keys) {
        if (k == _storageKey || k.startsWith('$_storageKey:')) {
          await _storage.delete(key: k);
        }
      }
    } catch (_) {}
  }

  /// 弹系统生物识别验证，通过后返回封存的主密钥；验证失败/取消返回 null
  static Future<Uint8List?> authenticateAndLoadKey({String vault = ''}) async {
    try {
      final ok = await _auth.authenticate(
        localizedReason: '验证指纹或面容以解锁保险库',
        options: const AuthenticationOptions(
          biometricOnly: false,
          stickyAuth: true,
          sensitiveTransaction: true,
        ),
      );
      if (!ok) return null;
      final v = await _storage.read(key: _keyFor(vault));
      if (v == null || v.isEmpty) return null;
      return Uint8List.fromList(base64Decode(v));
    } on PlatformException {
      return null;
    } catch (_) {
      return null;
    }
  }
}
