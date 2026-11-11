library vault_provider;

/// vault 本地管理：存储加密 blob + 同步 + 元信息
///
/// MVP 阶段：vault 以加密 JSON 存本地（SharedPreferences），
/// 解密功能待 Argon2id FFI 集成后开放。同步协议已完整可用。

import 'dart:convert';
import 'package:flutter/foundation.dart';
import 'package:shared_preferences/shared_preferences.dart';
import '../models/vault_models.dart';
import 'sync_service.dart';

class VaultProvider extends ChangeNotifier {
  SyncConfig? _syncConfig;
  SyncService? _syncService;
  VaultFile? _localVault;
  VaultInfo? _remoteInfo;
  String _status = '未连接';
  bool _isSyncing = false;

  // Getters
  SyncConfig? get syncConfig => _syncConfig;
  VaultFile? get localVault => _localVault;
  VaultInfo? get remoteInfo => _remoteInfo;
  String get status => _status;
  bool get isSyncing => _isSyncing;
  bool get hasVault => _localVault != null;
  int get localRevision => _localVault?.header.revision ?? 0;
  int get remoteRevision => _remoteInfo?.revision ?? 0;
  bool get needsSync => localRevision < remoteRevision;

  VaultProvider() {
    _loadConfig();
    _loadVault();
  }

  // ===== 持久化 =====

  Future<void> _loadConfig() async {
    final prefs = await SharedPreferences.getInstance();
    final configJson = prefs.getString('sync_config');
    if (configJson != null) {
      try {
        _syncConfig = SyncConfig.fromJson(jsonDecode(configJson));
        _syncService = SyncService(_syncConfig!);
        _status = '已配对（${_syncConfig!.host}:${_syncConfig!.port}）';
        notifyListeners();
      } catch (_) {}
    }
  }

  Future<void> saveConfig(SyncConfig config) async {
    _syncConfig = config;
    _syncService = SyncService(config);
    _status = '已配对（${config.host}:${config.port}）';
    final prefs = await SharedPreferences.getInstance();
    await prefs.setString('sync_config', jsonEncode(config.toJson()));
    notifyListeners();
  }

  Future<void> _loadVault() async {
    final prefs = await SharedPreferences.getInstance();
    final vaultJson = prefs.getString('local_vault');
    if (vaultJson != null) {
      try {
        final data = jsonDecode(vaultJson) as Map<String, dynamic>;
        _localVault = VaultFile.fromJson(data);
        notifyListeners();
      } catch (_) {}
    }
  }

  Future<void> _saveVault(VaultFile vault) async {
    _localVault = vault;
    final prefs = await SharedPreferences.getInstance();
    await prefs.setString('local_vault', jsonEncode(vault.toJson()));
    notifyListeners();
  }

  // ===== 同步操作 =====

  Future<bool> register(String deviceName) async {
    if (_syncService == null) return false;
    final ok = await _syncService!.register(deviceName);
    if (ok) {
      _status = '配对成功';
    } else {
      _status = '配对失败';
    }
    notifyListeners();
    return ok;
  }

  Future<bool> checkRemote() async {
    if (_syncService == null) return false;
    final info = await _syncService!.getVaultInfo();
    if (info != null) {
      _remoteInfo = info;
      _status = '远端 revision ${info.revision}';
      notifyListeners();
      return true;
    }
    _status = '无法连接桌面端';
    notifyListeners();
    return false;
  }

  /// 拉取：下载加密 vault 并存本地
  Future<String?> pull() async {
    if (_syncService == null) return '未配对';
    _isSyncing = true;
    _status = '拉取中...';
    notifyListeners();

    final result = await _syncService!.pullVault();
    _isSyncing = false;

    if (result.success && result.vaultBlob != null) {
      try {
        final json = utf8.decode(result.vaultBlob!);
        final data = jsonDecode(json) as Map<String, dynamic>;
        final vault = VaultFile.fromJson(data);
        await _saveVault(vault);
        _remoteInfo = await _syncService!.getVaultInfo();
        _status = '已同步（revision ${vault.header.revision}）';
        notifyListeners();
        return null; // 成功
      } catch (e) {
        _status = '解析失败';
        notifyListeners();
        return 'vault 数据解析失败: $e';
      }
    }

    _status = '拉取失败';
    notifyListeners();
    return result.error ?? '未知错误';
  }

  /// 推送：上传本地 vault 到桌面端
  Future<String?> push() async {
    if (_syncService == null) return '未配对';
    if (_localVault == null) return '本地无 vault 数据';

    _isSyncing = true;
    _status = '推送中...';
    notifyListeners();

    final blob = utf8.encode(jsonEncode(_localVault!.toJson()));
    final result = await _syncService!.pushVault(blob);
    _isSyncing = false;

    if (result.success) {
      _remoteInfo = await _syncService!.getVaultInfo();
      _status = '已推送（revision ${_localVault!.header.revision}）';
      notifyListeners();
      return null;
    }

    _status = '推送失败';
    notifyListeners();
    return result.error ?? '未知错误';
  }

  /// 手动输入配对信息（无 QR 扫描时的备选）
  void configureManual({
    required String host,
    required int port,
    required String pairingKey,
    required String serverDeviceId,
    required String mobileDeviceId,
  }) {
    final config = SyncConfig(
      host: host,
      port: port,
      pairingKey: pairingKey,
      serverDeviceId: serverDeviceId,
      mobileDeviceId: mobileDeviceId,
    );
    saveConfig(config);
  }

  void clearAll() async {
    _syncConfig = null;
    _syncService?.dispose();
    _syncService = null;
    _localVault = null;
    _remoteInfo = null;
    _status = '未连接';
    final prefs = await SharedPreferences.getInstance();
    await prefs.remove('sync_config');
    await prefs.remove('local_vault');
    notifyListeners();
  }
}
