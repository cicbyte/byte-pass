import 'dart:math';
import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import '../services/sync_service.dart';
import '../services/vault_provider.dart';
import 'pairing_scan_screen.dart';

class SyncScreen extends StatefulWidget {
  const SyncScreen({super.key});

  @override
  State<SyncScreen> createState() => _SyncScreenState();
}

class _SyncScreenState extends State<SyncScreen> {
  final _hostCtrl = TextEditingController();
  final _portCtrl = TextEditingController(text: '8765');
  final _keyCtrl = TextEditingController();
  bool _isRegistering = false;

  /// 扫码/粘贴配对串解析出的配置（含桌面端 device id）；
  /// 手动改动输入框后失效，回落到手工拼接
  SyncConfig? _pendingFromQr;
  bool _applying = false; // 程序化回填输入框时跳过 onChanged 判定

  @override
  void dispose() {
    _hostCtrl.dispose();
    _portCtrl.dispose();
    _keyCtrl.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('局域网同步')),
      body: Consumer<VaultProvider>(
        builder: (ctx, vault, _) {
          return ListView(
            padding: const EdgeInsets.all(16),
            children: [
              // 状态卡
              _statusCard(vault),
              const SizedBox(height: 16),

              // 未配对 → 配对表单
              if (vault.syncConfig == null) ...[
                _pairingForm(ctx, vault),
              ]
              // 已配对 → 同步操作
              else ...[
                _syncActions(ctx, vault),
              ],
            ],
          );
        },
      ),
    );
  }

  Widget _statusCard(VaultProvider vault) {
    final color = vault.status.contains('成功') || vault.status.contains('已同步')
        ? Colors.green
        : vault.status.contains('失败') || vault.status.contains('未')
            ? Colors.orange
            : Colors.blue;

    return Card(
      child: ListTile(
        leading: Icon(Icons.circle, color: color, size: 12),
        title: Text(vault.status),
        subtitle: vault.syncConfig != null
            ? Text('${vault.syncConfig!.host}:${vault.syncConfig!.port}')
            : null,
        trailing: vault.isSyncing
            ? const SizedBox(
                width: 20, height: 20, child: CircularProgressIndicator(strokeWidth: 2))
            : null,
      ),
    );
  }

  Widget _pairingForm(BuildContext ctx, VaultProvider vault) {
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            const Text('配对桌面端', style: TextStyle(fontWeight: FontWeight.bold, fontSize: 16)),
            const SizedBox(height: 4),
            Text(
              '在桌面端 设置 → 同步 中开启服务器，\n扫码或输入配对信息',
              style: TextStyle(color: Colors.grey.shade400, fontSize: 12),
            ),
            const SizedBox(height: 16),
            // 扫码配对（首选）
            SizedBox(
              width: double.infinity,
              child: OutlinedButton.icon(
                icon: const Icon(Icons.qr_code_scanner),
                label: const Text('扫码配对'),
                onPressed: () => _scan(ctx),
              ),
            ),
            const SizedBox(height: 16),
            Row(
              children: [
                const Expanded(child: Divider()),
                Padding(
                  padding: const EdgeInsets.symmetric(horizontal: 12),
                  child: Text('或 手动输入',
                      style: TextStyle(color: Colors.grey.shade500, fontSize: 12)),
                ),
                const Expanded(child: Divider()),
              ],
            ),
            const SizedBox(height: 16),
            TextField(
              controller: _hostCtrl,
              onChanged: (_) => _onManualChanged(),
              decoration: const InputDecoration(
                labelText: '桌面端 IP',
                hintText: '例如 192.168.1.100',
                prefixIcon: Icon(Icons.lan),
                border: OutlineInputBorder(),
              ),
              keyboardType: TextInputType.number,
            ),
            const SizedBox(height: 12),
            TextField(
              controller: _portCtrl,
              onChanged: (_) => _onManualChanged(),
              decoration: const InputDecoration(
                labelText: '端口',
                prefixIcon: Icon(Icons.numbers),
                border: OutlineInputBorder(),
              ),
              keyboardType: TextInputType.number,
            ),
            const SizedBox(height: 12),
            TextField(
              controller: _keyCtrl,
              onChanged: _onKeyChanged,
              decoration: const InputDecoration(
                labelText: '配对密钥（Base64URL）',
                hintText: '扫码自动填入，或从桌面端复制',
                helperText: '也支持直接粘贴完整配对串（bp-sync://…）',
                prefixIcon: Icon(Icons.key),
                border: OutlineInputBorder(),
              ),
            ),
            const SizedBox(height: 16),
            SizedBox(
              width: double.infinity,
              child: FilledButton.icon(
                icon: _isRegistering
                    ? const SizedBox(width: 16, height: 16,
                        child: CircularProgressIndicator(strokeWidth: 2, color: Colors.white))
                    : const Icon(Icons.link),
                label: Text(_isRegistering ? '配对中...' : '配对'),
                onPressed: _isRegistering ? null : () => _pair(ctx, vault),
              ),
            ),
          ],
        ),
      ),
    );
  }

  /// 打开扫码页，识别成功后回填表单
  Future<void> _scan(BuildContext ctx) async {
    final result = await Navigator.push<String>(
      context,
      MaterialPageRoute(builder: (_) => const PairingScanScreen()),
    );
    if (!mounted || result == null) return;
    _applyPairingData(result);
  }

  /// 解析配对串（扫码原文或粘贴的 bp-sync:// URI）并回填
  void _applyPairingData(String uri) {
    final cfg = SyncConfig.fromQrData(uri, _genDeviceId());
    if (cfg == null) {
      _snack(context, '配对码无法识别：不是 byte-pass 配对串');
      return;
    }
    _applying = true;
    _hostCtrl.text = cfg.host;
    _portCtrl.text = cfg.port.toString();
    _keyCtrl.text = cfg.pairingKey;
    _applying = false;
    setState(() => _pendingFromQr = cfg);
    _snack(context, '已识别 ${cfg.host}:${cfg.port}，点击配对');
  }

  /// 手动改动任一输入框 → 配对串解析结果作废
  void _onManualChanged() {
    if (_applying) return;
    if (_pendingFromQr != null) setState(() => _pendingFromQr = null);
  }

  /// 密钥框特殊：粘贴完整配对串时自动拆解填入三项
  void _onKeyChanged(String text) {
    if (_applying) return;
    final t = text.trim();
    if (t.startsWith('bp-sync://')) {
      _applyPairingData(t);
    } else {
      _onManualChanged();
    }
  }

  Widget _syncActions(BuildContext ctx, VaultProvider vault) {
    return Column(
      children: [
        Card(
          child: Column(
            children: [
              ListTile(
                leading: const Icon(Icons.cloud_download),
                title: const Text('拉取保险库'),
                subtitle: Text(
                  vault.needsSync
                      ? '远端 revision ${vault.remoteRevision} > 本地 ${vault.localRevision}'
                      : '本地已是最新（revision ${vault.localRevision}）',
                ),
                trailing: vault.isSyncing
                    ? const SizedBox(width: 20, height: 20,
                        child: CircularProgressIndicator(strokeWidth: 2))
                    : const Icon(Icons.chevron_right),
                onTap: vault.isSyncing ? null : () => _pull(ctx, vault),
              ),
              const Divider(height: 1),
              ListTile(
                leading: const Icon(Icons.cloud_upload),
                title: const Text('推送保险库'),
                subtitle: const Text('将本地 vault 推送到桌面端'),
                trailing: const Icon(Icons.chevron_right),
                onTap: vault.isSyncing ? null : () => _push(ctx, vault),
              ),
              const Divider(height: 1),
              ListTile(
                leading: const Icon(Icons.refresh),
                title: const Text('检查远端'),
                onTap: () => vault.checkRemote(),
              ),
            ],
          ),
        ),
        const SizedBox(height: 16),
        Card(
          child: ListTile(
            leading: Icon(Icons.link_off, color: Colors.red.shade300),
            title: Text('取消配对', style: TextStyle(color: Colors.red.shade300)),
            subtitle: const Text('删除配对信息和本地 vault 数据'),
            onTap: () => _confirmUnpair(ctx, vault),
          ),
        ),
      ],
    );
  }

  Future<void> _pair(BuildContext ctx, VaultProvider vault) async {
    // 优先用配对串解析结果（含桌面端 device id）；否则手工拼接
    SyncConfig? cfg = _pendingFromQr;
    if (cfg == null) {
      final host = _hostCtrl.text.trim();
      final port = int.tryParse(_portCtrl.text.trim()) ?? 0;
      final key = _keyCtrl.text.trim();
      if (host.isEmpty || key.isEmpty || port <= 0) {
        _snack(ctx, '请填写完整');
        return;
      }
      cfg = SyncConfig(
        host: host,
        port: port,
        pairingKey: key,
        serverDeviceId: 'desktop',
        mobileDeviceId: _genDeviceId(),
      );
    }

    setState(() => _isRegistering = true);
    await vault.saveConfig(cfg);

    // 尝试注册
    final ok = await vault.register('Android Phone');

    setState(() => _isRegistering = false);

    if (!mounted) return;
    if (ok) {
      _pendingFromQr = null;
      _snack(context, '配对成功！');
      await vault.checkRemote();
    } else {
      _snack(context, '配对失败，请检查 IP/端口/密钥');
    }
  }

  Future<void> _pull(BuildContext ctx, VaultProvider vault) async {
    final err = await vault.pullAndDecrypt();
    if (!mounted) return;
    if (err == null) {
      _snack(context, '拉取成功');
    } else {
      _snack(context, '拉取失败: $err');
    }
  }

  Future<void> _push(BuildContext ctx, VaultProvider vault) async {
    final err = await vault.pushChanges();
    if (!mounted) return;
    if (err == null) {
      _snack(context, '推送成功');
    } else {
      _snack(context, '推送失败: $err');
    }
  }

  void _confirmUnpair(BuildContext ctx, VaultProvider vault) {
    showDialog(
      context: ctx,
      builder: (dctx) => AlertDialog(
        title: const Text('取消配对'),
        content: const Text('将删除配对信息和本地 vault 数据，确定吗？'),
        actions: [
          TextButton(onPressed: () => Navigator.pop(dctx), child: const Text('取消')),
          FilledButton(
            onPressed: () {
              vault.clearAll();
              Navigator.pop(dctx);
              _snack(ctx, '已取消配对');
            },
            child: const Text('确定'),
          ),
        ],
      ),
    );
  }

  String _genDeviceId() {
    final rand = Random();
    return 'mobile-${List.generate(8, (_) => rand.nextInt(16).toRadixString(16)).join()}';
  }

  void _snack(BuildContext ctx, String msg) {
    ScaffoldMessenger.of(ctx).showSnackBar(SnackBar(content: Text(msg)));
  }
}
