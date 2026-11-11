import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:provider/provider.dart';
import '../models/vault_models.dart';
import '../services/vault_provider.dart';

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

        final isWide = MediaQuery.of(ctx).size.width > 500;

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
                  vault.upsertEntry(Entry(
                    id: entry.id,
                    title: entry.title,
                    username: entry.username,
                    password: entry.password,
                    url: entry.url,
                    note: entry.note,
                    totpSecret: entry.totpSecret,
                    category: entry.category,
                    tags: entry.tags,
                    favorite: !entry.favorite,
                    archived: entry.archived,
                    deleted: entry.deleted,
                    createdAt: entry.createdAt,
                    updatedAt: DateTime.now().millisecondsSinceEpoch ~/ 1000,
                  ));
                },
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
                _field(ctx, 'TOTP Secret', entry.totpSecret, true),
                const SizedBox(height: 8),
                // TOTP 验证码显示（待集成 OTP 库）
                Container(
                  padding: const EdgeInsets.all(12),
                  decoration: BoxDecoration(
                    color: Theme.of(ctx).colorScheme.surfaceContainerHighest,
                    borderRadius: BorderRadius.circular(8),
                  ),
                  child: Row(
                    children: [
                      Icon(Icons.timer, color: Theme.of(ctx).colorScheme.primary),
                      const SizedBox(width: 8),
                      Text(
                        'TOTP 验证码功能开发中',
                        style: TextStyle(color: Colors.grey.shade400),
                      ),
                    ],
                  ),
                ),
              ],
              const SizedBox(height: 24),
              _meta(ctx, entry),
            ],
          ),
        );
      },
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
                  onPressed: () {
                    Clipboard.setData(ClipboardData(text: value));
                    ScaffoldMessenger.of(ctx).showSnackBar(
                      SnackBar(content: Text('$label 已复制'), duration: const Duration(seconds: 1)),
                    );
                  },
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
                onPressed: () {
                  Clipboard.setData(ClipboardData(text: widget.value));
                  ScaffoldMessenger.of(ctx).showSnackBar(
                    SnackBar(
                      content: Text('${widget.label}已复制'),
                      duration: const Duration(seconds: 1),
                    ),
                  );
                },
              ),
            ],
          ),
        ],
      ),
    );
  }
}
