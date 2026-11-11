import 'dart:async';
import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import '../models/vault_models.dart';
import '../services/totp_service.dart';
import '../services/vault_provider.dart';
import '../theme/bp_theme.dart';
import '../utils/clipboard_guard.dart';
import 'entry_edit_screen.dart';

void _copyWithGuard(BuildContext ctx, String label, String value) {
  ClipboardGuard.instance.copy(value);
  ScaffoldMessenger.of(ctx).showSnackBar(
    SnackBar(content: Text('$label 已复制（30 秒后自动清除）'), duration: const Duration(seconds: 2)),
  );
}

/// 条目详情：hero 卡 + 字段行 + TOTP 实时码
class EntryDetailScreen extends StatelessWidget {
  final String entryId;

  const EntryDetailScreen({super.key, required this.entryId});

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    return Consumer<VaultProvider>(
      builder: (ctx, vault, _) {
        final entry = vault.getEntryById(entryId);
        if (entry == null) {
          return Scaffold(
            appBar: AppBar(),
            body: Center(child: Text('条目不存在', style: TextStyle(color: c.sub))),
          );
        }

        return Scaffold(
          appBar: AppBar(
            title: Text(entry.title),
            actions: [
              IconButton(
                icon: Icon(
                  entry.favorite ? Icons.star : Icons.star_border,
                  color: entry.favorite ? c.star : c.sub,
                ),
                tooltip: '收藏',
                onPressed: () {
                  vault.upsertEntry(entry.copyWith(
                    favorite: !entry.favorite,
                    updatedAt: DateTime.now().millisecondsSinceEpoch ~/ 1000,
                  ));
                },
              ),
              Padding(
                padding: const EdgeInsets.only(right: 8),
                child: GestureDetector(
                  onTap: () => Navigator.push(
                    ctx,
                    MaterialPageRoute(builder: (_) => EntryEditScreen(entry: entry)),
                  ),
                  child: Container(
                    padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 7),
                    decoration: BoxDecoration(
                      color: c.card,
                      borderRadius: BorderRadius.circular(999),
                      border: Border.all(color: c.line),
                    ),
                    child: Text('编辑', style: TextStyle(fontSize: 13, fontWeight: FontWeight.w700, color: c.ink)),
                  ),
                ),
              ),
            ],
          ),
          body: ListView(
            padding: const EdgeInsets.fromLTRB(16, 8, 16, 32),
            children: [
              _heroCard(ctx, entry),
              const SizedBox(height: 12),
              _fieldsCard(ctx, entry),
              if (entry.note.isNotEmpty) ...[
                const SizedBox(height: 12),
                _noteCard(ctx, entry.note),
              ],
              const SizedBox(height: 20),
              // 移入回收站（软删除，推送后同步到桌面端）
              GestureDetector(
                onTap: () => _confirmDelete(ctx, vault, entry),
                child: Container(
                  height: 48,
                  decoration: BoxDecoration(
                    color: c.card,
                    borderRadius: BorderRadius.circular(14),
                  ),
                  alignment: Alignment.center,
                  child: Text(
                    '移入回收站',
                    style: TextStyle(fontSize: 15, fontWeight: FontWeight.w700, color: c.danger),
                  ),
                ),
              ),
            ],
          ),
        );
      },
    );
  }

  /// Hero 卡：分类色块 + 标题 + 域名/分类
  Widget _heroCard(BuildContext ctx, Entry entry) {
    final c = BpColors.of(ctx);
    final color = c.tileFor(entry.title);
    final letter = entry.title.isEmpty ? '?' : entry.title.trim()[0].toUpperCase();
    return Container(
      padding: const EdgeInsets.all(16),
      decoration: BoxDecoration(
        color: c.card,
        borderRadius: BorderRadius.circular(18),
      ),
      child: Row(
        children: [
          Container(
            width: 48,
            height: 48,
            decoration: BoxDecoration(
              color: color,
              borderRadius: BorderRadius.circular(14),
            ),
            child: Center(
              child: Text(
                letter,
                style: const TextStyle(color: Colors.white, fontWeight: FontWeight.w800, fontSize: 20),
              ),
            ),
          ),
          const SizedBox(width: 14),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  entry.title,
                  style: const TextStyle(fontSize: 20, fontWeight: FontWeight.w800),
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                ),
                const SizedBox(height: 2),
                Text(
                  [
                    if (entry.url.isNotEmpty) entry.url,
                    if (entry.category.isNotEmpty) entry.category,
                    if (entry.tags.isNotEmpty) entry.tags.take(2).join(' · '),
                  ].join(' · '),
                  style: TextStyle(fontSize: 13, color: c.sub),
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  /// 字段卡：用户名/密码/TOTP/验证信息，复制为圆形按钮
  Widget _fieldsCard(BuildContext ctx, Entry entry) {
    final c = BpColors.of(ctx);
    return Container(
      decoration: BoxDecoration(
        color: c.card,
        borderRadius: BorderRadius.circular(18),
      ),
      child: Column(
        children: [
          if (entry.username.isNotEmpty) _fieldRow(ctx, '用户名', entry.username),
          if (entry.password.isNotEmpty) _passwordRow(ctx, entry.password),
          if (entry.url.isNotEmpty) _fieldRow(ctx, '网址', entry.url),
          if (entry.totpSecret.isNotEmpty) ...[
            _TotpBlock(secret: entry.totpSecret),
            _fieldRow(ctx, 'TOTP Secret', entry.totpSecret, mono: true),
          ],
          if (entry.createdAt > 0) _metaRow(ctx, '创建', _fmtDate(entry.createdAt)),
          if (entry.updatedAt > 0) _metaRow(ctx, '更新', _fmtDate(entry.updatedAt), last: true),
        ],
      ),
    );
  }

  Widget _fieldRow(BuildContext ctx, String label, String value, {bool mono = false, bool last = false}) {
    final c = BpColors.of(ctx);
    return Column(
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 10, 8, 10),
          child: Row(
            children: [
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(label, style: TextStyle(fontSize: 12, color: c.sub)),
                    const SizedBox(height: 2),
                    SelectableText(
                      value,
                      style: TextStyle(
                        fontSize: 15,
                        fontWeight: FontWeight.w600,
                        fontFamily: mono ? 'monospace' : null,
                      ),
                    ),
                  ],
                ),
              ),
              _roundBtn(ctx, Icons.content_copy, '复制', () => _copyWithGuard(ctx, label, value)),
            ],
          ),
        ),
        if (!last) Divider(height: 1, indent: 16, endIndent: 16, color: c.line),
      ],
    );
  }

  Widget _passwordRow(BuildContext ctx, String value) {
    final c = BpColors.of(ctx);
    return _PasswordField(label: '密码', value: value, dividerColor: c.line, roundBuilder: _roundBtn);
  }

  Widget _metaRow(BuildContext ctx, String label, String value, {bool last = false}) {
    final c = BpColors.of(ctx);
    return Column(
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 9, 16, 9),
          child: Row(
            children: [
              Text(label, style: TextStyle(fontSize: 12.5, color: c.sub)),
              const Spacer(),
              Text(value, style: TextStyle(fontSize: 12.5, color: c.sub)),
            ],
          ),
        ),
        if (!last) Divider(height: 1, indent: 16, endIndent: 16, color: c.line),
      ],
    );
  }

  /// 圆形操作钮（复制/显隐）
  Widget _roundBtn(BuildContext ctx, IconData icon, String tooltip, VoidCallback onTap) {
    final c = BpColors.of(ctx);
    return Padding(
      padding: const EdgeInsets.only(left: 4),
      child: Tooltip(
        message: tooltip,
        child: GestureDetector(
          onTap: onTap,
          child: Container(
            width: 32,
            height: 32,
            decoration: BoxDecoration(
              color: Color.lerp(c.bg, c.ink, 0.06),
              shape: BoxShape.circle,
            ),
            child: Icon(icon, size: 15, color: c.sub),
          ),
        ),
      ),
    );
  }

  Widget _noteCard(BuildContext ctx, String note) {
    final c = BpColors.of(ctx);
    return Container(
      width: double.infinity,
      padding: const EdgeInsets.all(16),
      decoration: BoxDecoration(
        color: c.card,
        borderRadius: BorderRadius.circular(18),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text('备注', style: TextStyle(fontSize: 12, color: c.sub)),
          const SizedBox(height: 6),
          SelectableText(note, style: const TextStyle(fontSize: 14, height: 1.6)),
        ],
      ),
    );
  }

  String _fmtDate(int unix) {
    final dt = DateTime.fromMillisecondsSinceEpoch(unix * 1000);
    return '${dt.year}-${dt.month.toString().padLeft(2, '0')}-${dt.day.toString().padLeft(2, '0')} '
        '${dt.hour.toString().padLeft(2, '0')}:${dt.minute.toString().padLeft(2, '0')}';
  }

  /// 删除确认：软删除并返回上一页
  void _confirmDelete(BuildContext ctx, VaultProvider vault, Entry entry) {
    showDialog<void>(
      context: ctx,
      builder: (dctx) => AlertDialog(
        title: const Text('移入回收站'),
        content: Text('「${entry.title}」将移入回收站，推送后在桌面端回收站中可见，可恢复。'),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(dctx),
            child: const Text('取消'),
          ),
          FilledButton(
            style: FilledButton.styleFrom(backgroundColor: BpColors.of(dctx).danger),
            onPressed: () {
              vault.softDeleteEntry(entry.id);
              Navigator.pop(dctx); // 关闭弹窗
              Navigator.pop(ctx); // 返回列表
            },
            child: const Text('删除'),
          ),
        ],
      ),
    );
  }
}

typedef _RoundBtnBuilder = Widget Function(BuildContext, IconData, String, VoidCallback);

class _PasswordField extends StatefulWidget {
  final String label;
  final String value;
  final Color dividerColor;
  final _RoundBtnBuilder roundBuilder;

  const _PasswordField({
    required this.label,
    required this.value,
    required this.dividerColor,
    required this.roundBuilder,
  });

  @override
  State<_PasswordField> createState() => _PasswordFieldState();
}

class _PasswordFieldState extends State<_PasswordField> {
  bool _visible = false;

  @override
  Widget build(BuildContext ctx) {
    final c = BpColors.of(ctx);
    return Column(
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 10, 8, 10),
          child: Row(
            children: [
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(widget.label, style: TextStyle(fontSize: 12, color: c.sub)),
                    const SizedBox(height: 2),
                    SelectableText(
                      _visible ? widget.value : '••••••••••••••••',
                      style: TextStyle(
                        fontSize: 15,
                        fontWeight: FontWeight.w600,
                        fontFamily: _visible ? 'monospace' : null,
                        letterSpacing: _visible ? 1 : 2,
                      ),
                    ),
                  ],
                ),
              ),
              widget.roundBuilder(ctx, _visible ? Icons.visibility_off : Icons.visibility, _visible ? '隐藏' : '显示', () {
                setState(() => _visible = !_visible);
              }),
              widget.roundBuilder(ctx, Icons.content_copy, '复制', () => _copyWithGuard(ctx, widget.label, widget.value)),
            ],
          ),
        ),
        Divider(height: 1, indent: 16, endIndent: 16, color: widget.dividerColor),
      ],
    );
  }
}

/// TOTP 实时验证码：品牌蓝大码 + 倒计时环，点击复制（走剪贴板守卫）
class _TotpBlock extends StatefulWidget {
  final String secret;

  const _TotpBlock({required this.secret});

  @override
  State<_TotpBlock> createState() => _TotpBlockState();
}

class _TotpBlockState extends State<_TotpBlock> {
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
      // 验证码按秒刷新：倒计时归零即生成新码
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
      return Padding(
        padding: const EdgeInsets.fromLTRB(16, 10, 16, 12),
        child: Text('TOTP secret 无效：$_parseError',
            style: TextStyle(color: c.danger, fontSize: 12.5)),
      );
    }
    final period = _info!.period;
    final progress = (_result.remainingSeconds / period).clamp(0.0, 1.0);
    return Column(
      children: [
        InkWell(
          onTap: () => _copyWithGuard(context, '验证码', _result.code),
          child: Padding(
            padding: const EdgeInsets.fromLTRB(16, 12, 16, 12),
            child: Row(
              children: [
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text('验证码 · ${_result.remainingSeconds}s 后刷新',
                          style: TextStyle(fontSize: 12, color: c.sub)),
                      const SizedBox(height: 3),
                      Text(
                        '${_result.code.substring(0, _result.code.length ~/ 2)} '
                        '${_result.code.substring(_result.code.length ~/ 2)}',
                        style: TextStyle(
                          fontSize: 26,
                          fontWeight: FontWeight.w800,
                          fontFamily: 'monospace',
                          letterSpacing: 3,
                          color: c.brand,
                        ),
                      ),
                    ],
                  ),
                ),
                SizedBox(
                  width: 40,
                  height: 40,
                  child: Stack(
                    fit: StackFit.expand,
                    children: [
                      CircularProgressIndicator(
                        value: progress,
                        strokeWidth: 4,
                        strokeCap: StrokeCap.round,
                        color: progress < 0.2 ? c.danger : c.brand,
                        backgroundColor: c.line,
                      ),
                      Center(
                        child: Text(
                          '${_result.remainingSeconds}',
                          style: TextStyle(fontSize: 11, fontWeight: FontWeight.w700, color: c.sub),
                        ),
                      ),
                    ],
                  ),
                ),
                const SizedBox(width: 6),
                Icon(Icons.content_copy, size: 15, color: c.sub),
              ],
            ),
          ),
        ),
        Divider(height: 1, indent: 16, endIndent: 16, color: c.line),
      ],
    );
  }
}
