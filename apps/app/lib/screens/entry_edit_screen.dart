import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import '../models/vault_models.dart';
import '../services/vault_provider.dart';
import '../theme/bp_theme.dart';
import '../utils/clipboard_guard.dart';
import '../utils/password_generator.dart';
import '../widgets/bp_ui.dart';

/// 新增 / 编辑条目：字段卡片（小标签+值）、分类下拉、标签/生成器弹层。
/// 保存仅存本机并标记待推送。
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
    _tags = TextEditingController(text: e?.tags.join(', ') ?? '');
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

  Future<void> _openGenerator() async {
    final generated = await showModalBottomSheet<String>(
      context: context,
      isScrollControlled: true,
      backgroundColor: Colors.transparent,
      builder: (_) => _PasswordGeneratorSheet(initial: _password.text),
    );
    if (generated != null && mounted) {
      setState(() {
        _password.text = generated;
        _passwordVisible = true;
      });
    }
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
    final c = BpColors.of(context);
    final categories = context.watch<VaultProvider>().categories;
    return Scaffold(
      body: SafeArea(
        bottom: false,
        child: Column(
          children: [
            Expanded(
              child: Form(
                key: _formKey,
                child: ListView(
                  padding: const EdgeInsets.fromLTRB(20, 8, 20, 16),
                  children: [
                    BpHeaderBar(title: _isEdit ? '编辑条目' : '新增条目', onBack: () => Navigator.pop(context)),
                    const SizedBox(height: 12),
                    _fieldCard(
                      label: '标题 *',
                      child: TextFormField(
                        controller: _title,
                        style: TextStyle(fontSize: 14, color: c.ink),
                        decoration: bpInputDecoration(context, hint: '例如 GitHub'),
                        validator: (v) => (v == null || v.trim().isEmpty) ? '请输入标题' : null,
                      ),
                    ),
                    const SizedBox(height: 8),
                    _fieldCard(
                      label: '用户名',
                      child: TextFormField(
                        controller: _username,
                        style: TextStyle(fontSize: 14, color: c.ink),
                        decoration: bpInputDecoration(context, hint: '账号或邮箱'),
                      ),
                    ),
                    const SizedBox(height: 8),
                    _fieldCard(
                      label: '密码',
                      suffix: Row(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          BpIconBox(
                            icon: _passwordVisible ? Icons.visibility_off_outlined : Icons.visibility_outlined,
                            size: 32,
                            iconSize: 15,
                            color: c.sub,
                            onTap: () => setState(() => _passwordVisible = !_passwordVisible),
                            tooltip: _passwordVisible ? '隐藏' : '显示',
                          ),
                          const SizedBox(width: 6),
                          BpIconBox(
                            icon: Icons.auto_awesome_outlined,
                            size: 32,
                            iconSize: 15,
                            color: c.ice,
                            bg: c.iceSoft,
                            onTap: _openGenerator,
                            tooltip: '生成强密码',
                          ),
                        ],
                      ),
                      child: TextFormField(
                        controller: _password,
                        obscureText: !_passwordVisible,
                        style: TextStyle(
                          fontSize: _passwordVisible ? 13 : 16,
                          letterSpacing: _passwordVisible ? 0.3 : 1.5,
                          fontWeight: FontWeight.w500,
                          color: c.ink,
                        ),
                        decoration: bpInputDecoration(context, hint: '输入或生成密码'),
                      ),
                    ),
                    const SizedBox(height: 8),
                    _fieldCard(
                      label: '网址',
                      child: TextFormField(
                        controller: _url,
                        style: TextStyle(fontSize: 12.5, fontWeight: FontWeight.w500, color: c.ink),
                        decoration: bpInputDecoration(context, hint: 'https://'),
                        keyboardType: TextInputType.url,
                      ),
                    ),
                    const SizedBox(height: 8),
                    _fieldCard(
                      label: '分类',
                      suffix: categories.isEmpty
                          ? null
                          : PopupMenuButton<String>(
                              icon: Icon(Icons.expand_more, size: 18, color: c.sub2),
                              color: c.card2,
                              onSelected: (v) => setState(() => _category.text = v),
                              itemBuilder: (_) => [
                                for (final cat in categories)
                                  PopupMenuItem(
                                    value: cat,
                                    child: Text(cat, style: TextStyle(fontSize: 13, color: c.ink)),
                                  ),
                              ],
                            ),
                      child: TextFormField(
                        controller: _category,
                        style: TextStyle(fontSize: 14, color: c.ink),
                        decoration: bpInputDecoration(context, hint: '输入或选择分类'),
                      ),
                    ),
                    const SizedBox(height: 8),
                    _fieldCard(
                      label: '标签',
                      suffix: Icon(Icons.add, size: 18, color: c.sub2),
                      child: TextFormField(
                        controller: _tags,
                        style: TextStyle(fontSize: 13.5, color: c.ink),
                        decoration: bpInputDecoration(context, hint: '逗号分隔，如 开发, 工作, 2FA'),
                      ),
                    ),
                    const SizedBox(height: 8),
                    _fieldCard(
                      label: 'TOTP Secret / otpauth URI',
                      suffix: BpIconBox(
                        icon: Icons.copy_rounded,
                        size: 30,
                        iconSize: 14,
                        color: c.sub2,
                        bg: Colors.transparent,
                        onTap: () {
                          if (_totp.text.trim().isEmpty) return;
                          ClipboardGuard.instance.copy(_totp.text.trim());
                          ScaffoldMessenger.of(context).showSnackBar(
                            const SnackBar(content: Text('TOTP Secret 已复制 · 30 秒后清除')),
                          );
                        },
                        tooltip: '复制',
                      ),
                      child: TextFormField(
                        controller: _totp,
                        style: TextStyle(
                          fontSize: 11.5,
                          fontWeight: FontWeight.w500,
                          color: c.sub,
                          fontFamily: 'monospace',
                        ),
                        decoration: bpInputDecoration(context, hint: 'Base32 或 otpauth://totp/...'),
                      ),
                    ),
                    const SizedBox(height: 8),
                    _fieldCard(
                      label: '备注',
                      child: TextFormField(
                        controller: _note,
                        maxLines: 3,
                        minLines: 2,
                        style: TextStyle(fontSize: 12.5, color: c.ink, height: 1.5),
                        decoration: bpInputDecoration(context, hint: '附加说明（可留空）'),
                      ),
                    ),
                    const SizedBox(height: 8),
                    Container(
                      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 10),
                      decoration: BoxDecoration(
                        color: c.card,
                        borderRadius: BorderRadius.circular(20),
                        border: Border.all(color: c.line),
                      ),
                      child: Row(
                        children: [
                          Icon(Icons.star_border, size: 17, color: c.sub),
                          const SizedBox(width: 8),
                          Expanded(
                            child: Text('收藏此条目',
                                style: TextStyle(fontSize: 13, color: c.ink)),
                          ),
                          Transform.scale(
                            scale: 0.82,
                            child: Switch(
                              value: _favorite,
                              activeThumbColor: Colors.white,
                              activeTrackColor: c.button,
                              inactiveThumbColor: Colors.white,
                              inactiveTrackColor: c.card3,
                              onChanged: (v) => setState(() => _favorite = v),
                            ),
                          ),
                        ],
                      ),
                    ),
                  ],
                ),
              ),
            ),
            Padding(
              padding: const EdgeInsets.fromLTRB(20, 8, 20, 24),
              child: FilledButton.icon(
                onPressed: _save,
                icon: const Icon(Icons.check, size: 18),
                label: Text(_isEdit ? '保存条目' : '保存条目'),
              ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _fieldCard({required String label, required Widget child, Widget? suffix}) {
    final c = BpColors.of(context);
    return Container(
      padding: const EdgeInsets.fromLTRB(16, 11, 10, 11),
      decoration: BoxDecoration(
        color: c.card,
        borderRadius: BorderRadius.circular(20),
        border: Border.all(color: c.line),
      ),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.center,
        children: [
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(label, style: TextStyle(fontSize: 11, color: c.sub2)),
                const SizedBox(height: 2),
                child,
              ],
            ),
          ),
          if (suffix != null) ...[const SizedBox(width: 6), suffix],
        ],
      ),
    );
  }
}

/// 密码生成器底部弹层（对齐原型：结果、复制、长度滑杆、四字符集开关、强度/熵、双按钮）
class _PasswordGeneratorSheet extends StatefulWidget {
  final String initial;
  const _PasswordGeneratorSheet({this.initial = ''});

  @override
  State<_PasswordGeneratorSheet> createState() => _PasswordGeneratorSheetState();
}

class _PasswordGeneratorSheetState extends State<_PasswordGeneratorSheet> {
  late String _password;
  int _length = 24;
  bool _upper = true;
  bool _lower = true;
  bool _digits = true;
  bool _symbols = true;

  @override
  void initState() {
    super.initState();
    _password = widget.initial.isNotEmpty
        ? widget.initial
        : PasswordGenerator.generate(length: _length);
  }

  void _regenerate() {
    setState(() {
      _password = PasswordGenerator.generate(
        length: _length,
        upper: _upper,
        lower: _lower,
        digits: _digits,
        symbols: _symbols,
      );
    });
  }

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    final bits = PasswordGenerator.entropyBits(
      length: _length,
      upper: _upper,
      lower: _lower,
      digits: _digits,
      symbols: _symbols,
    );
    final strength = PasswordGenerator.strengthLabel(bits);
    final strengthFraction = (bits / 140).clamp(0.1, 1.0);
    return Container(
      decoration: BoxDecoration(
        color: c.card,
        borderRadius: const BorderRadius.vertical(top: Radius.circular(26)),
      ),
      padding: EdgeInsets.fromLTRB(20, 10, 20, 20 + MediaQuery.of(context).viewInsets.bottom),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Center(
            child: Container(
              width: 36,
              height: 4,
              decoration: BoxDecoration(color: c.lineStrong, borderRadius: BorderRadius.circular(2)),
            ),
          ),
          const SizedBox(height: 16),
          Row(
            children: [
              Text('密码生成器',
                  style: TextStyle(fontSize: 18, fontWeight: FontWeight.w600, color: c.ink)),
              const Spacer(),
              BpIconBox(
                icon: Icons.refresh,
                size: 32,
                iconSize: 16,
                color: c.brand,
                bg: Colors.transparent,
                onTap: _regenerate,
                tooltip: '重新生成',
              ),
            ],
          ),
          const SizedBox(height: 14),
          // 生成结果
          Container(
            padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
            decoration: BoxDecoration(
              color: c.card2,
              borderRadius: BorderRadius.circular(18),
            ),
            child: Row(
              children: [
                Icon(Icons.key, size: 16, color: c.sub2),
                const SizedBox(width: 8),
                Expanded(
                  child: Text(
                    _password,
                    style: TextStyle(
                      fontSize: 13,
                      fontWeight: FontWeight.w500,
                      color: c.ink,
                      fontFamily: 'monospace',
                    ),
                  ),
                ),
                BpIconBox(
                  icon: Icons.copy_rounded,
                  size: 30,
                  iconSize: 14,
                  color: c.sub,
                  bg: Colors.transparent,
                  onTap: () {
                    ClipboardGuard.instance.copy(_password);
                    ScaffoldMessenger.of(context).showSnackBar(
                      const SnackBar(content: Text('已复制 · 30 秒后清除')),
                    );
                  },
                  tooltip: '复制',
                ),
              ],
            ),
          ),
          const SizedBox(height: 14),
          Row(
            children: [
              Text('长度', style: TextStyle(fontSize: 11, fontWeight: FontWeight.w500, color: c.sub)),
              const Spacer(),
              Text('$_length',
                  style: TextStyle(fontSize: 14, fontWeight: FontWeight.w600, color: c.ink)),
              const SizedBox(width: 3),
              Text('位', style: TextStyle(fontSize: 10, color: c.sub2)),
            ],
          ),
          Slider(
            value: _length.toDouble(),
            min: PasswordGenerator.minLength.toDouble(),
            max: PasswordGenerator.maxLength.toDouble(),
            divisions: PasswordGenerator.maxLength - PasswordGenerator.minLength,
            label: '$_length',
            activeColor: c.button,
            inactiveColor: c.card3,
            onChanged: (v) {
              setState(() => _length = v.round());
            },
            onChangeEnd: (_) => _regenerate(),
          ),
          Row(
            children: [
              Text('${PasswordGenerator.minLength}', style: TextStyle(fontSize: 9.5, color: c.sub2)),
              const Spacer(),
              Text('${PasswordGenerator.maxLength}', style: TextStyle(fontSize: 9.5, color: c.sub2)),
            ],
          ),
          const SizedBox(height: 12),
          Row(
            children: [
              Expanded(
                child: _toggleTile('大写 A–Z', _upper, (v) {
                  setState(() => _upper = v);
                  _regenerate();
                }),
              ),
              const SizedBox(width: 8),
              Expanded(
                child: _toggleTile('小写 a–z', _lower, (v) {
                  setState(() => _lower = v);
                  _regenerate();
                }),
              ),
            ],
          ),
          const SizedBox(height: 8),
          Row(
            children: [
              Expanded(
                child: _toggleTile('数字 0–9', _digits, (v) {
                  setState(() => _digits = v);
                  _regenerate();
                }),
              ),
              const SizedBox(width: 8),
              Expanded(
                child: _toggleTile('符号 !@#', _symbols, (v) {
                  setState(() => _symbols = v);
                  _regenerate();
                }),
              ),
            ],
          ),
          const SizedBox(height: 14),
          Row(
            children: [
              Text('强度', style: TextStyle(fontSize: 10.5, color: c.sub2)),
              const SizedBox(width: 10),
              Expanded(
                child: ClipRRect(
                  borderRadius: BorderRadius.circular(3),
                  child: LinearProgressIndicator(
                    value: strengthFraction,
                    minHeight: 5,
                    backgroundColor: c.card3,
                    color: c.brand,
                  ),
                ),
              ),
              const SizedBox(width: 10),
              Text(strength, style: TextStyle(fontSize: 10.5, fontWeight: FontWeight.w600, color: c.brand)),
            ],
          ),
          const SizedBox(height: 6),
          Align(
            alignment: Alignment.centerRight,
            child: Text('熵值 ${bits.round()} bit', style: TextStyle(fontSize: 9.5, color: c.sub2)),
          ),
          const SizedBox(height: 14),
          Row(
            children: [
              Expanded(
                child: OutlinedButton.icon(
                  onPressed: _regenerate,
                  icon: const Icon(Icons.refresh, size: 16),
                  label: const Text('重新生成'),
                  style: OutlinedButton.styleFrom(minimumSize: const Size.fromHeight(46)),
                ),
              ),
              const SizedBox(width: 10),
              Expanded(
                child: FilledButton.icon(
                  onPressed: () => Navigator.pop(context, _password),
                  icon: const Icon(Icons.check, size: 16),
                  label: const Text('使用此密码'),
                  style: FilledButton.styleFrom(minimumSize: const Size.fromHeight(46)),
                ),
              ),
            ],
          ),
        ],
      ),
    );
  }

  Widget _toggleTile(String label, bool value, ValueChanged<bool> onChanged) {
    final c = BpColors.of(context);
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 7),
      decoration: BoxDecoration(
        color: c.card2,
        borderRadius: BorderRadius.circular(16),
      ),
      child: Row(
        children: [
          Expanded(
            child: Text(label,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(fontSize: 11.5, fontWeight: FontWeight.w500, color: c.ink)),
          ),
          Transform.scale(
            scale: 0.66,
            child: Switch(
              value: value,
              activeThumbColor: Colors.white,
              activeTrackColor: c.button,
              inactiveThumbColor: Colors.white,
              inactiveTrackColor: c.card3,
              onChanged: onChanged,
            ),
          ),
        ],
      ),
    );
  }
}
