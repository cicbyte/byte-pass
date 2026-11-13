import 'dart:async';
import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import '../models/vault_models.dart';
import '../services/totp_service.dart';
import '../services/vault_provider.dart';
import '../theme/bp_theme.dart';
import '../utils/clipboard_guard.dart';
import '../widgets/bp_ui.dart';
import 'entry_edit_screen.dart';
import 'home_screen.dart' show BpSiteIcon;

/// 条目详情：对齐 Pencil 原型 —— 顶部返回/收藏、标题与分类标签、
/// 用户名/密码卡片行、大号 TOTP 验证码舞台、TOTP 密钥、标签、备注、时间、底部双按钮。
class EntryDetailScreen extends StatelessWidget {
  final String entryId;

  const EntryDetailScreen({super.key, required this.entryId});

  @override
  Widget build(BuildContext context) {
    return Consumer<VaultProvider>(
      builder: (ctx, vault, _) {
        final entry = vault.getEntryById(entryId);
        if (entry == null) {
          return _MissingView(onBack: () => Navigator.pop(ctx));
        }
        return Scaffold(
          body: SafeArea(
            bottom: false,
            child: Column(
              children: [
                Expanded(
                  child: ListView(
                    padding: const EdgeInsets.fromLTRB(20, 8, 20, 24),
                    children: [
                      BpHeaderBar(
                        title: '条目详情',
                        onBack: () => Navigator.pop(ctx),
                        trailing: _favButton(ctx, vault, entry),
                      ),
                      const SizedBox(height: 14),
                      _hero(ctx, entry),
                      const SizedBox(height: 14),
                      if (entry.username.isNotEmpty) ...[
                        _fieldCard(
                          ctx,
                          icon: Icons.person_outline,
                          label: '用户名',
                          value: entry.username,
                          onCopy: () => _copyWithGuard(ctx, '用户名', entry.username),
                        ),
                        const SizedBox(height: 10),
                      ],
                      if (entry.password.isNotEmpty) ...[
                        _PasswordCard(entry: entry, onCopy: () => _copyWithGuard(ctx, '密码', entry.password)),
                        const SizedBox(height: 10),
                      ],
                      if (entry.totpSecret.isNotEmpty) ...[
                        _TotpCard(secret: entry.totpSecret),
                        const SizedBox(height: 10),
                        _SecretRow(
                          secret: _displaySecret(entry.totpSecret),
                          onCopy: () => _copyWithGuard(ctx, 'TOTP 密钥', entry.totpSecret),
                        ),
                        const SizedBox(height: 10),
                      ],
                      if (entry.url.isNotEmpty && entry.username.isEmpty) ...[
                        _fieldCard(
                          ctx,
                          icon: Icons.link,
                          label: '网址',
                          value: entry.url,
                          onCopy: () => _copyWithGuard(ctx, '网址', entry.url),
                        ),
                        const SizedBox(height: 10),
                      ],
                      if (entry.tags.isNotEmpty) _tagsRow(ctx, entry.tags),
                      if (entry.note.isNotEmpty) ...[
                        const SizedBox(height: 10),
                        _noteCard(ctx, entry.note),
                      ],
                      const SizedBox(height: 14),
                      _timeRow(ctx, entry),
                    ],
                  ),
                ),
                _bottomActions(ctx, vault, entry),
              ],
            ),
          ),
        );
      },
    );
  }

  Widget _favButton(BuildContext ctx, VaultProvider vault, Entry entry) {
    final c = BpColors.of(ctx);
    return BpIconBox(
      icon: entry.favorite ? Icons.star : Icons.star_border,
      color: entry.favorite ? c.ice : c.ice,
      bg: entry.favorite ? c.iceSoft : c.card2,
      onTap: () => vault.upsertEntry(entry.copyWith(
        favorite: !entry.favorite,
        updatedAt: DateTime.now().millisecondsSinceEpoch ~/ 1000,
      )),
      tooltip: entry.favorite ? '取消收藏' : '收藏',
    );
  }

  Widget _hero(BuildContext ctx, Entry entry) {
    final c = BpColors.of(ctx);
    final title = entry.title.isEmpty ? '未命名' : entry.title;
    return Row(
      children: [
        BpSiteIcon(title: title, url: entry.url, size: 56, iconSize: 28),
        const SizedBox(width: 12),
        Expanded(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(
                title,
                style: TextStyle(fontSize: 26, fontWeight: FontWeight.w700, color: c.ink, height: 1.2),
              ),
              const SizedBox(height: 6),
              Wrap(
                spacing: 6,
                runSpacing: 4,
                children: [
                  if (entry.category.isNotEmpty)
                    Container(
                      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
                      decoration: BoxDecoration(color: c.card2, borderRadius: BorderRadius.circular(999)),
                      child: Text(entry.category,
                          style: TextStyle(fontSize: 11, fontWeight: FontWeight.w500, color: c.sub)),
                    ),
                  if (entry.url.isNotEmpty)
                    Container(
                      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
                      decoration: BoxDecoration(color: c.card2, borderRadius: BorderRadius.circular(999)),
                      child: Row(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          Text(_hostOf(entry.url),
                              style: TextStyle(fontSize: 9.5, fontWeight: FontWeight.w500, color: c.sub)),
                          const SizedBox(width: 4),
                          Icon(Icons.open_in_new, size: 10, color: c.sub2),
                        ],
                      ),
                    ),
                ],
              ),
            ],
          ),
        ),
      ],
    );
  }

  Widget _fieldCard(
    BuildContext ctx, {
    required IconData icon,
    required String label,
    required String value,
    required VoidCallback onCopy,
  }) {
    final c = BpColors.of(ctx);
    return Container(
      padding: const EdgeInsets.fromLTRB(16, 14, 12, 14),
      decoration: BoxDecoration(
        color: c.card,
        borderRadius: BorderRadius.circular(22),
        border: Border.all(color: c.line),
      ),
      child: Row(
        children: [
          Icon(icon, size: 19, color: c.sub),
          const SizedBox(width: 12),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(label, style: TextStyle(fontSize: 10, color: c.sub2)),
                const SizedBox(height: 2),
                SelectableText(value,
                    style: TextStyle(fontSize: 14.5, fontWeight: FontWeight.w600, color: c.ink)),
              ],
            ),
          ),
          BpIconBox(
            icon: Icons.copy_rounded,
            size: 34,
            iconSize: 15,
            color: c.sub,
            onTap: onCopy,
            tooltip: '复制',
          ),
        ],
      ),
    );
  }

  Widget _tagsRow(BuildContext ctx, List<String> tags) {
    final c = BpColors.of(ctx);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text('标签', style: TextStyle(fontSize: 10.5, color: c.sub2)),
        const SizedBox(height: 6),
        Wrap(
          spacing: 6,
          runSpacing: 6,
          children: [
            for (final t in tags)
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 6),
                decoration: BoxDecoration(
                  color: c.card2,
                  borderRadius: BorderRadius.circular(999),
                ),
                child: Text('# $t', style: TextStyle(fontSize: 10.5, fontWeight: FontWeight.w500, color: c.sub)),
              ),
          ],
        ),
      ],
    );
  }

  Widget _noteCard(BuildContext ctx, String note) {
    final c = BpColors.of(ctx);
    return Container(
      width: double.infinity,
      padding: const EdgeInsets.all(16),
      decoration: BoxDecoration(
        color: c.card,
        borderRadius: BorderRadius.circular(22),
        border: Border.all(color: c.line),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text('备注', style: TextStyle(fontSize: 10, color: c.sub2)),
          const SizedBox(height: 6),
          SelectableText(note, style: TextStyle(fontSize: 12, height: 1.6, color: c.sub)),
        ],
      ),
    );
  }

  Widget _timeRow(BuildContext ctx, Entry entry) {
    final c = BpColors.of(ctx);
    return Row(
      children: [
        Expanded(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text('创建时间', style: TextStyle(fontSize: 9.5, color: c.sub2)),
              const SizedBox(height: 2),
              Text(_fmtDate(entry.createdAt, withTime: false),
                  style: TextStyle(fontSize: 10.5, color: c.sub)),
            ],
          ),
        ),
        Expanded(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.end,
            children: [
              Text('更新时间', style: TextStyle(fontSize: 9.5, color: c.sub2)),
              const SizedBox(height: 2),
              Text(_fmtDate(entry.updatedAt, withTime: true),
                  style: TextStyle(fontSize: 10.5, color: c.sub)),
            ],
          ),
        ),
      ],
    );
  }

  Widget _bottomActions(BuildContext ctx, VaultProvider vault, Entry entry) {
    final c = BpColors.of(ctx);
    return Padding(
      padding: const EdgeInsets.fromLTRB(20, 10, 20, 24),
      child: Row(
        children: [
          Expanded(
            flex: 3,
            child: FilledButton.icon(
              onPressed: () => Navigator.push(
                ctx,
                MaterialPageRoute(builder: (_) => EntryEditScreen(entry: entry)),
              ),
              icon: const Icon(Icons.edit_outlined, size: 17),
              label: const Text('编辑'),
            ),
          ),
          const SizedBox(width: 10),
          Expanded(
            flex: 2,
            child: GestureDetector(
              onTap: () => _confirmDelete(ctx, vault, entry),
              child: Container(
                height: 52,
                decoration: BoxDecoration(
                  color: c.card,
                  borderRadius: BorderRadius.circular(999),
                  border: Border.all(color: c.line),
                ),
                alignment: Alignment.center,
                child: Row(
                  mainAxisAlignment: MainAxisAlignment.center,
                  children: [
                    Icon(Icons.delete_outline, size: 17, color: c.danger),
                    const SizedBox(width: 6),
                    Text('移入回收站…',
                        style: TextStyle(fontSize: 12, fontWeight: FontWeight.w600, color: c.danger)),
                  ],
                ),
              ),
            ),
          ),
        ],
      ),
    );
  }

  void _confirmDelete(BuildContext ctx, VaultProvider vault, Entry entry) {
    final c = BpColors.of(ctx);
    showDialog<void>(
      context: ctx,
      builder: (dctx) => AlertDialog(
        title: const Text('移入回收站'),
        content: Text('「${entry.title}」将移入回收站，推送后在桌面端回收站中可见，可恢复。'),
        actions: [
          TextButton(onPressed: () => Navigator.pop(dctx), child: const Text('取消')),
          FilledButton(
            style: FilledButton.styleFrom(
              backgroundColor: c.danger,
              foregroundColor: Colors.white,
              minimumSize: const Size(88, 42),
            ),
            onPressed: () {
              vault.softDeleteEntry(entry.id);
              Navigator.pop(dctx);
              Navigator.pop(ctx);
            },
            child: const Text('删除'),
          ),
        ],
      ),
    );
  }
}

String _displaySecret(String secret) {
  final s = secret.trim();
  if (!s.startsWith('otpauth://')) return s;
  return 'otpauth URI';
}

String _hostOf(String url) {
  try {
    if (url.contains('://')) return Uri.parse(url).host;
    return url;
  } catch (_) {
    return url;
  }
}

String _fmtDate(int unix, {bool withTime = true}) {
  if (unix <= 0) return '—';
  final dt = DateTime.fromMillisecondsSinceEpoch(unix * 1000);
  String p(int v) => v.toString().padLeft(2, '0');
  final date = '${dt.year}-${p(dt.month)}-${p(dt.day)}';
  return withTime ? '$date ${p(dt.hour)}:${p(dt.minute)}' : date;
}

void _copyWithGuard(BuildContext ctx, String label, String value) {
  ClipboardGuard.instance.copy(value);
  ScaffoldMessenger.of(ctx).showSnackBar(
    SnackBar(
      content: Text('$label 已复制 · 30 秒后清除'),
      duration: const Duration(seconds: 2),
    ),
  );
}

/// 密码卡片：掩码/明文切换 + 复制
class _PasswordCard extends StatefulWidget {
  final Entry entry;
  final VoidCallback onCopy;
  const _PasswordCard({required this.entry, required this.onCopy});

  @override
  State<_PasswordCard> createState() => _PasswordCardState();
}

class _PasswordCardState extends State<_PasswordCard> {
  bool _visible = false;
  Timer? _hintTimer;
  bool _showCopied = false;

  void _copy() {
    widget.onCopy();
    setState(() => _showCopied = true);
    _hintTimer?.cancel();
    _hintTimer = Timer(const Duration(seconds: 30), () {
      if (mounted) setState(() => _showCopied = false);
    });
  }

  @override
  void dispose() {
    _hintTimer?.cancel();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    final value = widget.entry.password;
    final masked = '•' * value.runes.length.clamp(8, 18);
    return Container(
      padding: const EdgeInsets.fromLTRB(16, 14, 12, 14),
      decoration: BoxDecoration(
        color: c.card,
        borderRadius: BorderRadius.circular(22),
        border: Border.all(color: c.line),
      ),
      child: Row(
        children: [
          Icon(Icons.key_outlined, size: 19, color: c.sub),
          const SizedBox(width: 12),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Row(
                  children: [
                    Text('密码', style: TextStyle(fontSize: 10, color: c.sub2)),
                    if (_showCopied) ...[
                      const SizedBox(width: 8),
                      BpStatusLine('已复制 · 30 秒后清除', color: c.brand),
                    ],
                  ],
                ),
                const SizedBox(height: 2),
                SelectableText(
                  _visible ? value : masked,
                  style: TextStyle(
                    fontSize: _visible ? 15 : 17,
                    fontWeight: FontWeight.w600,
                    color: c.ink,
                    letterSpacing: _visible ? 0.5 : 1.2,
                    fontFamily: _visible ? 'monospace' : null,
                  ),
                ),
              ],
            ),
          ),
          BpIconBox(
            icon: _visible ? Icons.visibility_off_outlined : Icons.visibility_outlined,
            size: 34,
            iconSize: 15,
            color: c.sub,
            onTap: () => setState(() => _visible = !_visible),
            tooltip: _visible ? '隐藏' : '显示',
          ),
          const SizedBox(width: 6),
          BpIconBox(
            icon: Icons.copy_rounded,
            size: 34,
            iconSize: 15,
            color: c.sub,
            onTap: _copy,
            tooltip: '复制',
          ),
        ],
      ),
    );
  }
}

/// TOTP 大卡：大号验证码 + 环形倒计时 + 点击复制
class _TotpCard extends StatefulWidget {
  final String secret;
  const _TotpCard({required this.secret});

  @override
  State<_TotpCard> createState() => _TotpCardState();
}

class _TotpCardState extends State<_TotpCard> {
  TotpInfo? _info;
  String? _parseError;
  TotpResult _result = const TotpResult('------', 0);
  Timer? _timer;

  @override
  void initState() {
    super.initState();
    try {
      _info = parseTotpSecret(widget.secret);
      if (_info == null) _parseError = 'TOTP secret 为空';
    } on FormatException catch (e) {
      _parseError = e.message;
    }
    if (_info != null) {
      _tick();
      _timer = Timer.periodic(const Duration(seconds: 1), (_) => _tick());
    }
  }

  void _tick() {
    if (_info == null) return;
    setState(() => _result = generateTotp(_info!));
  }

  @override
  void dispose() {
    _timer?.cancel();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    if (_info == null) {
      return Container(
        padding: const EdgeInsets.all(14),
        decoration: BoxDecoration(
          color: c.card,
          borderRadius: BorderRadius.circular(18),
          border: Border.all(color: c.lineStrong),
        ),
        child: Text('TOTP secret 无效：$_parseError',
            style: TextStyle(color: c.danger, fontSize: 12.5)),
      );
    }
    final period = _info!.period;
    final remaining = _result.remainingSeconds;
    final progress = (remaining / period).clamp(0.0, 1.0);
    final code = _result.code;
    final half = code.length ~/ 2;
    final display = '${code.substring(0, half)} ${code.substring(half)}';
    final urgent = remaining <= period * 0.2;
    return GestureDetector(
      behavior: HitTestBehavior.opaque,
      onTap: () => _copyWithGuard(context, '验证码', code),
      child: Container(
        padding: const EdgeInsets.all(18),
        decoration: BoxDecoration(
          color: c.card,
          borderRadius: BorderRadius.circular(24),
          border: Border.all(color: c.line),
        ),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              children: [
                Icon(Icons.verified_user_outlined, size: 15, color: c.brand),
                const SizedBox(width: 6),
                Text('TOTP 验证码',
                    style: TextStyle(fontSize: 11.5, fontWeight: FontWeight.w600, color: c.ink)),
                const Spacer(),
                Text('每 ${_info!.period} 秒刷新', style: TextStyle(fontSize: 9.5, color: c.sub2)),
              ],
            ),
            const SizedBox(height: 12),
            Row(
              crossAxisAlignment: CrossAxisAlignment.center,
              children: [
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      FittedBox(
                        fit: BoxFit.scaleDown,
                        alignment: Alignment.centerLeft,
                        child: Text(
                          display,
                          maxLines: 1,
                          softWrap: false,
                          style: TextStyle(
                            fontSize: 42,
                            fontWeight: FontWeight.w600,
                            color: c.ink,
                            letterSpacing: 1.5,
                            fontFamily: 'monospace',
                            height: 1.1,
                          ),
                        ),
                      ),
                      const SizedBox(height: 4),
                      Row(
                        children: [
                          Icon(Icons.copy_rounded, size: 12, color: c.sub2),
                          const SizedBox(width: 5),
                          Text('点击复制', style: TextStyle(fontSize: 10.5, color: c.sub2)),
                        ],
                      ),
                    ],
                  ),
                ),
                const SizedBox(width: 8),
                SizedBox(
                  width: 74,
                  height: 74,
                  child: Stack(
                    alignment: Alignment.center,
                    children: [
                      SizedBox(
                        width: 74,
                        height: 74,
                        child: CircularProgressIndicator(
                          value: progress,
                          strokeWidth: 5,
                          strokeCap: StrokeCap.round,
                          color: urgent ? c.amber : c.ice,
                          backgroundColor: c.card3,
                        ),
                      ),
                      Column(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          Text('$remaining',
                              style: TextStyle(
                                fontSize: 22,
                                fontWeight: FontWeight.w600,
                                color: c.ink,
                                fontFamily: 'monospace',
                              )),
                          Text('秒', style: TextStyle(fontSize: 9, color: c.sub2)),
                        ],
                      ),
                    ],
                  ),
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}

/// TOTP 密钥行
class _SecretRow extends StatelessWidget {
  final String secret;
  final VoidCallback onCopy;
  const _SecretRow({required this.secret, required this.onCopy});

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    return Container(
      padding: const EdgeInsets.fromLTRB(16, 12, 10, 12),
      decoration: BoxDecoration(
        color: c.card,
        borderRadius: BorderRadius.circular(20),
        border: Border.all(color: c.line),
      ),
      child: Row(
        children: [
          Text('TOTP 密钥', style: TextStyle(fontSize: 10.5, color: c.sub2)),
          const SizedBox(width: 12),
          Expanded(
            child: Text(
              secret,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              textAlign: TextAlign.right,
              style: TextStyle(fontSize: 10.5, color: c.sub, fontFamily: 'monospace'),
            ),
          ),
          const SizedBox(width: 8),
          BpIconBox(
            icon: Icons.copy_rounded,
            size: 28,
            iconSize: 13,
            color: c.sub2,
            bg: Colors.transparent,
            onTap: onCopy,
            tooltip: '复制',
          ),
        ],
      ),
    );
  }
}

/// 条目不存在视图
class _MissingView extends StatelessWidget {
  final VoidCallback onBack;
  const _MissingView({required this.onBack});

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    return Scaffold(
      body: SafeArea(
        bottom: false,
        child: Column(
          children: [
            Expanded(
              child: ListView(
                padding: const EdgeInsets.fromLTRB(20, 8, 20, 24),
                children: [
                  BpHeaderBar(title: '条目详情', onBack: onBack),
                  const SizedBox(height: 80),
                  Center(
                    child: Column(
                      children: [
                        Stack(
                          clipBehavior: Clip.none,
                          children: [
                            Container(
                              width: 96,
                              height: 96,
                              decoration: BoxDecoration(
                                color: c.card,
                                shape: BoxShape.circle,
                                border: Border.all(color: c.line),
                              ),
                              child: Icon(Icons.description_outlined, size: 34, color: c.sub2),
                            ),
                            Positioned(
                              right: -2,
                              top: -2,
                              child: Container(
                                width: 22,
                                height: 22,
                                decoration: BoxDecoration(
                                  color: c.card2,
                                  shape: BoxShape.circle,
                                  border: Border.all(color: c.line),
                                ),
                                child: Icon(Icons.close, size: 12, color: c.sub),
                              ),
                            ),
                          ],
                        ),
                        const SizedBox(height: 18),
                        Text('条目不存在',
                            style: TextStyle(fontSize: 24, fontWeight: FontWeight.w700, color: c.ink)),
                        const SizedBox(height: 6),
                        Text('该条目可能已被删除、移动，或尚未同步到本机。',
                            textAlign: TextAlign.center,
                            style: TextStyle(fontSize: 12.5, color: c.sub)),
                        const SizedBox(height: 18),
                        Container(
                          padding: const EdgeInsets.all(12),
                          decoration: BoxDecoration(
                            color: c.card,
                            borderRadius: BorderRadius.circular(12),
                            border: Border.all(color: c.line),
                          ),
                          child: Row(
                            children: [
                              Icon(Icons.info_outline, size: 14, color: c.sub2),
                              const SizedBox(width: 8),
                              Expanded(
                                child: Text('返回列表后下拉刷新，或到「局域网同步」检查远端修订。',
                                    style: TextStyle(fontSize: 10.5, color: c.sub)),
                              ),
                            ],
                          ),
                        ),
                      ],
                    ),
                  ),
                ],
              ),
            ),
            Padding(
              padding: const EdgeInsets.fromLTRB(20, 10, 20, 24),
              child: Column(
                children: [
                  FilledButton.icon(
                    onPressed: onBack,
                    icon: const Icon(Icons.arrow_back, size: 18),
                    label: const Text('返回保险库'),
                  ),
                  const SizedBox(height: 10),
                  OutlinedButton.icon(
                    onPressed: onBack,
                    icon: const Icon(Icons.refresh, size: 17),
                    label: const Text('检查远端更新'),
                  ),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }
}
