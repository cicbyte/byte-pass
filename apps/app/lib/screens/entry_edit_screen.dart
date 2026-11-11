import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import '../models/vault_models.dart';
import '../services/vault_provider.dart';
import '../theme/bp_theme.dart';
import '../utils/password_generator.dart';

/// 条目新增 / 编辑表单
///
/// 编辑态传 [entry]（保留 id/createdAt）；新增态传 null（生成新 UUID）。
/// 保存走 upsertEntry（本地修改 + 未推送标记，到同步页推送）。
class EntryEditScreen extends StatefulWidget {
  final Entry? entry;

  const EntryEditScreen({super.key, this.entry});

  @override
  State<EntryEditScreen> createState() => _EntryEditScreenState();
}

class _EntryEditScreenState extends State<EntryEditScreen> {
  final _formKey = GlobalKey<FormState>();
  late final TextEditingController _title;
  late final TextEditingController _username;
  late final TextEditingController _password;
  late final TextEditingController _url;
  late final TextEditingController _category;
  late final TextEditingController _tags;
  late final TextEditingController _totp;
  late final TextEditingController _note;
  late bool _favorite;
  bool _passwordVisible = false;
  int _genLen = 20; // 生成器长度（8–40，四类字符保底）

  bool get _isEdit => widget.entry != null;

  @override
  void initState() {
    super.initState();
    final e = widget.entry;
    _title = TextEditingController(text: e?.title ?? '');
    _username = TextEditingController(text: e?.username ?? '');
    _password = TextEditingController(text: e?.password ?? '');
    _url = TextEditingController(text: e?.url ?? '');
    _category = TextEditingController(text: e?.category ?? '');
    _tags = TextEditingController(text: e?.tags.join(', '));
    _totp = TextEditingController(text: e?.totpSecret ?? '');
    _note = TextEditingController(text: e?.note ?? '');
    _favorite = e?.favorite ?? false;
  }

  @override
  void dispose() {
    _title.dispose();
    _username.dispose();
    _password.dispose();
    _url.dispose();
    _category.dispose();
    _tags.dispose();
    _totp.dispose();
    _note.dispose();
    super.dispose();
  }

  void _regeneratePassword() {
    setState(() {
      _password.text = PasswordGenerator.generate(length: _genLen);
      _passwordVisible = true;
    });
  }

  Future<void> _save() async {
    if (!_formKey.currentState!.validate()) return;
    final vault = context.read<VaultProvider>();
    final now = DateTime.now().millisecondsSinceEpoch ~/ 1000;
    final base = widget.entry;
    final entry = Entry(
      id: base?.id ?? vault.newEntryId(),
      title: _title.text.trim(),
      username: _username.text.trim(),
      password: _password.text,
      url: _url.text.trim(),
      note: _note.text,
      totpSecret: _totp.text.trim(),
      category: _category.text.trim(),
      tags: _tags.text
          .split(',')
          .map((t) => t.trim())
          .where((t) => t.isNotEmpty)
          .toList(),
      favorite: _favorite,
      archived: base?.archived ?? false,
      deleted: false,
      createdAt: base?.createdAt ?? now,
      updatedAt: now,
    );
    vault.upsertEntry(entry);
    if (mounted) {
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(
          content: Text(_isEdit ? '已保存（待推送）' : '已创建（待推送）'),
          duration: const Duration(seconds: 2),
        ),
      );
      Navigator.pop(context);
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: Text(_isEdit ? '编辑条目' : '新增条目')),
      body: Form(
        key: _formKey,
        child: ListView(
          padding: const EdgeInsets.all(16),
          children: [
            _text(_title, '标题', required: true),
            _text(_username, '用户名'),
            // 密码：可见切换 + 生成器
            TextFormField(
              controller: _password,
              obscureText: !_passwordVisible,
              autofillHints: const [AutofillHints.password],
              decoration: InputDecoration(
                labelText: '密码',
                suffixIcon: Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    IconButton(
                      icon: Icon(_passwordVisible
                          ? Icons.visibility_off
                          : Icons.visibility),
                      tooltip: _passwordVisible ? '隐藏' : '显示',
                      onPressed: () =>
                          setState(() => _passwordVisible = !_passwordVisible),
                    ),
                    IconButton(
                      icon: const Icon(Icons.casino),
                      tooltip: '生成强密码',
                      onPressed: _regeneratePassword,
                    ),
                  ],
                ),
              ),
            ),
            const SizedBox(height: 8),
            _generatorCard(context),
            const SizedBox(height: 12),
            _text(_url, '网址'),
            _text(_category, '分类'),
            _text(_tags, '标签（逗号分隔）'),
            _text(_totp, 'TOTP Secret / otpauth URI'),
            _text(_note, '备注', maxLines: 4),
            SwitchListTile(
              contentPadding: EdgeInsets.zero,
              title: const Text('收藏'),
              value: _favorite,
              onChanged: (v) => setState(() => _favorite = v),
            ),
            const SizedBox(height: 8),
            FilledButton.icon(
              onPressed: _save,
              icon: const Icon(Icons.check),
              label: Text(_isEdit ? '保存' : '创建'),
            ),
          ],
        ),
      ),
    );
  }

  /// 生成器卡：长度步进 + 重新生成（品牌蓝）
  Widget _generatorCard(BuildContext context) {
    final c = BpColors.of(context);
    return Container(
      padding: const EdgeInsets.all(14),
      decoration: BoxDecoration(
        color: c.card,
        borderRadius: BorderRadius.circular(14),
      ),
      child: Row(
        children: [
          Text('长度', style: TextStyle(fontSize: 13, color: c.sub)),
          const SizedBox(width: 10),
          // 长度步进器
          Container(
            decoration: BoxDecoration(
              color: Color.lerp(c.bg, c.ink, 0.06),
              borderRadius: BorderRadius.circular(12),
            ),
            child: Row(
              children: [
                IconButton(
                  visualDensity: VisualDensity.compact,
                  iconSize: 18,
                  onPressed: _genLen > 8 ? () => setState(() => _genLen--) : null,
                  icon: const Icon(Icons.remove),
                ),
                SizedBox(
                  width: 26,
                  child: Text(
                    '$_genLen',
                    textAlign: TextAlign.center,
                    style: const TextStyle(fontSize: 14, fontWeight: FontWeight.w700, fontFamily: 'monospace'),
                  ),
                ),
                IconButton(
                  visualDensity: VisualDensity.compact,
                  iconSize: 18,
                  onPressed: _genLen < 40 ? () => setState(() => _genLen++) : null,
                  icon: const Icon(Icons.add),
                ),
              ],
            ),
          ),
          const SizedBox(width: 10),
          Expanded(
            child: GestureDetector(
              onTap: _regeneratePassword,
              child: Container(
                height: 40,
                decoration: BoxDecoration(
                  color: c.brand,
                  borderRadius: BorderRadius.circular(12),
                ),
                alignment: Alignment.center,
                child: Row(
                  mainAxisAlignment: MainAxisAlignment.center,
                  children: [
                    const Icon(Icons.refresh, size: 16, color: Colors.white),
                    const SizedBox(width: 6),
                    Text(
                      '重新生成',
                      style: TextStyle(fontSize: 13.5, fontWeight: FontWeight.w800, color: Theme.of(context).colorScheme.onPrimary),
                    ),
                  ],
                ),
              ),
            ),
          ),
        ],
      ),
    );
  }

  Widget _text(TextEditingController c, String label,
      {bool required = false, int maxLines = 1}) {
    return Padding(
      padding: const EdgeInsets.only(bottom: 12),
      child: TextFormField(
        controller: c,
        maxLines: maxLines,
        decoration: InputDecoration(labelText: label),
        validator: (v) =>
            required && (v == null || v.trim().isEmpty) ? '请输入$label' : null,
      ),
    );
  }
}
