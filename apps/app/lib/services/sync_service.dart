library sync_service;

/// 同步客户端：与桌面端 sync_server 通信
///
/// 协议：
/// - 配对：QR 码获取 host/port/pairing_key，POST /sync/register
/// - 认证：HMAC-SHA256(pairing_key, "{method}|{path}|{timestamp}|{body_hash}")
/// - 列表：GET /sync/vaults
/// - 数据：GET /sync/vault/info|pull、PUT /sync/vault/push（?vault=名称指定库）

import 'dart:convert';
import 'package:crypto/crypto.dart' as crypto;
import 'package:http/http.dart' as http;

class SyncConfig {
  final String host;
  final int port;
  final String pairingKey; // base64url
  final String serverDeviceId;
  final String mobileDeviceId;
  /// 服务器稳定名称（同一桌面端换 IP / 重启后仍一致；用于识别同一保险库）
  final String name;

  SyncConfig({
    required this.host,
    required this.port,
    required this.pairingKey,
    required this.serverDeviceId,
    required this.mobileDeviceId,
    this.name = '',
  });

  String get baseUrl => 'http://$host:$port';

  Map<String, dynamic> toJson() => {
        'host': host,
        'port': port,
        'pairing_key': pairingKey,
        'server_device_id': serverDeviceId,
        'mobile_device_id': mobileDeviceId,
        'name': name,
      };

  factory SyncConfig.fromJson(Map<String, dynamic> json) {
    return SyncConfig(
      host: json['host'] as String,
      port: json['port'] as int,
      pairingKey: json['pairing_key'] as String,
      serverDeviceId: json['server_device_id'] as String,
      mobileDeviceId: json['mobile_device_id'] as String,
      name: json['name'] as String? ?? '',
    );
  }

  /// 解析 QR 码配对 URI（字段不完整或密钥不合法时返回 null）
  /// 格式: bp-sync://pair?host=192.168.1.100&port=8765?key=BASE64&device=UUID
  static SyncConfig? fromQrData(String uri, String mobileDeviceId) {
    const prefix = 'bp-sync://pair?';
    final trimmed = uri.trim();
    if (!trimmed.startsWith(prefix)) return null;
    final query = trimmed.substring(prefix.length);
    final params = Uri.splitQueryString(query);
    final host = params['host'] ?? '';
    final port = int.tryParse(params['port'] ?? '') ?? 0;
    final key = params['key'] ?? '';
    final device = params['device'] ?? '';
    if (host.isEmpty || port <= 0 || port > 65535 || device.isEmpty) {
      return null;
    }
    // 配对密钥是 HMAC-SHA256 密钥字节（URL-safe base64，至少 16 字节）
    try {
      final keyBytes = decodeB64UrlNoPad(key);
      if (keyBytes.length < 16) return null;
    } catch (_) {
      return null;
    }
    return SyncConfig(
      host: host,
      port: port,
      pairingKey: key,
      serverDeviceId: device,
      mobileDeviceId: mobileDeviceId,
      name: params['name'] ?? '',
    );
  }
}

/// URL-safe base64 解码，容忍缺省填充（桌面端统一以无填充格式编码密钥）
List<int> decodeB64UrlNoPad(String s) => base64Url.decode(base64Url.normalize(s));

class VaultInfo {
  final int revision;
  final String hash;
  final int size;
  final String vaultName;

  VaultInfo({
    required this.revision,
    required this.hash,
    required this.size,
    required this.vaultName,
  });
}

/// 桌面端保险库列表项
class RemoteVault {
  final String name;
  final String hint;
  const RemoteVault({required this.name, this.hint = ''});
}

/// 桌面端保险库列表 + 当前打开的库
class RemoteVaults {
  final List<RemoteVault> vaults;
  final String active;
  const RemoteVaults({required this.vaults, this.active = ''});
}

class SyncResult {
  final bool success;
  final String? error;
  final VaultInfo? info;
  final List<int>? vaultBlob;

  SyncResult({required this.success, this.error, this.info, this.vaultBlob});
}

class SyncService {
  final SyncConfig config;
  final http.Client _client = http.Client();

  SyncService(this.config);

  // ===== HMAC 签名 =====

  String _hmac(String method, String path, String timestamp, String bodyHash) {
    final key = decodeB64UrlNoPad(config.pairingKey);
    final message = '$method|$path|$timestamp|$bodyHash';
    final hmac = crypto.Hmac(crypto.sha256, key);
    final digest = hmac.convert(utf8.encode(message));
    return base64Url.encode(digest.bytes).replaceAll('=', '');
  }

  Map<String, String> _authHeaders(String method, String path, {List<int>? body}) {
    final timestamp = (DateTime.now().millisecondsSinceEpoch ~/ 1000).toString();
    String bodyHash = '';
    if (body != null && body.isNotEmpty) {
      bodyHash = base64Url.encode(crypto.sha256.convert(body).bytes).replaceAll('=', '');
    }
    final auth = _hmac(method, path, timestamp, bodyHash);
    return {
      'X-Device-Id': config.mobileDeviceId,
      'X-Timestamp': timestamp,
      'X-Auth': auth,
    };
  }

  /// 带 ?vault= 的路径；签名与请求共用同一字符串，避免编码不一致
  String _vaultPath(String base, String? vault) {
    if (vault == null || vault.isEmpty) return base;
    return '$base?vault=${Uri.encodeQueryComponent(vault)}';
  }

  // ===== API =====

  /// 检测桌面端是否可达
  Future<bool> ping() async {
    try {
      final res = await _client
          .get(Uri.parse('${config.baseUrl}/sync/info'))
          .timeout(const Duration(seconds: 5));
      return res.statusCode == 200;
    } catch (_) {
      return false;
    }
  }

  /// 获取服务器信息
  Future<Map<String, dynamic>?> getServerInfo() async {
    try {
      final res = await _client
          .get(Uri.parse('${config.baseUrl}/sync/info'))
          .timeout(const Duration(seconds: 5));
      if (res.statusCode == 200) {
        return jsonDecode(res.body) as Map<String, dynamic>;
      }
      return null;
    } catch (_) {
      return null;
    }
  }

  /// 注册设备（配对）
  Future<bool> register(String deviceName) async {
    try {
      final res = await _client
          .post(
            Uri.parse('${config.baseUrl}/sync/register'),
            headers: {
              'Content-Type': 'application/json',
              'X-Pairing-Key': config.pairingKey,
            },
            body: jsonEncode({
              'device_id': config.mobileDeviceId,
              'device_name': deviceName,
            }),
          )
          .timeout(const Duration(seconds: 10));
      return res.statusCode == 200;
    } catch (_) {
      return false;
    }
  }

  /// 桌面端保险库列表（全部库 + 当前打开）
  Future<RemoteVaults?> getVaults() async {
    try {
      const path = '/sync/vaults';
      final headers = _authHeaders('GET', path);
      final res = await _client
          .get(Uri.parse('${config.baseUrl}$path'), headers: headers)
          .timeout(const Duration(seconds: 10));
      if (res.statusCode != 200) return null;
      final data = jsonDecode(res.body) as Map<String, dynamic>;
      final list = (data['vaults'] as List? ?? [])
          .whereType<Map<String, dynamic>>()
          .map((e) => RemoteVault(
                name: e['name'] as String? ?? '',
                hint: e['hint'] as String? ?? '',
              ))
          .where((v) => v.name.isNotEmpty)
          .toList();
      return RemoteVaults(vaults: list, active: data['active'] as String? ?? '');
    } catch (_) {
      return null;
    }
  }

  /// 获取 vault 元信息（vault 为空时取桌面端当前打开的库）
  Future<VaultInfo?> getVaultInfo({String? vault}) async {
    try {
      final path = _vaultPath('/sync/vault/info', vault);
      final headers = _authHeaders('GET', path);
      final res = await _client
          .get(
            Uri.parse('${config.baseUrl}$path'),
            headers: headers,
          )
          .timeout(const Duration(seconds: 10));
      if (res.statusCode == 200) {
        final data = jsonDecode(res.body) as Map<String, dynamic>;
        return VaultInfo(
          revision: data['revision'] as int? ?? 0,
          hash: data['hash'] as String? ?? '',
          size: data['size'] as int? ?? 0,
          vaultName: data['vault_name'] as String? ?? '',
        );
      }
      return null;
    } catch (_) {
      return null;
    }
  }

  /// 拉取加密 vault（原始 .bps 文件字节）
  Future<SyncResult> pullVault({String? vault}) async {
    try {
      final path = _vaultPath('/sync/vault/pull', vault);
      final headers = _authHeaders('GET', path);
      final res = await _client
          .get(
            Uri.parse('${config.baseUrl}$path'),
            headers: headers,
          )
          .timeout(const Duration(seconds: 30));

      if (res.statusCode == 200) {
        return SyncResult(success: true, vaultBlob: res.bodyBytes);
      }
      final err = jsonDecode(res.body)['error'] ?? '未知错误';
      return SyncResult(success: false, error: err.toString());
    } catch (e) {
      return SyncResult(success: false, error: '网络错误: $e');
    }
  }

  /// 推送加密 vault
  Future<SyncResult> pushVault(List<int> vaultBlob, {String? vault}) async {
    try {
      final path = _vaultPath('/sync/vault/push', vault);
      final headers = _authHeaders('PUT', path, body: vaultBlob);
      headers['Content-Type'] = 'application/octet-stream';
      final res = await _client
          .put(
            Uri.parse('${config.baseUrl}$path'),
            headers: headers,
            body: vaultBlob,
          )
          .timeout(const Duration(seconds: 30));

      if (res.statusCode == 200) {
        return SyncResult(success: true);
      }
      final body = jsonDecode(res.body) as Map<String, dynamic>;
      return SyncResult(success: false, error: body['error']?.toString() ?? '推送失败');
    } catch (e) {
      return SyncResult(success: false, error: '网络错误: $e');
    }
  }

  void dispose() {
    _client.close();
  }
}
