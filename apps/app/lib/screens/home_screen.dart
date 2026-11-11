import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import '../models/vault_models.dart';
import '../services/vault_provider.dart';
import '../theme/bp_theme.dart';
import 'entry_detail_screen.dart';
import 'entry_edit_screen.dart';

/// 首页：保险库列表
///
/// 大标题 + 搜索胶囊 + 筛选胶囊 + 白卡条目列表（分类色块首字）。
class HomeScreen extends StatefulWidget {
  const HomeScreen({super.key});

  @override
  State<HomeScreen> createState() => _HomeScreenState();
}

class _HomeScreenState extends State<HomeScreen> {
  String? _categoryFilter; // null = 全部
  bool _favOnly = false;
  bool _trashMode = false; // 回收站视图

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: Consumer<VaultProvider>(
          builder: (_, v, __) => Text(
            v.isDecrypted ? v.vaultName : 'byte-pass',
          ),
        ),
        actions: [
          // 手动锁定（清解密数据，密文与配对保留）
          Consumer<VaultProvider>(
            builder: (_, v, __) => IconButton(
              icon: const Icon(Icons.lock_outline),
              tooltip: '锁定',
              onPressed: v.isDecrypted ? v.lockLocal : null,
            ),
          ),
          // 同步入口：本地有未推送修改时挂红点徽标
          Consumer<VaultProvider>(
            builder: (ctx, v, __) {
              final c = BpColors.of(ctx);
              return Padding(
                padding: const EdgeInsets.only(right: 4),
                child: Stack(
                  children: [
                    IconButton(
                      icon: const Icon(Icons.sync),
                      tooltip: '同步',
                      onPressed: () => Navigator.pushNamed(context, '/sync'),
                    ),
                    if (v.hasUnsyncedChanges)
                      Positioned(
                        right: 8,
                        top: 8,
                        child: CircleAvatar(radius: 4, backgroundColor: c.danger),
                      ),
                  ],
                ),
              );
            },
          ),
        ],
      ),
      body: Consumer<VaultProvider>(
        builder: (ctx, vault, _) {
          if (!vault.hasVault) return _emptyState(ctx);
          if (!vault.isDecrypted) return _lockedState(ctx, vault);
          return _entryList(ctx, vault);
        },
      ),
      // 新增条目（本地创建，推送后同步到桌面端）；回收站视图下隐藏
      floatingActionButton: _trashMode
          ? null
          : FloatingActionButton(
              tooltip: '新增条目',
              backgroundColor: BpColors.of(context).brand,
              foregroundColor: Colors.white,
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16)),
              child: const Icon(Icons.add),
              onPressed: () => Navigator.push(
                context,
                MaterialPageRoute(builder: (_) => const EntryEditScreen()),
              ),
            ),
    );
  }

  Widget _emptyState(BuildContext ctx) {
    final c = BpColors.of(ctx);
    return Center(
      child: Column(
        mainAxisAlignment: MainAxisAlignment.center,
        children: [
          Icon(Icons.lock_outline, size: 72, color: c.sub),
          const SizedBox(height: 16),
          Text('尚未同步保险库', style: Theme.of(ctx).textTheme.headlineSmall),
          const SizedBox(height: 8),
          Text(
            '在桌面端开启同步服务器\n然后配对并拉取',
            textAlign: TextAlign.center,
            style: TextStyle(color: c.sub),
          ),
          const SizedBox(height: 24),
          FilledButton.icon(
            icon: const Icon(Icons.sync),
            label: const Text('去同步'),
            onPressed: () => Navigator.pushNamed(ctx, '/sync'),
          ),
        ],
      ),
    );
  }

  Widget _lockedState(BuildContext ctx, VaultProvider vault) {
    final c = BpColors.of(ctx);
    return Center(
      child: Column(
        mainAxisAlignment: MainAxisAlignment.center,
        children: [
          Icon(Icons.lock_clock, size: 72, color: c.sub),
          const SizedBox(height: 16),
          Text('vault 已同步但未解密', style: Theme.of(ctx).textTheme.headlineSmall),
          const SizedBox(height: 8),
          Text(
            'revision ${vault.localRevision}\n点击下方拉取并解密',
            textAlign: TextAlign.center,
            style: TextStyle(color: c.sub),
          ),
          const SizedBox(height: 24),
          FilledButton.icon(
            icon: const Icon(Icons.lock_open),
            label: const Text('拉取并解密'),
            onPressed: () async {
              final err = await vault.pullAndDecrypt();
              if (err != null && ctx.mounted) {
                ScaffoldMessenger.of(ctx).showSnackBar(SnackBar(content: Text(err)));
              }
            },
          ),
        ],
      ),
    );
  }

  Widget _entryList(BuildContext ctx, VaultProvider vault) {
    final shown = vault.entries.where((e) {
      if (_favOnly && !e.favorite) return false;
      if (_categoryFilter != null && e.category != _categoryFilter) return false;
      return true;
    }).toList();

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        // 大标题 + 条目计数徽标
        Padding(
          padding: const EdgeInsets.fromLTRB(20, 8, 20, 0),
          child: Row(
            children: [
              Text(
                _trashMode ? '回收站' : '全部条目',
                style: const TextStyle(fontSize: 28, fontWeight: FontWeight.w800, letterSpacing: -0.5),
              ),
              const SizedBox(width: 10),
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 3),
                decoration: BoxDecoration(
                  color: BpColors.of(ctx).card,
                  borderRadius: BorderRadius.circular(999),
                  border: Border.all(color: BpColors.of(ctx).line),
                ),
                child: Text(
                  '${_trashMode ? vault.trashEntries.length : shown.length}',
                  style: TextStyle(fontSize: 12.5, fontWeight: FontWeight.w700, color: BpColors.of(ctx).sub),
                ),
              ),
            ],
          ),
        ),
        // 搜索栏（回收站模式下检索标题/用户名）
        Padding(
          padding: const EdgeInsets.fromLTRB(20, 12, 20, 4),
          child: _searchPill(ctx, vault),
        ),
        // 分类/收藏/回收站筛选
        SizedBox(
          height: 40,
          child: ListView(
            scrollDirection: Axis.horizontal,
            padding: const EdgeInsets.symmetric(horizontal: 20),
            children: [
              _pill(ctx, '全部', !_trashMode && _categoryFilter == null && !_favOnly, () {
                setState(() {
                  _categoryFilter = null;
                  _favOnly = false;
                  _trashMode = false;
                });
              }),
              if (!_trashMode) ...[
                _pill(ctx, '收藏', _favOnly, () {
                  setState(() {
                    _favOnly = !_favOnly;
                    if (_favOnly) _categoryFilter = null;
                  });
                }),
                for (final cat in vault.categories)
                  _pill(ctx, cat, _categoryFilter == cat, () {
                    setState(() {
                      _categoryFilter = _categoryFilter == cat ? null : cat;
                      if (_categoryFilter != null) _favOnly = false;
                    });
                  }),
              ],
              _pill(ctx, '回收站', _trashMode, () {
                setState(() => _trashMode = !_trashMode);
              }),
            ],
          ),
        ),
        // 状态条（仅同步中显示）
        if (vault.isSyncing)
          LinearProgressIndicator(
            backgroundColor: Colors.transparent,
            valueColor: AlwaysStoppedAnimation(BpColors.of(ctx).brand),
          ),
        // 条目列表（下拉刷新 = 重新拉取解密）；回收站视图渲染已删除项
        Expanded(
          child: RefreshIndicator(
            onRefresh: () async {
              final err = await vault.pullAndDecrypt();
              if (err != null && ctx.mounted) {
                ScaffoldMessenger.of(ctx).showSnackBar(SnackBar(content: Text(err)));
              }
            },
            child: _trashMode
                ? _trashList(ctx, vault)
                : shown.isEmpty
                    ? ListView( // 保证空态也可下拉刷新
                        children: [
                          const SizedBox(height: 80),
                          Center(
                            child: Text(
                              vault.searchQuery.isNotEmpty ? '无匹配结果' : '暂无条目',
                              style: TextStyle(color: BpColors.of(ctx).sub),
                            ),
                          ),
                        ],
                      )
                    : ListView.builder(
                        padding: const EdgeInsets.fromLTRB(16, 4, 16, 88),
                        itemCount: shown.length,
                        itemBuilder: (ctx, i) => _entryTile(ctx, shown[i], i == shown.length - 1),
                      ),
          ),
        ),
      ],
    );
  }

  /// 搜索胶囊（无边框圆角，前缀放大镜）
  Widget _searchPill(BuildContext ctx, VaultProvider vault) {
    final c = BpColors.of(ctx);
    return Container(
      decoration: BoxDecoration(
        color: Color.lerp(c.bg, c.ink, 0.06),
        borderRadius: BorderRadius.circular(999),
      ),
      child: TextField(
        onChanged: vault.setSearchQuery,
        style: const TextStyle(fontSize: 14.5),
        decoration: InputDecoration(
          hintText: _trashMode ? '搜索回收站...' : '搜索标题、用户名、URL...',
          prefixIcon: Icon(Icons.search, size: 20, color: c.sub),
          suffixIcon: vault.searchQuery.isNotEmpty
              ? IconButton(
                  icon: Icon(Icons.clear, size: 18, color: c.sub),
                  onPressed: () => vault.setSearchQuery(''),
                )
              : null,
          border: InputBorder.none,
          enabledBorder: InputBorder.none,
          focusedBorder: InputBorder.none,
          contentPadding: const EdgeInsets.symmetric(vertical: 12),
        ),
      ),
    );
  }

  /// 筛选胶囊：激活=墨色填充白字，未激活=卡面+细描边
  Widget _pill(BuildContext ctx, String label, bool active, VoidCallback onTap) {
    final c = BpColors.of(ctx);
    return Padding(
      padding: const EdgeInsets.only(right: 8),
      child: GestureDetector(
        onTap: onTap,
        child: Container(
          padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 7),
          decoration: BoxDecoration(
            color: active ? c.ink : c.card,
            borderRadius: BorderRadius.circular(999),
            border: active ? null : Border.all(color: c.line),
          ),
          child: Text(
            label,
            style: TextStyle(
              fontSize: 13.5,
              fontWeight: FontWeight.w600,
              color: active ? c.bg : c.sub,
            ),
          ),
        ),
      ),
    );
  }

  /// 回收站列表：白卡容器 + 灰化条目 + 恢复按钮
  Widget _trashList(BuildContext ctx, VaultProvider vault) {
    final c = BpColors.of(ctx);
    final trash = vault.trashEntries;
    if (trash.isEmpty) {
      return ListView(
        children: [
          const SizedBox(height: 80),
          Center(child: Text('回收站为空', style: TextStyle(color: c.sub))),
        ],
      );
    }
    return ListView.builder(
      padding: const EdgeInsets.fromLTRB(16, 4, 16, 88),
      itemCount: trash.length,
      itemBuilder: (ctx, i) {
        final e = trash[i];
        final last = i == trash.length - 1;
        return _cardRow(
          ctx,
          leading: Container(
            width: 40,
            height: 40,
            decoration: BoxDecoration(
              color: Color.lerp(c.line, c.bg, 0.4),
              borderRadius: BorderRadius.circular(12),
            ),
            child: Icon(Icons.delete_outline, size: 20, color: c.sub),
          ),
          title: e.title,
          titleColor: c.sub,
          subtitle: e.username.isEmpty ? e.url : e.username,
          trailing: TextButton(
            onPressed: () {
              vault.restoreEntry(e.id);
              ScaffoldMessenger.of(ctx).showSnackBar(
                SnackBar(
                  content: Text('「${e.title}」已恢复（待推送）'),
                  duration: const Duration(seconds: 2),
                ),
              );
            },
            child: const Text('恢复'),
          ),
          last: last,
          onTap: null,
        );
      },
    );
  }

  /// 条目行：分类色块首字 + 标题 + 用户名 + TOTP 徽标
  Widget _entryTile(BuildContext ctx, Entry entry, bool last) {
    final c = BpColors.of(ctx);
    final color = c.tileFor(entry.title);
    final letter = entry.title.isEmpty
        ? '?'
        : entry.title.trim()[0].toUpperCase();
    return _cardRow(
      ctx,
      leading: Container(
        width: 40,
        height: 40,
        decoration: BoxDecoration(
          color: color,
          borderRadius: BorderRadius.circular(12),
        ),
        child: Center(
          child: Text(
            letter,
            style: const TextStyle(
              color: Colors.white,
              fontWeight: FontWeight.w800,
              fontSize: 17,
            ),
          ),
        ),
      ),
      title: entry.title,
      subtitle: entry.username.isEmpty ? entry.url : entry.username,
      star: entry.favorite,
      totp: entry.totpSecret.isNotEmpty,
      last: last,
      onTap: () {
        Navigator.push(
          ctx,
          MaterialPageRoute(builder: (_) => EntryDetailScreen(entryId: entry.id)),
        );
      },
    );
  }

  /// 白卡列表行（统一圆角/分隔线/按压反馈）
  Widget _cardRow(
    BuildContext ctx, {
    required Widget leading,
    required String title,
    Color? titleColor,
    required String subtitle,
    Widget? trailing,
    bool star = false,
    bool totp = false,
    bool last = false,
    VoidCallback? onTap,
  }) {
    final c = BpColors.of(ctx);
    return Container(
      decoration: BoxDecoration(
        color: c.card,
        borderRadius: _rowRadius(last),
      ),
      child: InkWell(
        onTap: onTap,
        borderRadius: _rowRadius(last),
        child: Column(
          children: [
            Padding(
              padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 11),
              child: Row(
                children: [
                  leading,
                  const SizedBox(width: 12),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Row(
                          mainAxisSize: MainAxisSize.min,
                          children: [
                            Flexible(
                              child: Text(
                                title,
                                maxLines: 1,
                                overflow: TextOverflow.ellipsis,
                                style: TextStyle(
                                  fontSize: 15.5,
                                  fontWeight: FontWeight.w700,
                                  color: titleColor ?? c.ink,
                                ),
                              ),
                            ),
                            if (star) ...[
                              const SizedBox(width: 5),
                              Icon(Icons.star, size: 14, color: c.star),
                            ],
                          ],
                        ),
                        const SizedBox(height: 1),
                        Text(
                          subtitle,
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: TextStyle(fontSize: 13.5, color: c.sub),
                        ),
                      ],
                    ),
                  ),
                  if (totp) ...[
                    const SizedBox(width: 8),
                    Container(
                      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
                      decoration: BoxDecoration(
                        color: c.brand.withValues(alpha: 0.1),
                        borderRadius: BorderRadius.circular(6),
                      ),
                      child: Text(
                        '码',
                        style: TextStyle(
                          fontSize: 12,
                          fontWeight: FontWeight.w700,
                          color: c.brand,
                        ),
                      ),
                    ),
                  ],
                  if (trailing != null) trailing,
                  const SizedBox(width: 2),
                  Icon(Icons.chevron_right, size: 18, color: c.sub),
                ],
              ),
            ),
            if (!last) Divider(height: 1, indent: 66, endIndent: 0, color: c.line),
          ],
        ),
      ),
    );
  }

  /// 首行带顶部圆角、末行带底部圆角（拼成一张整卡）
  BorderRadius _rowRadius(bool last) => BorderRadius.vertical(
        top: const Radius.circular(18),
        bottom: last ? const Radius.circular(18) : Radius.zero,
      );
}
