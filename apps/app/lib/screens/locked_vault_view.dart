import 'package:flutter/material.dart';
import '../services/vault_provider.dart';
import '../theme/bp_theme.dart';
import '../widgets/bp_ui.dart';
import '../widgets/vault_picker.dart';

/// 锁定 / 已配对未拉取视图：先拉取加密保险库（若本地没有），再输入主密码本机解密；
/// 已启用生物识别时提供「指纹 / 面容解锁」按钮（封存主密钥 + 系统验证）。
class LockedVaultView extends StatefulWidget {
  final VaultProvider vault;
  final VoidCallback onOpenSync;
  const LockedVaultView({super.key, required this.vault, required this.onOpenSync});

  @override
  State<LockedVaultView> createState() => _LockedVaultViewState();
}

class _LockedVaultViewState extends State<LockedVaultView> {
  final _pwCtrl = TextEditingController();
  bool _visible = false;
  bool _busy = false;
  String? _error;
  String? _notice;

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (!mounted) return;
      widget.vault.refreshBiometricState();
      widget.vault.refreshRemoteVaults();
    });
  }

  @override
  void dispose() {
    _pwCtrl.dispose();
    super.dispose();
  }

  Future<void> _unlock() async {
    if (_busy) return;
    final pw = _pwCtrl.text;
    if (pw.isEmpty) {
      setState(() => _error = '请输入主密码');
      return;
    }
    setState(() {
      _busy = true;
      _error = null;
      _notice = null;
    });
    final err = await widget.vault.unlockWithPassword(pw);
    if (!mounted) return;
    setState(() {
      _busy = false;
      if (err != null) _error = err;
    });
    if (err == null) _pwCtrl.clear();
  }

  Future<void> _unlockBio() async {
    if (_busy) return;
    setState(() {
      _busy = true;
      _error = null;
      _notice = null;
    });
    final err = await widget.vault.unlockWithBiometric();
    if (!mounted) return;
    setState(() {
      _busy = false;
      if (err != null) _error = err;
    });
  }

  Future<void> _pull() async {
    if (_busy) return;
    setState(() {
      _busy = true;
      _error = null;
      _notice = null;
    });
    final err = await widget.vault.pullAndDecrypt();
    if (!mounted) return;
    setState(() {
      _busy = false;
      if (err != null) {
        _error = err;
      } else {
        _notice = widget.vault.isDecrypted ? null : '已拉取加密保险库，请输入主密码解锁';
      }
    });
  }

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    final vault = widget.vault;
    final bioReady = vault.biometricEnrolled;
    return ListView(
      padding: const EdgeInsets.fromLTRB(24, 10, 24, 24),
      children: [
        Row(
          children: [
            BpIconBox(icon: Icons.settings_outlined, size: 40, iconSize: 18, onTap: widget.onOpenSync, tooltip: '连接配置'),
            const SizedBox(width: 10),
            VaultChip(vault: vault),
            const Spacer(),
            PopupMenuButton<String>(
              icon: Icon(Icons.more_horiz, size: 22, color: c.sub),
              color: c.card,
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(18)),
              onSelected: (v) async {
                if (v == 'pull') {
                  await _pull();
                } else if (v == 'check') {
                  final ok = await vault.checkRemote();
                  if (!mounted) return;
                  setState(() => _notice = ok ? '桌面端可达' : '无法连接桌面端');
                } else if (v == 'disable_bio') {
                  await vault.disableBiometric();
                  if (mounted) setState(() {});
                }
              },
              itemBuilder: (_) => [
                const PopupMenuItem(value: 'pull', child: Text('从桌面端重新拉取')),
                const PopupMenuItem(value: 'check', child: Text('检查远端')),
                if (bioReady) const PopupMenuItem(value: 'disable_bio', child: Text('关闭指纹 / 面容解锁')),
              ],
            ),
          ],
        ),
        const SizedBox(height: 28),
        Center(
          child: Container(
            width: 72,
            height: 72,
            decoration: BoxDecoration(
              shape: BoxShape.circle,
              color: c.card,
              border: Border.all(color: c.line),
            ),
            child: Icon(Icons.lock_outline, size: 30, color: c.sub),
          ),
        ),
        const SizedBox(height: 18),
        Text('保险库已锁定', textAlign: TextAlign.center,
            style: bpSerif(context, size: 28, weight: FontWeight.w500)),
        const SizedBox(height: 6),
        Text(bioReady ? '输入主密码解锁，或点指纹图标快速解锁' : '输入主密码解锁本机保险库',
            textAlign: TextAlign.center,
            style: TextStyle(fontSize: 13, color: c.sub)),
        const SizedBox(height: 26),
        Container(
          padding: const EdgeInsets.fromLTRB(16, 12, 8, 12),
          decoration: BoxDecoration(
            color: c.card,
            borderRadius: BorderRadius.circular(20),
            border: Border.all(color: c.line),
          ),
          child: Row(
            children: [
              Icon(Icons.key_outlined, size: 17, color: c.sub2),
              const SizedBox(width: 10),
              Expanded(
                child: TextField(
                  controller: _pwCtrl,
                  obscureText: !_visible,
                  onSubmitted: (_) => _unlock(),
                  style: TextStyle(fontSize: 14, color: c.ink),
                  decoration: bpInputDecoration(context, hint: '主密码'),
                ),
              ),
              BpIconBox(
                icon: _visible ? Icons.visibility_off_outlined : Icons.visibility_outlined,
                size: 34,
                iconSize: 16,
                border: false,
                color: c.sub,
                bg: Colors.transparent,
                onTap: () => setState(() => _visible = !_visible),
                tooltip: _visible ? '隐藏' : '显示',
              ),
              if (bioReady)
                BpIconBox(
                  icon: Icons.fingerprint,
                  size: 34,
                  iconSize: 19,
                  border: false,
                  color: c.brand,
                  bg: Colors.transparent,
                  onTap: _busy ? null : _unlockBio,
                  tooltip: '指纹 / 面容解锁',
                ),
            ],
          ),
        ),
        if (_error != null) ...[
          const SizedBox(height: 10),
          Text(_error!, textAlign: TextAlign.center,
              style: TextStyle(fontSize: 12, color: c.danger, fontWeight: FontWeight.w600)),
        ],
        if (_notice != null) ...[
          const SizedBox(height: 10),
          Text(_notice!, textAlign: TextAlign.center,
              style: TextStyle(fontSize: 12, color: c.sub, fontWeight: FontWeight.w500)),
        ],
        const SizedBox(height: 16),
        FilledButton.icon(
          onPressed: _busy ? null : _unlock,
          icon: _busy
              ? SizedBox(width: 16, height: 16, child: CircularProgressIndicator(strokeWidth: 2, color: c.buttonText))
              : const Icon(Icons.lock_open, size: 19),
          label: Text(_busy ? '解锁中…' : '解锁保险库'),
        ),
      ],
    );
  }
}
