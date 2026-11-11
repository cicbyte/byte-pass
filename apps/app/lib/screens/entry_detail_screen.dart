import 'dart:async';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:provider/provider.dart';
import '../models/vault_models.dart';
import '../services/totp_service.dart';
import '../services/vault_provider.dart';
import '../utils/clipboard_guard.dart';
import 'entry_edit_screen.dart';

void _copyWithGuard(BuildContext ctx, String label, String value) {
  ClipboardGuard.instance.copy(value);
  ScaffoldMessenger.of(ctx).showSnackBar(
    SnackBar(content: Text('$label 已复制（30 秒后自动清除）'), duration: const Duration(seconds: 2)),
  );
}

class EntryDetailScreen extends StatelessWidget {
  final String entryId;

  const EntryDetailScreen({super.key, required this.entryId});

  @override
  Widget build(BuildContext context) {
    return Consumer<VaultProvider>(
      builder: (ctx, vault, _) {
        final entry = vault.getEntryById(entryId);
        if (entry == null) {
          return Scaffold(
            appBar: AppBar(),
            body: const Center(child: Text('条目不存在')),
          );
        }


        return Scaffold(
          appBar: AppBar(
            title: Text(entry.title),
            actions: [
              IconButton(
                icon: Icon(
                  entry.favorite ? Icons.star : Icons.star_border,
                  color: entry.favorite ? Colors.amber : null,
                ),
                tooltip: '收藏',
                onPressed: () {
                  vault.upsertEntry(entry.copyWith(
                    favorite: !entry.favorite,
                    updatedAt: DateTime.now().millisecondsSinceEpoch ~/ 1000,
                  ));
                },
              ),
              IconButton(
                icon: const Icon(Icons.edit_outlined),
                tooltip: '编辑',
                onPressed: () => Navigator.push(
                  ctx,
                  MaterialPageRoute(
                    builder: (_) => EntryEditScreen(entry: entry),
                  ),
                ),
              ),
            ],
          ),
          body: ListView(
            padding: const EdgeInsets.all(16),
            children: [
              if (entry.username.isNotEmpty) _field(ctx, '用户名', entry.username, true),
              if (entry.password.isNotEmpty) _passwordField(ctx, '密码', entry.password),
              if (entry.url.isNotEmpty) _field(ctx, '网址', entry.url, true),
              if (entry.category.isNotEmpty) _chip(ctx, '分类', entry.category),
              if (entry.tags.isNotEmpty)
                _tags(ctx, entry.tags),
              if (entry.note.isNotEmpty)
                _note(ctx, entry.note),
              if (entry.totpSecret.isNotEmpty) ...[
                _TotpBlock(secret: entry.totpSecret),
                _field(ctx, 'TOTP Secret', entry.totpSecret, true),
              ],
              const SizedBox(height: 24),
              _meta(ctx, entry),
              const SizedBox(height: 12),
              // 移入回收站（软删除，推送后同步到桌面端）
              OutlinedButton.icon(
                style: OutlinedButton.styleFrom(
                  foregroundColor: Theme.of(ctx).colorScheme.error,
                ),
                icon: const Icon(Icons.delete_outline),
                label: const Text('移入回收站'),
                onPressed: () => _confirmDelete(ctx, vault, entry),
              ),
            ],
          ),
        );
      },
    );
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
            style: FilledButton.styleFrom(
              backgroundColor: Theme.of(dctx).colorScheme.error,
            ),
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

  Widget _field(BuildContext ctx, String label, String value, bool copyable) {
    return Padding(
      padding: const EdgeInsets.only(bottom: 16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(label, style: TextStyle(color: Colors.grey.shade500, fontSize: 12)),
          const SizedBox(height: 4),
          Row(
            children: [
              Expanded(
                child: SelectableText(
                  value,
                  style: const TextStyle(fontSize: 16),
                ),
              ),
              if (copyable)
                IconButton(
                  icon: const Icon(Icons.copy, size: 18),
                  tooltip: '复制',
                  onPressed: () => _copyWithGuard(ctx, label, value),
                ),
            ],
          ),
        ],
      ),
    );
  }

  Widget _passwordField(BuildContext ctx, String label, String value) {
    return _PasswordField(label: label, value: value);
  }

  Widget _chip(BuildContext ctx, String label, String value) {
    return Padding(
      padding: const EdgeInsets.only(bottom: 16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(label, style: TextStyle(color: Colors.grey.shade500, fontSize: 12)),
          const SizedBox(height: 4),
          Chip(
            label: Text(value),
            visualDensity: VisualDensity.compact,
          ),
        ],
      ),
    );
  }

  Widget _tags(BuildContext ctx, List<String> tags) {
    return Padding(
      padding: const EdgeInsets.only(bottom: 16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text('标签', style: TextStyle(color: Colors.grey.shade500, fontSize: 12)),
          const SizedBox(height: 4),
          Wrap(
            spacing: 6,
            runSpacing: 4,
            children: tags.map((t) => Chip(
              label: Text(t, style: const TextStyle(fontSize: 12)),
              visualDensity: VisualDensity.compact,
            )).toList(),
          ),
        ],
      ),
    );
  }

  Widget _note(BuildContext ctx, String note) {
    return Padding(
      padding: const EdgeInsets.only(bottom: 16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text('备注', style: TextStyle(color: Colors.grey.shade500, fontSize: 12)),
          const SizedBox(height: 4),
          Container(
            width: double.infinity,
            padding: const EdgeInsets.all(12),
            decoration: BoxDecoration(
              color: Theme.of(ctx).colorScheme.surfaceContainerHighest,
              borderRadius: BorderRadius.circular(8),
            ),
            child: SelectableText(note, style: const TextStyle(fontSize: 14)),
          ),
        ],
      ),
    );
  }

  Widget _meta(BuildContext ctx, Entry entry) {
    final created = DateTime.fromMillisecondsSinceEpoch(entry.createdAt * 1000);
    final updated = DateTime.fromMillisecondsSinceEpoch(entry.updatedAt * 1000);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text('创建: ${_fmt(created)}', style: TextStyle(color: Colors.grey.shade600, fontSize: 11)),
        const SizedBox(height: 2),
        Text('更新: ${_fmt(updated)}', style: TextStyle(color: Colors.grey.shade600, fontSize: 11)),
      ],
    );
  }

  String _fmt(DateTime dt) =>
      '${dt.year}-${dt.month.toString().padLeft(2, '0')}-${dt.day.toString().padLeft(2, '0')} '
      '${dt.hour.toString().padLeft(2, '0')}:${dt.minute.toString().padLeft(2, '0')}';
}

class _PasswordField extends StatefulWidget {
  final String label;
  final String value;

  const _PasswordField({required this.label, required this.value});

  @override
  State<_PasswordField> createState() => _PasswordFieldState();
}

class _PasswordFieldState extends State<_PasswordField> {
  bool _visible = false;

  @override
  Widget build(BuildContext ctx) {
    return Padding(
      padding: const EdgeInsets.only(bottom: 16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(widget.label, style: TextStyle(color: Colors.grey.shade500, fontSize: 12)),
          const SizedBox(height: 4),
          Row(
            children: [
              Expanded(
                child: SelectableText(
                  _visible ? widget.value : '••••••••••••',
                  style: TextStyle(
                    fontSize: 16,
                    fontFamily: _visible ? 'monospace' : null,
                    letterSpacing: _visible ? 1 : 3,
                  ),
                ),
              ),
              IconButton(
                icon: Icon(_visible ? Icons.visibility_off : Icons.visibility, size: 18),
                tooltip: _visible ? '隐藏' : '显示',
                onPressed: () => setState(() => _visible = !_visible),
              ),
              IconButton(
                icon: const Icon(Icons.copy, size: 18),
                tooltip: '复制',
                onPressed: () => _copyWithGuard(ctx, widget.label, widget.value),
              ),
            ],
          ),
        ],
      ),
    );
  }
}

/// TOTP 实时验证码：等宽数字 + 周期倒计时进度，点击复制（走剪贴板守卫）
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
    final cs = Theme.of(context).colorScheme;
    if (_info == null) {
      return Padding(
        padding: const EdgeInsets.only(bottom: 16),
        child: Text('TOTP secret 无效：$_parseError',
            style: TextStyle(color: cs.error, fontSize: 12)),
      );
    }
    final period = _info!.period;
    final progress = (_result.remainingSeconds / period).clamp(0.0, 1.0);
    return Padding(
      padding: const EdgeInsets.only(bottom: 16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text('TOTP 验证码',
              style: TextStyle(color: Colors.grey.shade500, fontSize: 12)),
          const SizedBox(height: 6),
          InkWell(
            borderRadius: BorderRadius.circular(10),
            onTap: () => _copyWithGuard(context, '验证码', _result.code),
            child: Container(
              padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 12),
              decoration: BoxDecoration(
                color: cs.surfaceContainerHighest,
                borderRadius: BorderRadius.circular(10),
                border: Border.all(color: cs.outlineVariant.withOpacity(0.5)),
              ),
              child: Row(
                children: [
                  Expanded(
                    child: Text(
                      _result.code,
                      style: TextStyle(
                        fontSize: 26,
                        fontWeight: FontWeight.w600,
                        fontFamily: 'monospace',
                        letterSpacing: 4,
                        color: cs.primary,
                      ),
                    ),
                  ),
                  SizedBox(
                    width: 26,
                    height: 26,
                    child: Stack(
                      fit: StackFit.expand,
                      children: [
                        CircularProgressIndicator(
                          value: progress,
                          strokeWidth: 2.5,
                          color: progress < 0.25 ? cs.error : cs.primary,
                        ),
                        Center(
                          child: Text(
                            '${_result.remainingSeconds}',
                            style: TextStyle(fontSize: 10, color: cs.onSurfaceVariant),
                          ),
                        ),
                      ],
                    ),
                  ),
                  const SizedBox(width: 10),
                  Icon(Icons.copy, size: 18, color: cs.onSurfaceVariant),
                ],
              ),
            ),
          ),
        ],
      ),
    );
  }
}
