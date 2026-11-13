import 'dart:math';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:provider/provider.dart';
import '../services/sync_service.dart';
import '../services/vault_provider.dart';
import '../theme/bp_theme.dart';
import '../widgets/bp_ui.dart';
import 'pairing_scan_screen.dart';

/// 局域网同步 / 配对页面
///
/// 有两种状态：
/// - 未配对：手动配对表单（配对串粘贴拆解、IP/端口/密钥/设备 ID、步骤卡）
/// - 已配对：状态卡、修订对比、拉取/推送/检查远端、取消配对、同步记录、安全说明
class SyncScreen extends StatefulWidget {
  final bool startScan;
  final bool embedded;
  const SyncScreen({super.key, this.startScan = false, this.embedded = false});

  @override
  State<SyncScreen> createState() => _SyncScreenState();
}

class _SyncScreenState extends State<SyncScreen> {
  final _pairStringCtrl = TextEditingController();
  final _hostCtrl = TextEditingController();
  final _portCtrl = TextEditingController(text: '8765');
  final _keyCtrl = TextEditingController();
  final _deviceCtrl = TextEditingController();
  final _serverNameCtrl = TextEditingController();
  bool _isRegistering = false;
  String? _pairError;
  bool _parsedFromString = false;
  String? _pendingDeviceId;
  bool _editing = false; // 已配对后进入编辑连接信息

  @override
  void initState() {
    super.initState();
    final cfg = context.read<VaultProvider>().syncConfig;
    if (cfg != null) {
      _hostCtrl.text = cfg.host;
      _portCtrl.text = cfg.port.toString();
      _keyCtrl.text = cfg.pairingKey;
      _deviceCtrl.text = cfg.serverDeviceId;
      _serverNameCtrl.text = cfg.name;
    }
    if (widget.startScan) {
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (mounted) _scan();
      });
    }
  }

  @override
  void dispose() {
    _pairStringCtrl.dispose();
    _hostCtrl.dispose();
    _portCtrl.dispose();
    _keyCtrl.dispose();
    _deviceCtrl.dispose();
    _serverNameCtrl.dispose();
    super.dispose();
  }

  void _snack(String msg) {
    if (!mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(msg)));
  }

  Future<void> _scan() async {
    final result = await Navigator.push<String>(
      context,
      MaterialPageRoute(builder: (_) => const PairingScanScreen()),
    );
    if (!mounted || result == null) return;
    _applyPairString(result);
    final paired = context.read<VaultProvider>().syncConfig != null;
    await _pair(deviceIdHint: _pendingDeviceId, editing: paired && _editing);
  }

  /// 解析 bp-sync:// 配对串并回填各字段
  void _applyPairString(String raw) {
    final cfg = SyncConfig.fromQrData(raw, _genDeviceId());
    if (cfg == null) {
      setState(() {
        _pairError = '配对串无法识别：不是有效的 byte-pass 配对串';
        _parsedFromString = false;
      });
      return;
    }
    setState(() {
      _pairStringCtrl.text = raw.trim();
      _hostCtrl.text = cfg.host;
      _portCtrl.text = cfg.port.toString();
      _keyCtrl.text = cfg.pairingKey;
      _deviceCtrl.text = cfg.serverDeviceId;
      _serverNameCtrl.text = cfg.name;
      _pendingDeviceId = cfg.serverDeviceId;
      _parsedFromString = true;
      _pairError = null;
    });
  }

  Future<void> _pair({String? deviceIdHint, bool editing = false}) async {
    final vault = context.read<VaultProvider>();
    final host = _hostCtrl.text.trim();
    final port = int.tryParse(_portCtrl.text.trim()) ?? 0;
    final key = _keyCtrl.text.trim();
    if (host.isEmpty || port <= 0 || port > 65535 || key.isEmpty) {
      setState(() => _pairError = '请填写完整：桌面端 IP、端口与配对密钥');
      return;
    }
    final cfg = SyncConfig(
      host: host,
      port: port,
      pairingKey: key,
      serverDeviceId: (deviceIdHint ?? _deviceCtrl.text.trim()).isEmpty
          ? 'desktop'
          : (deviceIdHint ?? _deviceCtrl.text.trim()),
      mobileDeviceId: _genDeviceId(),
      name: _serverNameCtrl.text.trim(),
    );
    setState(() {
      _isRegistering = true;
      _pairError = null;
    });
    if (editing) {
      // 编辑连接：先不覆盖旧配置，注册成功后再保存
      final old = vault.syncConfig;
      if (old == null) return;
      final newCfg = SyncConfig(
        host: host,
        port: port,
        pairingKey: key,
        serverDeviceId: (deviceIdHint ?? _deviceCtrl.text.trim()).isEmpty
            ? old.serverDeviceId
            : (deviceIdHint ?? _deviceCtrl.text.trim()),
        mobileDeviceId: old.mobileDeviceId,
        name: _serverNameCtrl.text.trim().isEmpty ? old.name : _serverNameCtrl.text.trim(),
      );
      final svc = SyncService(newCfg);
      final ok = await svc.register('Android Phone');
      svc.dispose();
      if (!mounted) return;
      setState(() => _isRegistering = false);
      if (!ok) {
        setState(() => _pairError = '配对失败 · 请检查 IP、端口或配对密钥是否正确');
        return;
      }
      if (serverIdentityChanged(old, newCfg)) {
        final confirmed = await _confirmSwitchServer();
        if (!mounted || !confirmed) return;
      }
      await vault.saveConfig(newCfg);
      setState(() {
        _editing = false;
        _parsedFromString = false;
        _pendingDeviceId = null;
      });
      _snack('已更新连接');
      await vault.checkRemote();
      return;
    }
    await vault.saveConfig(cfg);
    final ok = await vault.register('Android Phone');
    if (!mounted) return;
    setState(() => _isRegistering = false);
    if (ok) {
      setState(() {
        _parsedFromString = false;
        _pendingDeviceId = null;
      });
      _snack('配对成功');
      await vault.checkRemote();
    } else {
      setState(() => _pairError = '配对失败 · 请检查 IP、端口或配对密钥是否正确');
      vault.clearAll();
    }
  }

  /// 换服务器（密钥或设备 ID 变化）会清空本地保险库缓存，先确认
  Future<bool> _confirmSwitchServer() async {
    final c = BpColors.of(context);
    final res = await showDialog<bool>(
      context: context,
      builder: (dctx) => AlertDialog(
        title: const Text('切换服务器'),
        content: const Text('新服务器与当前桌面端不是同一实例。切换后将清空本机的保险库缓存，需重新拉取。继续吗？'),
        actions: [
          TextButton(onPressed: () => Navigator.pop(dctx, false), child: const Text('取消')),
          FilledButton(
            style: FilledButton.styleFrom(
              backgroundColor: c.danger,
              foregroundColor: Colors.white,
              minimumSize: const Size(88, 42),
            ),
            onPressed: () => Navigator.pop(dctx, true),
            child: const Text('继续切换'),
          ),
        ],
      ),
    );
    return res ?? false;
  }

  String _genDeviceId() {
    final rand = Random.secure();
    return 'mobile-${List.generate(8, (_) => rand.nextInt(16).toRadixString(16)).join()}';
  }

  @override
  Widget build(BuildContext context) {
    final body = Consumer<VaultProvider>(
      builder: (ctx, vault, _) {
        final paired = vault.syncConfig != null;
        final showForm = !paired || _editing;
        final list = ListView(
          padding: EdgeInsets.fromLTRB(widget.embedded ? 22 : 20, widget.embedded ? 16 : 8, widget.embedded ? 22 : 20, 28),
          children: [
            if (widget.embedded)
              Padding(
                padding: const EdgeInsets.only(bottom: 14),
                child: Row(
                  children: [
                    Text('同步', style: bpSerif(ctx, size: 32, weight: FontWeight.w500)),
                    const Spacer(),
                    if (showForm)
                      BpIconBox(icon: Icons.qr_code_scanner, size: 42, iconSize: 19, onTap: _scan, tooltip: '扫码配对')
                    else
                      BpIconBox(icon: Icons.edit_outlined, size: 42, iconSize: 19, onTap: () => _startEdit(vault), tooltip: '编辑连接'),
                  ],
                ),
              )
            else
              BpHeaderBar(
                title: showForm ? (paired ? '编辑连接' : '配对桌面端') : '局域网同步',
                onBack: () {
                  if (_editing) {
                    setState(() {
                      _editing = false;
                      _pairError = null;
                    });
                    _reloadFromConfig(vault);
                  } else {
                    Navigator.pop(ctx);
                  }
                },
                trailing: showForm
                    ? BpIconBox(icon: Icons.qr_code_scanner, size: 40, iconSize: 18, onTap: _scan, tooltip: '扫码配对')
                    : BpIconBox(icon: Icons.edit_outlined, size: 40, iconSize: 18, onTap: () => _startEdit(vault), tooltip: '编辑连接'),
              ),
            if (widget.embedded) const SizedBox(height: 4) else const SizedBox(height: 12),
            if (showForm)
              _pairingForm(ctx, vault, editing: paired)
            else
              _pairedView(ctx, vault),
          ],
        );
        if (widget.embedded) return SafeArea(bottom: false, child: list);
        return Scaffold(body: SafeArea(bottom: false, child: list));
      },
    );
    return body;
  }

  void _startEdit(VaultProvider vault) {
    _reloadFromConfig(vault);
    setState(() {
      _editing = true;
      _pairError = null;
      _parsedFromString = false;
    });
  }

  void _reloadFromConfig(VaultProvider vault) {
    final cfg = vault.syncConfig;
    if (cfg == null) return;
    _pairStringCtrl.clear();
    _hostCtrl.text = cfg.host;
    _portCtrl.text = cfg.port.toString();
    _keyCtrl.text = cfg.pairingKey;
    _deviceCtrl.text = cfg.serverDeviceId;
  }

  // ===== 未配对：配对表单 =====

  Widget _pairingForm(BuildContext ctx, VaultProvider vault, {bool editing = false}) {
    final c = BpColors.of(ctx);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Row(
          children: [
            BpPill(editing ? '修改连接' : '未连接', dot: true),
            const Spacer(),
            Text(editing ? '保存后立即生效' : 'LAN · 端口 8765',
                style: TextStyle(fontSize: 9.5, color: c.sub2)),
          ],
        ),
        const SizedBox(height: 12),
        // 配对串
        Container(
          padding: const EdgeInsets.fromLTRB(16, 12, 12, 12),
          decoration: BoxDecoration(
            color: c.card,
            borderRadius: BorderRadius.circular(22),
            border: Border.all(color: c.line),
          ),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text('配对串', style: TextStyle(fontSize: 10, color: c.sub2)),
              const SizedBox(height: 4),
              Row(
                children: [
                  Expanded(
                    child: TextField(
                      controller: _pairStringCtrl,
                      onChanged: (v) {
                        if (v.trim().startsWith('bp-sync://')) _applyPairString(v);
                      },
                      style: TextStyle(fontSize: 10.5, color: c.sub, fontFamily: 'monospace'),
                      decoration: bpInputDecoration(ctx, hint: 'bp-sync://192.168.1.42:8765?key=…'),
                    ),
                  ),
                  const SizedBox(width: 8),
                  GestureDetector(
                    onTap: () async {
                      final data = await Clipboard.getData('text/plain');
                      final text = data?.text ?? '';
                      if (text.trim().isNotEmpty) _applyPairString(text);
                    },
                    child: Container(
                      padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 7),
                      decoration: BoxDecoration(
                        color: c.card2,
                        borderRadius: BorderRadius.circular(999),
                      ),
                      child: Row(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          Icon(Icons.content_paste, size: 12, color: c.ink),
                          const SizedBox(width: 4),
                          Text('粘贴', style: TextStyle(fontSize: 10, fontWeight: FontWeight.w500, color: c.ink)),
                        ],
                      ),
                    ),
                  ),
                ],
              ),
            ],
          ),
        ),
        const SizedBox(height: 8),
        if (_parsedFromString)
          Padding(
            padding: const EdgeInsets.only(bottom: 8),
            child: BpStatusLine('已解析配对串'),
          ),
        if (_pairError != null)
          Container(
            margin: const EdgeInsets.only(bottom: 10),
            padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 10),
            decoration: BoxDecoration(
              color: c.dangerSoft,
              borderRadius: BorderRadius.circular(10),
            ),
            child: Row(
              children: [
                Icon(Icons.warning_amber_rounded, size: 15, color: c.danger),
                const SizedBox(width: 8),
                Expanded(
                  child: Text(_pairError!, style: TextStyle(fontSize: 10.5, fontWeight: FontWeight.w500, color: c.danger)),
                ),
              ],
            ),
          ),
        // IP + 端口
        Row(
          children: [
            Expanded(
              flex: 3,
              child: BpFieldBox(
                label: '桌面端 IP',
                child: TextField(
                  controller: _hostCtrl,
                  style: TextStyle(fontSize: 13, fontWeight: FontWeight.w500, color: c.ink),
                  keyboardType: TextInputType.number,
                  decoration: bpInputDecoration(ctx, hint: '192.168.1.42'),
                ),
              ),
            ),
            const SizedBox(width: 8),
            Expanded(
              flex: 2,
              child: BpFieldBox(
                label: '端口',
                child: TextField(
                  controller: _portCtrl,
                  style: TextStyle(fontSize: 13, fontWeight: FontWeight.w500, color: c.ink),
                  keyboardType: TextInputType.number,
                  decoration: bpInputDecoration(ctx, hint: '8765'),
                ),
              ),
            ),
          ],
        ),
        const SizedBox(height: 8),
        BpFieldBox(
          label: '配对密钥（Base64URL）',
          suffix: BpIconBox(
            icon: Icons.visibility_outlined,
            size: 28,
            iconSize: 14,
            color: c.sub2,
            bg: Colors.transparent,
            onTap: () {},
            tooltip: '配对密钥',
          ),
          child: TextField(
            controller: _keyCtrl,
            style: TextStyle(fontSize: 11.5, fontWeight: FontWeight.w500, color: c.sub, fontFamily: 'monospace'),
            decoration: bpInputDecoration(ctx, hint: '扫码自动填入，或从桌面端复制'),
          ),
        ),
        const SizedBox(height: 8),
        BpFieldBox(
          label: '服务器名称',
          suffix: Icon(Icons.badge_outlined, size: 16, color: c.brand),
          child: TextField(
            controller: _serverNameCtrl,
            style: TextStyle(fontSize: 13, fontWeight: FontWeight.w500, color: c.ink),
            decoration: bpInputDecoration(ctx, hint: '用于识别同一台桌面端，如 CICBYTE-PC'),
          ),
        ),
        const SizedBox(height: 8),
        BpFieldBox(
          label: '设备 ID（可选）',
          suffix: Icon(Icons.check_circle_outline, size: 16, color: c.brand),
          child: TextField(
            controller: _deviceCtrl,
            style: TextStyle(fontSize: 13, fontWeight: FontWeight.w500, color: c.sub),
            decoration: bpInputDecoration(ctx, hint: '自动识别'),
          ),
        ),
        const SizedBox(height: 14),
        FilledButton(
          onPressed: _isRegistering ? null : () => _pair(editing: editing),
          style: FilledButton.styleFrom(
            backgroundColor: _isRegistering ? c.card2 : c.button,
            foregroundColor: _isRegistering ? c.sub : c.buttonText,
          ),
          child: Row(
            mainAxisAlignment: MainAxisAlignment.center,
            children: [
              if (_isRegistering) ...[
                SizedBox(
                  width: 16,
                  height: 16,
                  child: CircularProgressIndicator(strokeWidth: 2, color: c.ice),
                ),
                const SizedBox(width: 8),
                const Text('配对中…'),
              ] else ...[
                const Icon(Icons.link, size: 18),
                const SizedBox(width: 8),
                Text(editing ? '保存并重新配对' : '配对'),
              ],
            ],
          ),
        ),
        if (editing) ...[
          const SizedBox(height: 10),
          OutlinedButton(
            onPressed: _isRegistering
                ? null
                : () {
                    setState(() {
                      _editing = false;
                      _pairError = null;
                    });
                    _reloadFromConfig(vault);
                  },
            child: const Text('取消'),
          ),
        ],
      ],
    );
  }

  // ===== 已配对：同步面板 =====

  Widget _pairedView(BuildContext ctx, VaultProvider vault) {
    final c = BpColors.of(ctx);
    final cfg = vault.syncConfig!;
    final localRev = vault.localRevision;
    final remoteRev = vault.remoteRevision;
    final ok = vault.status.contains('成功') || vault.status.contains('已同步') || vault.status.contains('已推送');
    final statusColor = ok ? c.brand : (vault.status.contains('失败') || vault.status.contains('无法') ? c.danger : c.ice);
    final pendingKb = (vault.pendingBytes / 1024).clamp(0, 9999);
    final kmb = pendingKb < 1 ? '<1' : pendingKb.toStringAsFixed(pendingKb < 10 ? 1 : 0);
    final deviceName = cfg.name.isNotEmpty ? cfg.name : cfg.host;
    final shownStatus = vault.status.startsWith('已配对（') ? (remoteRev == 0 ? '尚未拉取' : '已配对') : vault.status;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        // 连接卡：图标 + 名称/地址 + 状态行
        Container(
          padding: const EdgeInsets.all(16),
          decoration: BoxDecoration(
            color: c.card,
            borderRadius: BorderRadius.circular(26),
            border: Border.all(color: c.line),
          ),
          child: Column(
            children: [
              Row(
                children: [
                  Container(
                    width: 52,
                    height: 52,
                    decoration: BoxDecoration(
                      color: c.card2,
                      borderRadius: BorderRadius.circular(16),
                    ),
                    child: Icon(Icons.devices, size: 24, color: c.sub),
                  ),
                  const SizedBox(width: 12),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(deviceName,
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                            style: TextStyle(fontSize: 18, fontWeight: FontWeight.w600, color: c.ink, height: 1.2)),
                        const SizedBox(height: 2),
                        Text('${cfg.host}:${cfg.port}',
                            style: TextStyle(fontSize: 10.5, color: c.sub2, fontFamily: 'monospace')),
                      ],
                    ),
                  ),
                  BpPill('已配对', color: c.brand, bg: c.brandSoft, dot: true),
                ],
              ),
              const SizedBox(height: 10),
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 10),
                decoration: BoxDecoration(
                  color: c.card2,
                  borderRadius: BorderRadius.circular(16),
                ),
                child: Row(
                  children: [
                    Icon(
                      vault.isSyncing ? Icons.sync : Icons.check_circle_outline,
                      size: 14,
                      color: statusColor,
                    ),
                    const SizedBox(width: 7),
                    Expanded(
                      child: Text(shownStatus,
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: TextStyle(fontSize: 10.5, fontWeight: FontWeight.w500, color: c.ink)),
                    ),
                    if (vault.isSyncing)
                      SizedBox(
                        width: 13,
                        height: 13,
                        child: CircularProgressIndicator(strokeWidth: 2, color: c.ice),
                      )
                    else if (vault.lastSyncAt != null)
                      Text(_ago(vault.lastSyncAt!), style: TextStyle(fontSize: 9.5, color: c.sub2)),
                  ],
                ),
              ),
            ],
          ),
        ),
        const SizedBox(height: 12),
        // 修订卡：本地 ↔ 远端，紧凑一行数字
        Container(
          padding: const EdgeInsets.all(16),
          decoration: BoxDecoration(
            color: c.card,
            borderRadius: BorderRadius.circular(22),
            border: Border.all(color: c.line),
          ),
          child: Column(
            children: [
              Row(
                children: [
                  Expanded(child: _revBlock(ctx, '本地修订', '$localRev', align: CrossAxisAlignment.start)),
                  Container(
                    width: 32,
                    height: 32,
                    decoration: BoxDecoration(color: c.card2, shape: BoxShape.circle),
                    child: Icon(Icons.swap_horiz, size: 16, color: c.sub),
                  ),
                  Expanded(child: _revBlock(ctx, '远端修订', '$remoteRev', align: CrossAxisAlignment.end)),
                ],
              ),
              const SizedBox(height: 8),
              Row(
                children: [
                  Icon(Icons.inventory_2_outlined, size: 12, color: c.sub2),
                  const SizedBox(width: 5),
                  Text('${vault.activeEntryCount} 个条目', style: TextStyle(fontSize: 10, color: c.sub2)),
                  const Spacer(),
                  if (vault.needsSync)
                    Text('远端有新版本', style: TextStyle(fontSize: 10, fontWeight: FontWeight.w600, color: c.ice)),
                ],
              ),
              if (vault.hasUnsyncedChanges) ...[
                const SizedBox(height: 10),
                Container(
                  padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 8),
                  decoration: BoxDecoration(
                    color: c.amberSoft,
                    borderRadius: BorderRadius.circular(10),
                  ),
                  child: Row(
                    children: [
                      Container(
                        width: 6,
                        height: 6,
                        decoration: BoxDecoration(color: c.amber, shape: BoxShape.circle),
                      ),
                      const SizedBox(width: 7),
                      Expanded(
                        child: Text('${vault.pendingCount} 项本地修改待推送',
                            style: TextStyle(fontSize: 10.5, fontWeight: FontWeight.w600, color: c.amber)),
                      ),
                      Text('约 $kmb KB', style: TextStyle(fontSize: 9.5, color: c.amber)),
                    ],
                  ),
                ),
              ],
            ],
          ),
        ),
        const SizedBox(height: 12),
        // 主操作：拉取 / 推送 并排，紧凑按钮
        Row(
          children: [
            Expanded(
              child: _actionButton(
                ctx,
                icon: Icons.download,
                label: '拉取',
                onTap: vault.isSyncing ? null : () => _pull(vault),
              ),
            ),
            const SizedBox(width: 10),
            Expanded(
              child: _actionButton(
                ctx,
                icon: Icons.upload,
                label: '推送',
                primary: true,
                badge: vault.hasUnsyncedChanges ? '${vault.pendingCount}' : null,
                onTap: vault.isSyncing ? null : () => _push(vault),
              ),
            ),
          ],
        ),
        const SizedBox(height: 10),
        // 工具行：检查远端 / 修改连接 / 取消配对，紧凑列表卡
        Container(
          decoration: BoxDecoration(
            color: c.card,
            borderRadius: BorderRadius.circular(22),
            border: Border.all(color: c.line),
          ),
          child: Column(
            children: [
              _toolRow(
                ctx,
                icon: Icons.refresh,
                label: '检查远端',
                trailing: vault.lastCheckAt != null ? _ago(vault.lastCheckAt!) : '未检查',
                onTap: vault.isSyncing ? null : () => _check(vault),
              ),
              Divider(height: 1, color: c.line),
              _toolRow(
                ctx,
                icon: Icons.edit_outlined,
                label: '修改连接',
                trailing: '${cfg.host}:${cfg.port}',
                onTap: () => _startEdit(vault),
              ),
              Divider(height: 1, color: c.line),
              _toolRow(
                ctx,
                icon: Icons.link_off,
                label: '取消配对',
                danger: true,
                onTap: () => _confirmUnpair(ctx, vault),
              ),
            ],
          ),
        ),
        const SizedBox(height: 16),
        // 同步记录：紧凑时间线卡
        if (vault.syncLog.isNotEmpty) ...[
          Padding(
            padding: const EdgeInsets.only(left: 4, bottom: 6),
            child: Text('同步记录', style: TextStyle(fontSize: 10.5, fontWeight: FontWeight.w500, color: c.sub2)),
          ),
          Container(
            decoration: BoxDecoration(
              color: c.card,
              borderRadius: BorderRadius.circular(22),
              border: Border.all(color: c.line),
            ),
            child: Column(
              children: [
                for (var i = 0; i < vault.syncLog.length; i++) ...[
                  Padding(
                    padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 11),
                    child: Row(
                      children: [
                        Icon(
                          vault.syncLog[i].kind == '拉取' ? Icons.download : Icons.upload,
                          size: 14,
                          color: vault.syncLog[i].kind == '拉取' ? c.brand : c.ice,
                        ),
                        const SizedBox(width: 9),
                        Text('${vault.syncLog[i].kind}保险库',
                            style: TextStyle(fontSize: 12, fontWeight: FontWeight.w500, color: c.ink)),
                        const SizedBox(width: 6),
                        Text('rev ${vault.syncLog[i].revision}',
                            style: TextStyle(fontSize: 10.5, color: c.sub2, fontFamily: 'monospace')),
                        const Spacer(),
                        Text(_hm(vault.syncLog[i].at), style: TextStyle(fontSize: 10, color: c.sub2)),
                      ],
                    ),
                  ),
                  if (i != vault.syncLog.length - 1) Divider(height: 1, color: c.line),
                ],
              ],
            ),
          ),
        ],
      ],
    );
  }

  Widget _revBlock(BuildContext ctx, String label, String value, {CrossAxisAlignment align = CrossAxisAlignment.start}) {
    final c = BpColors.of(ctx);
    return Column(
      crossAxisAlignment: align,
      children: [
        Text(label, style: TextStyle(fontSize: 10, color: c.sub2)),
        const SizedBox(height: 2),
        Text(value,
            style: TextStyle(fontSize: 30, fontWeight: FontWeight.w600, color: c.ink, height: 1.05, fontFamily: 'monospace')),
      ],
    );
  }

  Widget _toolRow(
    BuildContext ctx, {
    required IconData icon,
    required String label,
    String? trailing,
    bool danger = false,
    VoidCallback? onTap,
  }) {
    final c = BpColors.of(ctx);
    final fg = danger ? c.danger : c.ink;
    return InkWell(
      onTap: onTap,
      borderRadius: BorderRadius.circular(22),
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 13),
        child: Row(
          children: [
            Icon(icon, size: 16, color: danger ? c.danger : c.sub),
            const SizedBox(width: 10),
            Text(label, style: TextStyle(fontSize: 12.5, fontWeight: FontWeight.w500, color: fg)),
            const Spacer(),
            if (trailing != null)
              Text(trailing, style: TextStyle(fontSize: 10, color: c.sub2))
            else if (danger)
              Text('清空本地数据', style: TextStyle(fontSize: 10, color: c.sub2))
            else
              Icon(Icons.chevron_right, size: 16, color: c.sub2),
          ],
        ),
      ),
    );
  }

  Widget _actionButton(
    BuildContext ctx, {
    required IconData icon,
    required String label,
    String? badge,
    bool primary = false,
    VoidCallback? onTap,
  }) {
    final c = BpColors.of(ctx);
    final fg = primary ? c.buttonText : c.ink;
    final bg = primary ? c.button : c.card;
    return Material(
      color: bg,
      borderRadius: BorderRadius.circular(999),
      child: InkWell(
        onTap: onTap,
        borderRadius: BorderRadius.circular(999),
        child: Ink(
          height: 48,
          padding: const EdgeInsets.symmetric(horizontal: 10),
          decoration: BoxDecoration(
            borderRadius: BorderRadius.circular(999),
            border: Border.all(color: primary ? Colors.transparent : c.line),
          ),
          child: Row(
            mainAxisAlignment: MainAxisAlignment.center,
            children: [
              Icon(icon, size: 16, color: primary ? fg : c.sub),
              const SizedBox(width: 7),
              Text(label, style: TextStyle(fontSize: 13, fontWeight: FontWeight.w600, color: fg)),
              if (badge != null) ...[
                const SizedBox(width: 6),
                Container(
                  width: 17,
                  height: 17,
                  decoration: BoxDecoration(color: c.amberSoft, shape: BoxShape.circle),
                  alignment: Alignment.center,
                  child: Text(badge,
                      style: TextStyle(fontSize: 9.5, fontWeight: FontWeight.w700, color: c.amber)),
                ),
              ],
            ],
          ),
        ),
      ),
    );
  }

  Future<void> _pull(VaultProvider vault) async {
    final wasUnlocked = vault.isDecrypted;
    final err = await vault.pullAndDecrypt();
    if (err != null) {
      _snack('拉取失败: $err');
    } else if (!wasUnlocked) {
      _snack('已拉取加密保险库，返回解锁页输入主密码');
    } else {
      _snack('拉取并解密成功');
    }
  }

  Future<void> _push(VaultProvider vault) async {
    final err = await vault.pushChanges();
    _snack(err == null ? '推送成功' : '推送失败: $err');
  }

  Future<void> _check(VaultProvider vault) async {
    final ok = await vault.checkRemote();
    if (!ok) _snack('无法连接桌面端');
  }

  void _confirmUnpair(BuildContext ctx, VaultProvider vault) {
    final c = BpColors.of(ctx);
    showDialog<void>(
      context: ctx,
      builder: (dctx) => AlertDialog(
        title: const Text('取消配对'),
        content: const Text('将删除配对信息和本地 vault 数据，确定吗？'),
        actions: [
          TextButton(onPressed: () => Navigator.pop(dctx), child: const Text('取消')),
          FilledButton(
            style: FilledButton.styleFrom(
              backgroundColor: c.danger,
              foregroundColor: Colors.white,
              minimumSize: const Size(88, 42),
            ),
            onPressed: () {
              vault.clearAll();
              Navigator.pop(dctx);
              Navigator.pop(ctx);
            },
            child: const Text('确定'),
          ),
        ],
      ),
    );
  }

  String _ago(DateTime t) {
    final d = DateTime.now().difference(t);
    if (d.inSeconds < 60) return '刚刚';
    if (d.inMinutes < 60) return '${d.inMinutes} 分钟前';
    if (d.inHours < 24) return '${d.inHours} 小时前';
    return '${d.inDays} 天前';
  }

  String _hm(DateTime t) {
    String p(int v) => v.toString().padLeft(2, '0');
    return '${p(t.hour)}:${p(t.minute)}';
  }
}
