import 'dart:math';
import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import '../services/sync_service.dart';
import '../services/vault_provider.dart';
import '../theme/bp_theme.dart';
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
    final c = BpColors.of(context);
    final ok = vault.status.contains('成功') || vault.status.contains('已同步');
    final bad = vault.status.contains('失败') || vault.status.contains('未');
    final color = ok ? const Color(0xFF34B36B) : bad ? c.danger : c.brand;
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
      decoration: BoxDecoration(
        color: c.card,
        borderRadius: BorderRadius.circular(18),
      ),
      child: Row(
        children: [
          Container(
            width: 10,
            height: 10,
            decoration: BoxDecoration(shape: BoxShape.circle, color: color, boxShadow: [
              BoxShadow(color: color.withValues(alpha: 0.5), blurRadius: 6),
            ]),
          ),
          const SizedBox(width: 10),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(vault.status, style: const TextStyle(fontSize: 15, fontWeight: FontWeight.w700)),
                if (vault.syncConfig != null)
                  Text(
                    '${vault.syncConfig!.host}:${vault.syncConfig!.port}',
                    style: TextStyle(fontSize: 12.5, color: c.sub, fontFamily: 'monospace'),
                  ),
              ],
            ),
          ),
          if (vault.isSyncing)
            const SizedBox(
              width: 20, height: 20, child: CircularProgressIndicator(strokeWidth: 2),
            ),
        ],
      ),
    );
  }

  Widget _pairingForm(BuildContext ctx, VaultProvider vault) {
    final c = BpColors.of(ctx);
    return Container(
      padding: const EdgeInsets.all(16),
      decoration: BoxDecoration(
        color: c.card,
        borderRadius: BorderRadius.circular(18),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          const Text('配对桌面端', style: TextStyle(fontWeight: FontWeight.w800, fontSize: 18)),
          const SizedBox(height: 4),
          Text(
            '在桌面端 设置 → 同步 中开启服务器，\n扫码或输入配对信息',
            style: TextStyle(color: c.sub, fontSize: 13),
          ),
          const SizedBox(height: 16),
          // 扫码配对（首选，品牌蓝主按钮）
          SizedBox(
            width: double.infinity,
            child: FilledButton.icon(
              style: FilledButton.styleFrom(
                backgroundColor: c.brand,
                foregroundColor: Colors.white,
              ),
              icon: const Icon(Icons.qr_code_scanner),
              label: const Text('扫码配对'),
              onPressed: () => _scan(ctx),
            ),
          ),
          const SizedBox(height: 16),
          Row(
            children: [
              Expanded(child: Divider(color: c.line)),
              Padding(
                padding: const EdgeInsets.symmetric(horizontal: 12),
                child: Text('或 手动输入', style: TextStyle(color: c.sub, fontSize: 12.5)),
              ),
              Expanded(child: Divider(color: c.line)),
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
    final c = BpColors.of(ctx);
    Widget actionRow(IconData icon, String title, String? sub, VoidCallback? onTap, {bool last = false}) {
      return Column(
        children: [
          InkWell(
            onTap: onTap,
            child: Padding(
              padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 13),
              child: Row(
                children: [
                  Icon(icon, size: 20, color: c.brand),
                  const SizedBox(width: 12),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(title, style: const TextStyle(fontSize: 15, fontWeight: FontWeight.w700)),
                        if (sub != null)
                          Text(sub, style: TextStyle(fontSize: 12.5, color: c.sub)),
                      ],
                    ),
                  ),
                  Icon(Icons.chevron_right, size: 18, color: c.sub),
                ],
              ),
            ),
          ),
          if (!last) Divider(height: 1, indent: 48, color: c.line),
        ],
      );
    }

    return Column(
      children: [
        // 统计瓦：本地 / 远端 / 待推送
        Row(
          children: [
            _statTile(ctx, '${vault.localRevision}', '本地 revision', const Color(0xFF2C8F58)),
            const SizedBox(width: 8),
            _statTile(ctx, '${vault.remoteRevision}', '远端 revision', const Color(0xFF2C8F58)),
            const SizedBox(width: 8),
            _statTile(
              ctx,
              vault.hasUnsyncedChanges ? '有' : '无',
              '待推送',
              vault.hasUnsyncedChanges ? c.danger : c.sub,
            ),
          ],
        ),
        const SizedBox(height: 12),
        // 操作卡
        Container(
          decoration: BoxDecoration(
            color: c.card,
            borderRadius: BorderRadius.circular(18),
          ),
          child: Column(
            children: [
              actionRow(
                Icons.cloud_download,
                '拉取保险库',
                vault.needsSync
                    ? '远端 revision ${vault.remoteRevision} > 本地 ${vault.localRevision}'
                    : '本地已是最新（revision ${vault.localRevision}）',
                vault.isSyncing ? null : () => _pull(ctx, vault),
              ),
              actionRow(Icons.cloud_upload, '推送保险库', '将本地 vault 推送到桌面端', vault.isSyncing ? null : () => _push(ctx, vault)),
              actionRow(Icons.refresh, '检查远端', null, () => vault.checkRemote(), last: true),
            ],
          ),
        ),
        const SizedBox(height: 16),
        // 取消配对
        GestureDetector(
          onTap: () => _confirmUnpair(ctx, vault),
          child: Container(
            height: 48,
            decoration: BoxDecoration(
              color: c.card,
              borderRadius: BorderRadius.circular(14),
            ),
            child: Row(
              mainAxisAlignment: MainAxisAlignment.center,
              children: [
                Icon(Icons.link_off, size: 18, color: c.danger),
                const SizedBox(width: 8),
                Text('取消配对', style: TextStyle(fontSize: 15, fontWeight: FontWeight.w700, color: c.danger)),
              ],
            ),
          ),
        ),
      ],
    );
  }

  /// 统计瓦（数字 + 标签）
  Widget _statTile(BuildContext ctx, String value, String label, Color color) {
    final c = BpColors.of(ctx);
    return Expanded(
      child: Container(
        padding: const EdgeInsets.symmetric(vertical: 10),
        decoration: BoxDecoration(
          color: c.card,
          borderRadius: BorderRadius.circular(12),
        ),
        child: Column(
          children: [
            Text(
              value,
              style: TextStyle(fontSize: 20, fontWeight: FontWeight.w800, fontFamily: 'monospace', color: color),
            ),
            const SizedBox(height: 2),
            Text(label, style: TextStyle(fontSize: 12.5, color: c.sub)),
          ],
        ),
      ),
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
