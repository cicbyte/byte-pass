library vault_provider;

/// vault 管理：多保险库缓存 + 同步 + 解密 + 条目状态
///
/// 流程：配对 → 拉取加密 vault（按库名缓存）→ 切换/选中保险库 → 派生密钥 → 本地解密 → 条目浏览

import 'dart:convert';
import 'dart:math';
import 'dart:typed_data';
import 'package:cryptography/cryptography.dart' show SecretBoxAuthenticationError;
import 'package:flutter/widgets.dart';
import 'package:shared_preferences/shared_preferences.dart';
import '../models/vault_models.dart';
import '../utils/uuid.dart';
import 'biometric_service.dart';
import 'crypto_service.dart';
import 'sync_service.dart';

class VaultProvider extends ChangeNotifier with WidgetsBindingObserver {
  SyncConfig? _syncConfig;
  SyncService? _syncService;
  VaultFile? _localVault; // 当前选中保险库的加密缓存
  final Map<String, VaultFile> _localVaults = {}; // 库名 → 加密缓存
  String _activeVaultName = '';
  List<RemoteVault> _remoteVaults = [];
  String _remoteActive = '';
  VaultInfo? _remoteInfo;
  String _status = '未连接';
  bool _isSyncing = false;

  /// 后台自动锁定：切后台超过此时长即清除解密数据
  static const backgroundLockAfter = Duration(seconds: 30);
  DateTime? _pausedAt;
  bool _dirty = false; // 本地有未推送修改（收藏等）
  int _pendingCount = 0; // 本地未推送的条目改动计数

  // 解密状态
  Uint8List? _masterKey; // 主密码派生的 32 字节主密钥（仅内存，锁定即清除）
  VaultData? _vaultData; // 解密后的条目数据
  List<Entry> _filteredEntries = [];
  String _searchQuery = '';
  bool _biometricAvailable = false;
  bool _biometricEnrolled = false;

  // 同步记录与时间
  final List<SyncLogEntry> _syncLog = [];
  DateTime? _lastSyncAt;
  DateTime? _lastCheckAt;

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
  bool get hasUnsyncedChanges => _dirty;
  int get pendingCount => _pendingCount;
  String get activeVaultName => _activeVaultName;
  List<RemoteVault> get remoteVaults => List.unmodifiable(_remoteVaults);
  String get remoteActiveVault => _remoteActive;
  bool hasCachedVault(String name) => _localVaults.containsKey(name);
  Set<String> get cachedVaultNames => _localVaults.keys.toSet();
  String get vaultName =>
      _activeVaultName.isNotEmpty ? _activeVaultName : (_remoteInfo?.vaultName ?? '');
  List<SyncLogEntry> get syncLog => List.unmodifiable(_syncLog);
  DateTime? get lastSyncAt => _lastSyncAt;
  DateTime? get lastCheckAt => _lastCheckAt;
  bool get biometricAvailable => _biometricAvailable;
  bool get biometricEnrolled => _biometricEnrolled;

  /// 当前可见条目数（非删除）
  int get activeEntryCount =>
      _vaultData?.entries.where((e) => !e.deleted).length ?? 0;

  /// 待推送修改的估算体积（字节，按 JSON UTF-8 长度）
  int get pendingBytes {
    if (_vaultData == null) return 0;
    return utf8.encode(jsonEncode(_vaultData!.toJson())).length;
  }

  void _logSync(String kind, int revision) {
    _syncLog.insert(0, SyncLogEntry(kind: kind, revision: revision, at: DateTime.now()));
    if (_syncLog.length > 10) _syncLog.removeLast();
  }

  VaultProvider() {
    WidgetsBinding.instance.addObserver(this);
    _loadConfig();
    _loadVaults();
    refreshBiometricState();
  }

  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    super.dispose();
  }

  // ===== 生命周期：后台自动锁定 =====

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    if (state == AppLifecycleState.paused) {
      _pausedAt = DateTime.now();
    } else if (state == AppLifecycleState.resumed && _pausedAt != null) {
      final away = DateTime.now().difference(_pausedAt!);
      _pausedAt = null;
      if (away >= backgroundLockAfter && isDecrypted) {
        lockLocal();
      }
    }
  }

  /// 清除解密数据回到锁定态（密文缓存与配对配置保留，可重新拉取解锁）
  void lockLocal() {
    _vaultData = null;
    _masterKey = null;
    _filteredEntries = [];
    _searchQuery = '';
    _dirty = false;
    _pendingCount = 0;
    _status = '已锁定（后台超时）';
    notifyListeners();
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
    final old = _syncConfig;
    final switched = old != null && serverIdentityChanged(old, config);
    _syncConfig = config;
    _syncService?.dispose();
    _syncService = SyncService(config);
    if (switched) {
      // 换了服务器（配对密钥或设备身份变化）：旧本地保险库与新服务器无关，
      // 必须清掉，避免把旧数据拉到/推到新服务器造成错乱。
      _localVault = null;
      _localVaults.clear();
      _activeVaultName = '';
      _remoteVaults = [];
      _remoteActive = '';
      _remoteInfo = null;
      _vaultData = null;
      _masterKey = null;
      _filteredEntries = [];
      _searchQuery = '';
      _dirty = false;
      _pendingCount = 0;
      _syncLog.clear();
      _lastSyncAt = null;
      _lastCheckAt = null;
      await BiometricService.clearAll();
      _biometricEnrolled = false;
    }
    _status = '已配对（${config.host}:${config.port}）';
    final prefs = await SharedPreferences.getInstance();
    await prefs.setString('sync_config', jsonEncode(config.toJson()));
    if (switched) {
      await prefs.remove('local_vault');
      await prefs.remove('local_vaults');
      await prefs.remove('active_vault');
    }
    notifyListeners();
  }

  Future<void> _loadVaults() async {
    final prefs = await SharedPreferences.getInstance();
    _activeVaultName = prefs.getString('active_vault') ?? '';
    final raw = prefs.getString('local_vaults');
    if (raw != null) {
      try {
        final map = jsonDecode(raw) as Map<String, dynamic>;
        for (final it in map.entries) {
          if (it.value is Map<String, dynamic>) {
            _localVaults[it.key] = VaultFile.fromJson(it.value as Map<String, dynamic>);
          }
        }
      } catch (_) {}
    }
    // 旧版单库缓存迁移到当前库名（未命名时暂存空键，拉取列表后归到桌面端当前库）
    final legacy = prefs.getString('local_vault');
    if (legacy != null) {
      try {
        final vf = VaultFile.fromJson(jsonDecode(legacy) as Map<String, dynamic>);
        _localVaults.putIfAbsent(_activeVaultName, () => vf);
        await _persistVaults();
        await prefs.remove('local_vault');
      } catch (_) {}
    }
    _localVault = _localVaults[_activeVaultName];
    if (_activeVaultName.isNotEmpty) {
      await BiometricService.migrateLegacyKey(_activeVaultName);
    }
    notifyListeners();
  }

  Future<void> _persistVaults() async {
    final prefs = await SharedPreferences.getInstance();
    final map = <String, dynamic>{
      for (final it in _localVaults.entries) it.key: it.value.toJson(),
    };
    await prefs.setString('local_vaults', jsonEncode(map));
  }

  Future<void> _saveVault(VaultFile vault, {String? name}) async {
    final key = name ?? _activeVaultName;
    _localVault = vault;
    if (key.isNotEmpty) _localVaults[key] = vault;
    await _persistVaults();
    notifyListeners();
  }

  Future<void> _setActiveVaultName(String name) async {
    if (_activeVaultName == name) return;
    _activeVaultName = name;
    _localVault = _localVaults[name];
    final prefs = await SharedPreferences.getInstance();
    await prefs.setString('active_vault', name);
  }

  // ===== 多保险库 =====

  /// 刷新桌面端保险库列表与当前打开的库
  Future<void> refreshRemoteVaults() async {
    if (_syncService == null) return;
    final remote = await _syncService!.getVaults();
    if (remote == null) return;
    _remoteVaults = remote.vaults;
    _remoteActive = remote.active;
    // 旧版未命名缓存归到桌面端当前库
    if (_activeVaultName.isEmpty && remote.active.isNotEmpty) {
      _activeVaultName = remote.active;
      if (_localVaults.containsKey('')) {
        _localVaults[remote.active] = _localVaults.remove('')!;
        await _persistVaults();
      }
      _localVault = _localVaults[remote.active];
      final prefs = await SharedPreferences.getInstance();
      await prefs.setString('active_vault', remote.active);
      await BiometricService.migrateLegacyKey(remote.active);
      await refreshBiometricState();
    }
    notifyListeners();
  }

  /// 切换当前保险库：锁定当前库，保留各库加密缓存，各用各的主密码 / 生物密钥
  Future<String?> selectVault(String name) async {
    if (name.isEmpty) return '保险库名称不能为空';
    if (name == _activeVaultName) return null;
    if (_dirty) return '当前保险库有未推送修改，请先推送后再切换';
    if (_vaultData != null) lockLocal();
    _remoteInfo = null;
    _status = '已切换至 $name';
    await _setActiveVaultName(name);
    await refreshBiometricState();
    notifyListeners();
    return null;
  }

  // ===== 同步 =====

  Future<bool> register(String deviceName) async {
    if (_syncService == null) return false;
    final ok = await _syncService!.register(deviceName);
    if (ok) {
      // 补全服务器名称（桌面端 /sync/info 返回），用于跨 IP 识别同一服务器
      final info = await _syncService!.getServerInfo();
      final remoteName = info?['server_name'] as String? ?? '';
      final cfg = _syncConfig;
      if (cfg != null && cfg.name.isEmpty && remoteName.isNotEmpty) {
        await saveConfig(SyncConfig(
          host: cfg.host,
          port: cfg.port,
          pairingKey: cfg.pairingKey,
          serverDeviceId: cfg.serverDeviceId,
          mobileDeviceId: cfg.mobileDeviceId,
          name: remoteName,
        ));
      }
    }
    _status = ok ? '配对成功' : '配对失败';
    notifyListeners();
    return ok;
  }

  Future<bool> checkRemote() async {
    if (_syncService == null) return false;
    await refreshRemoteVaults();
    final target = _activeVaultName.isEmpty ? null : _activeVaultName;
    final info = await _syncService!.getVaultInfo(vault: target);
    _lastCheckAt = DateTime.now();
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

  /// 仅拉取当前库的加密保险库并保存到本机（无需主密码）
  Future<String?> _pullEncryptedOnly() async {
    if (_syncService == null) return '未配对';
    _isSyncing = true;
    _status = '拉取中...';
    notifyListeners();

    // 未指定库（刚配对）时跟随桌面端当前打开的库；已选中某库时按该库拉取
    var target = _activeVaultName;
    if (target.isEmpty) {
      await refreshRemoteVaults();
      target = _remoteActive;
    }
    final result = await _syncService!.pullVault(vault: target.isEmpty ? null : target);
    if (!result.success || result.vaultBlob == null) {
      _isSyncing = false;
      _status = '拉取失败';
      notifyListeners();
      return result.error ?? '未知错误';
    }
    try {
      final data = jsonDecode(utf8.decode(result.vaultBlob!)) as Map<String, dynamic>;
      final vault = VaultFile.fromJson(data);
      final info = await _syncService!.getVaultInfo(vault: target.isEmpty ? null : target);
      final resolved = target.isNotEmpty ? target : (info?.vaultName ?? _remoteActive);
      if (_activeVaultName.isEmpty && resolved.isNotEmpty) {
        await _setActiveVaultName(resolved);
      }
      await _saveVault(vault, name: resolved);
      _remoteInfo = info ??
          VaultInfo(
            revision: vault.header.revision,
            hash: '',
            size: vault.ciphertext.length,
            vaultName: resolved,
          );
    } catch (e) {
      _isSyncing = false;
      _status = '解析失败';
      notifyListeners();
      return 'vault 解析失败: $e';
    }
    _isSyncing = false;
    return null;
  }

  /// 用主密码解锁当前库：必要时先拉取加密保险库，再本机 Argon2id 派生 + XChaCha20 解密
  Future<String?> unlockWithPassword(String password) async {
    if (_syncConfig == null) return '未配对';
    if (password.isEmpty) return '请输入主密码';
    // 解锁前尽量拉取远端最新密文：避免本地缓存过期/库名错位导致误报主密码错误；
    // 桌面端不可达时继续用本地缓存离线解锁。
    final pullErr = await _pullEncryptedOnly();
    if (pullErr != null && _localVault == null) return pullErr;
    final vault = _localVault!;
    _status = '派生密钥中...';
    notifyListeners();
    try {
      final key = await CryptoService.deriveMasterKey(password, vault.header.kdf);
      final data = await CryptoService.decryptVault(vault: vault, masterKey: key);
      _masterKey = key;
      _vaultData = data;
      _dirty = false;
      _pendingCount = 0;
      _applyFilter();
      _status = '已解锁（revision ${vault.header.revision}，${data.entries.where((e) => !e.deleted).length} 条）';
      if (_biometricAvailable) {
        await BiometricService.storeKey(key, vault: _activeVaultName);
        _biometricEnrolled = await BiometricService.hasEnrolledKey(vault: _activeVaultName);
      }
      notifyListeners();
      return null;
    } on SecretBoxAuthenticationError {
      _status = '解锁失败';
      notifyListeners();
      return '主密码错误，请重试';
    } catch (e) {
      _status = '解锁失败';
      notifyListeners();
      return '解锁失败: $e';
    }
  }

  /// 刷新生物识别可用性 / 当前库是否已封存主密钥
  Future<void> refreshBiometricState() async {
    final avail = await BiometricService.isAvailable();
    final enrolled = avail && await BiometricService.hasEnrolledKey(vault: _activeVaultName);
    if (avail != _biometricAvailable || enrolled != _biometricEnrolled) {
      _biometricAvailable = avail;
      _biometricEnrolled = enrolled;
      notifyListeners();
    }
  }

  /// 生物识别解锁：弹系统指纹/面容验证，通过后取出当前库封存的主密钥直接解密
  Future<String?> unlockWithBiometric() async {
    if (_syncConfig == null) return '未配对';
    if (!_biometricAvailable) return '此设备不支持生物识别';
    if (!_biometricEnrolled) return '尚未启用生物识别解锁，请先用主密码解锁';
    final pullErr = await _pullEncryptedOnly();
    if (pullErr != null && _localVault == null) return pullErr;
    final key = await BiometricService.authenticateAndLoadKey(vault: _activeVaultName);
    if (key == null) return '生物识别未通过或已取消';
    try {
      final data = await CryptoService.decryptVault(
        vault: _localVault!,
        masterKey: key,
      );
      _masterKey = key;
      _vaultData = data;
      _dirty = false;
      _pendingCount = 0;
      _applyFilter();
      _status = '已解锁（revision ${_localVault!.header.revision}，${data.entries.where((e) => !e.deleted).length} 条）';
      notifyListeners();
      return null;
    } on SecretBoxAuthenticationError {
      // 保险库已改密或密钥已失效：清掉旧封存，要求主密码
      await BiometricService.clearKey(vault: _activeVaultName);
      _biometricEnrolled = false;
      _status = '解锁失败';
      notifyListeners();
      return '生物识别密钥已失效，请用主密码解锁';
    } catch (e) {
      _status = '解锁失败';
      notifyListeners();
      return '解锁失败: $e';
    }
  }

  /// 关闭当前库的生物识别解锁（清除封存主密钥）
  Future<void> disableBiometric() async {
    await BiometricService.clearKey(vault: _activeVaultName);
    _biometricEnrolled = false;
    notifyListeners();
  }

  /// 拉取并（已解锁时）用内存主密钥重新解密
  Future<String?> pullAndDecrypt() async {
    final err = await _pullEncryptedOnly();
    if (err != null) return err;
    if (_masterKey == null) {
      _status = '已拉取（revision $localRevision），等待主密码解锁';
      notifyListeners();
      return null;
    }
    _status = '解密中...';
    notifyListeners();
    try {
      final data = await CryptoService.decryptVault(
        vault: _localVault!,
        masterKey: _masterKey!,
      );
      // 并发写保护：本地有未推送修改时合并进拉取结果，不静默丢改动
      final hadDirty = _dirty && _vaultData != null;
      _vaultData = hadDirty ? _mergeLocalInto(data) : data;
      _dirty = hadDirty;
      if (!hadDirty) _pendingCount = 0;
      _applyFilter();
      _lastSyncAt = DateTime.now();
      _logSync('拉取', localRevision);
      _status = '已同步并解密（revision $localRevision，${data.entries.where((e) => !e.deleted).length} 条）';
      notifyListeners();
      return null;
    } catch (e) {
      _status = '解密失败';
      notifyListeners();
      return 'vault 解密失败: $e';
    }
  }

  /// 拉取结果与本地未推送修改的合并（与桌面端保存合并同一规则）：
  /// 同 id 取 updatedAt 新者、单侧新增保留、分类/标签并集。
  VaultData _mergeLocalInto(VaultData pulled) {
    final local = _vaultData!;
    final entries = [...pulled.entries];
    final categories = [...pulled.categories];
    final tags = [...pulled.tags];

    for (final le in local.entries) {
      final idx = entries.indexWhere((e) => e.id == le.id);
      if (idx < 0) {
        entries.add(le); // 本地旁路新增
      } else if (le.updatedAt > entries[idx].updatedAt) {
        entries[idx] = le; // 本地编辑更新
      }
    }
    for (final c in local.categories) {
      if (!categories.contains(c)) categories.add(c);
    }
    for (final t in local.tags) {
      if (!tags.contains(t)) tags.add(t);
    }
    return VaultData(entries: entries, categories: categories, tags: tags, commonFields: pulled.commonFields);
  }

  /// 推送本地修改（需已用主密码解锁；用主密钥 + 新随机 nonce 重新加密，推回当前库）
  Future<String?> pushChanges() async {
    if (_syncService == null) return '未配对';
    if (_localVault == null) return '本地无 vault 数据';
    if (_masterKey == null || _vaultData == null) return '保险库未解锁，请先输入主密码';

    _isSyncing = true;
    _status = '推送中...';
    notifyListeners();

    try {
      final target = _activeVaultName.isEmpty ? null : _activeVaultName;
      final info = await _syncService!.getVaultInfo(vault: target);
      if (info != null) _remoteInfo = info;
      final remoteRev = info?.revision ?? 0;
      final nextRev = max(localRevision, remoteRev) + 1;
      final updatedVault = await CryptoService.encryptVault(
        data: _vaultData!,
        masterKey: _masterKey!,
        header: _localVault!.header,
        newRevision: nextRev,
      );

      final blob = utf8.encode(jsonEncode(updatedVault.toJson()));
      final result = await _syncService!.pushVault(blob, vault: target);

      _isSyncing = false;
      if (result.success) {
        _dirty = false;
        _pendingCount = 0;
        await _saveVault(updatedVault, name: _activeVaultName);
        _remoteInfo = await _syncService!.getVaultInfo(vault: target);
        _lastSyncAt = DateTime.now();
        _logSync('推送', updatedVault.header.revision);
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

  /// 全部分类（未删除条目去重排序，供筛选栏）
  List<String> get categories {
    if (_vaultData == null) return [];
    final set = _vaultData!.entries
        .where((e) => !e.deleted && e.category.isNotEmpty)
        .map((e) => e.category)
        .toSet();
    return set.toList()..sort();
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
    _dirty = true;
    _pendingCount++;
    _applyFilter();
    notifyListeners();
  }

  void removeEntry(String id) {
    if (_vaultData == null) return;
    _vaultData!.entries.removeWhere((e) => e.id == id);
    _dirty = true;
    _pendingCount++;
    _applyFilter();
    notifyListeners();
  }

  /// 软删除（移入回收站）：推进 updatedAt，保证推送合并时删除胜过旧编辑
  void softDeleteEntry(String id) {
    if (_vaultData == null) return;
    final now = DateTime.now().millisecondsSinceEpoch ~/ 1000;
    final idx = _vaultData!.entries.indexWhere((e) => e.id == id);
    if (idx < 0) return;
    _vaultData!.entries[idx] =
        _vaultData!.entries[idx].copyWith(deleted: true, updatedAt: now);
    _dirty = true;
    _pendingCount++;
    _applyFilter();
    notifyListeners();
  }

  /// 从回收站恢复（同样推进 updatedAt 压过删除时间戳）
  void restoreEntry(String id) {
    if (_vaultData == null) return;
    final now = DateTime.now().millisecondsSinceEpoch ~/ 1000;
    final idx = _vaultData!.entries.indexWhere((e) => e.id == id);
    if (idx < 0) return;
    _vaultData!.entries[idx] =
        _vaultData!.entries[idx].copyWith(deleted: false, updatedAt: now);
    _dirty = true;
    _pendingCount++;
    _applyFilter();
    notifyListeners();
  }

  /// 回收站条目（受搜索过滤，与主列表一致的检索体验）
  List<Entry> get trashEntries {
    if (_vaultData == null) return [];
    final q = _searchQuery.toLowerCase();
    return _vaultData!.entries.where((e) {
      if (!e.deleted) return false;
      if (q.isEmpty) return true;
      return e.title.toLowerCase().contains(q) ||
          e.username.toLowerCase().contains(q);
    }).toList();
  }

  /// 生成新条目 ID（UUID v4）
  String newEntryId() => UuidV4.generate();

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
    _localVaults.clear();
    _activeVaultName = '';
    _remoteVaults = [];
    _remoteActive = '';
    _remoteInfo = null;
    _vaultData = null;
    _masterKey = null;
    _filteredEntries = [];
    _syncLog.clear();
    _pendingCount = 0;
    _lastSyncAt = null;
    _lastCheckAt = null;
    _status = '未连接';
    await BiometricService.clearAll();
    _biometricEnrolled = false;
    final prefs = await SharedPreferences.getInstance();
    await prefs.remove('sync_config');
    await prefs.remove('local_vault');
    await prefs.remove('local_vaults');
    await prefs.remove('active_vault');
    notifyListeners();
  }
}


/// 一条同步操作记录（拉取 / 推送）
class SyncLogEntry {
  final String kind;
  final int revision;
  final DateTime at;

  SyncLogEntry({required this.kind, required this.revision, required this.at});
}


/// 是否换了服务器实例。
///
/// 优先看服务器名称：两边都有名称且一致 → 同一服务器（即使 IP / 端口 / 配对密钥
/// 变了，如桌面端重启、DHCP 换地址），保留本地库，拉取时按合并规则处理；
/// 名称不同或缺失时才退回比较配对密钥 / 设备 ID。
bool serverIdentityChanged(SyncConfig old, SyncConfig next) {
  if (old.name.isNotEmpty && next.name.isNotEmpty) {
    return old.name != next.name;
  }
  return old.pairingKey != next.pairingKey || old.serverDeviceId != next.serverDeviceId;
}
