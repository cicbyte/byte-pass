library vault_provider;

/// vault 管理：同步 + 解密 + 条目状态
///
/// 流程：配对 → 拉取加密 vault + 派生密钥 → 本地解密 → 条目浏览

import 'dart:convert';
import 'package:flutter/foundation.dart';
import 'package:shared_preferences/shared_preferences.dart';
import '../models/vault_models.dart';
import 'crypto_service.dart';
import 'sync_service.dart';

class VaultProvider extends ChangeNotifier {
  SyncConfig? _syncConfig;
  SyncService? _syncService;
  VaultFile? _localVault;
  VaultInfo? _remoteInfo;
  String _status = '未连接';
  bool _isSyncing = false;

  // 解密状态
  String? _subkeyB64; // base64 派生密钥（内存，不持久化）
  VaultData? _vaultData; // 解密后的条目数据
  List<Entry> _filteredEntries = [];
  String _searchQuery = '';

  // Getters
  SyncConfig? get syncConfig => _syncConfig;
  VaultFile? get localVault => _localVault;
  VaultInfo? get remoteInfo => _remoteInfo;
  String get status => _status;
  bool get isSyncing => _isSyncing;
  bool get hasVault => _localVault != null;
  bool get isDecrypted => _vaultData != null;
  VaultData? get vaultData => _vaultData;
  List<Entry> get entries => _filteredEntries;
  String get searchQuery => _searchQuery;
  int get localRevision => _localVault?.header.revision ?? 0;
  int get remoteRevision => _remoteInfo?.revision ?? 0;
  bool get needsSync => localRevision < remoteRevision;
  String get vaultName => _remoteInfo?.vaultName ?? _localVault?.header.hint ?? '';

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

  // ===== 同步 =====

  Future<bool> register(String deviceName) async {
    if (_syncService == null) return false;
    final ok = await _syncService!.register(deviceName);
    _status = ok ? '配对成功' : '配对失败';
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

  /// 拉取 + 解密（一步到位）
  Future<String?> pullAndDecrypt() async {
    if (_syncService == null) return '未配对';
    _isSyncing = true;
    _status = '拉取中...';
    notifyListeners();

    // 1. 拉取加密 vault
    final result = await _syncService!.pullVault();
    if (!result.success || result.vaultBlob == null) {
      _isSyncing = false;
      _status = '拉取失败';
      notifyListeners();
      return result.error ?? '未知错误';
    }

    // 2. 解析 VaultFile
    try {
      final json = utf8.decode(result.vaultBlob!);
      final data = jsonDecode(json) as Map<String, dynamic>;
      final vault = VaultFile.fromJson(data);
      await _saveVault(vault);
      _localVault = vault;
    } catch (e) {
      _isSyncing = false;
      _status = '解析失败';
      notifyListeners();
      return 'vault 解析失败: $e';
    }

    // 3. 获取派生密钥
    _status = '获取密钥...';
    notifyListeners();
    final keyB64 = await _syncService!.getSubkey();
    if (keyB64 == null) {
      _isSyncing = false;
      _status = '获取密钥失败（桌面端需解锁）';
      notifyListeners();
      return '无法获取派生密钥，请确认桌面端保险库已解锁';
    }

    // 4. 本地解密
    _status = '解密中...';
    notifyListeners();
    try {
      final data = await CryptoService.decryptVault(
        vault: _localVault!,
        subkeyB64: keyB64,
      );
      _vaultData = data;
      _subkeyB64 = keyB64;
      _applyFilter();
      _isSyncing = false;
      _status = '已同步并解密（revision $localRevision，${data.entries.where((e) => !e.deleted).length} 条）';
      notifyListeners();
      return null; // 成功
    } catch (e) {
      _isSyncing = false;
      _vaultData = null;
      _status = '解密失败';
      notifyListeners();
      return 'vault 解密失败: $e';
    }
  }

  /// 推送本地修改
  Future<String?> pushChanges() async {
    if (_syncService == null) return '未配对';
    if (_localVault == null) return '本地无 vault 数据';
    if (_subkeyB64 == null) return '密钥不可用，请先拉取解密';

    _isSyncing = true;
    _status = '推送中...';
    notifyListeners();

    // 用当前密钥重新加密
    try {
      final updatedVault = await CryptoService.encryptVault(
        data: _vaultData ?? VaultData(),
        subkeyB64: _subkeyB64!,
        header: _localVault!.header,
      );

      final blob = utf8.encode(jsonEncode(updatedVault.toJson()));
      final result = await _syncService!.pushVault(blob);

      _isSyncing = false;
      if (result.success) {
        await _saveVault(updatedVault);
        _remoteInfo = await _syncService!.getVaultInfo();
        _status = '已推送（revision ${updatedVault.header.revision}）';
        notifyListeners();
        return null;
      }
      _status = '推送失败';
      notifyListeners();
      return result.error ?? '推送失败';
    } catch (e) {
      _isSyncing = false;
      _status = '推送失败';
      notifyListeners();
      return '加密或推送失败: $e';
    }
  }

  // ===== 条目操作 =====

  void setSearchQuery(String query) {
    _searchQuery = query;
    _applyFilter();
    notifyListeners();
  }

  void _applyFilter() {
    if (_vaultData == null) {
      _filteredEntries = [];
      return;
    }
    final q = _searchQuery.toLowerCase();
    _filteredEntries = _vaultData!.entries.where((e) {
      if (e.deleted) return false;
      if (q.isEmpty) return true;
      return e.title.toLowerCase().contains(q) ||
          e.username.toLowerCase().contains(q) ||
          e.url.toLowerCase().contains(q) ||
          e.category.toLowerCase().contains(q);
    }).toList();
  }

  Entry? getEntryById(String id) {
    return _vaultData?.entries.where((e) => e.id == id).firstOrNull;
  }

  /// 添加或更新条目（本地修改，需 pushChanges 推送）
  void upsertEntry(Entry entry) {
    if (_vaultData == null) return;
    final idx = _vaultData!.entries.indexWhere((e) => e.id == entry.id);
    if (idx >= 0) {
      _vaultData!.entries[idx] = entry;
    } else {
      _vaultData!.entries.add(entry);
    }
    _applyFilter();
    notifyListeners();
  }

  void removeEntry(String id) {
    if (_vaultData == null) return;
    _vaultData!.entries.removeWhere((e) => e.id == id);
    _applyFilter();
    notifyListeners();
  }

  // ===== 配对管理 =====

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
    _vaultData = null;
    _subkeyB64 = null;
    _filteredEntries = [];
    _status = '未连接';
    final prefs = await SharedPreferences.getInstance();
    await prefs.remove('sync_config');
    await prefs.remove('local_vault');
    notifyListeners();
  }
}
