import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import '../models/vault_models.dart';
import '../services/vault_provider.dart';
import 'entry_detail_screen.dart';
import 'entry_edit_screen.dart';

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
            v.isDecrypted ? '${v.vaultName}（${v.entries.length}）' : 'byte-pass',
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
            builder: (_, v, __) => Padding(
              padding: const EdgeInsets.only(right: 4),
              child: Stack(
                children: [
                  IconButton(
                    icon: const Icon(Icons.sync),
                    tooltip: '同步',
                    onPressed: () => Navigator.pushNamed(context, '/sync'),
                  ),
                  if (v.hasUnsyncedChanges)
                    const Positioned(
                      right: 8,
                      top: 8,
                      child: CircleAvatar(radius: 4, backgroundColor: Color(0xFFE5484D)),
                    ),
                ],
              ),
            ),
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
              child: const Icon(Icons.add),
              onPressed: () => Navigator.push(
                context,
                MaterialPageRoute(builder: (_) => const EntryEditScreen()),
              ),
            ),
    );
  }

  Widget _emptyState(BuildContext ctx) {
    return Center(
      child: Column(
        mainAxisAlignment: MainAxisAlignment.center,
        children: [
          Icon(Icons.lock_outline, size: 72, color: Colors.grey.shade600),
          const SizedBox(height: 16),
          Text('尚未同步保险库', style: Theme.of(ctx).textTheme.headlineSmall),
          const SizedBox(height: 8),
          Text(
            '在桌面端开启同步服务器\n然后配对并拉取',
            textAlign: TextAlign.center,
            style: TextStyle(color: Colors.grey.shade400),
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
    return Center(
      child: Column(
        mainAxisAlignment: MainAxisAlignment.center,
        children: [
          Icon(Icons.lock_clock, size: 72, color: Colors.grey.shade600),
          const SizedBox(height: 16),
          Text('vault 已同步但未解密', style: Theme.of(ctx).textTheme.headlineSmall),
          const SizedBox(height: 8),
          Text(
            'revision ${vault.localRevision}\n点击下方拉取并解密',
            textAlign: TextAlign.center,
            style: TextStyle(color: Colors.grey.shade400),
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
      children: [
        // 搜索栏（回收站模式下检索标题/用户名）
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 8, 16, 4),
          child: TextField(
            onChanged: vault.setSearchQuery,
            decoration: InputDecoration(
              hintText: _trashMode ? '搜索回收站...' : '搜索标题、用户名、URL...',
              prefixIcon: const Icon(Icons.search),
              suffixIcon: vault.searchQuery.isNotEmpty
                  ? IconButton(
                      icon: const Icon(Icons.clear),
                      onPressed: () {
                        vault.setSearchQuery('');
                      },
                    )
                  : null,
              border: OutlineInputBorder(borderRadius: BorderRadius.circular(12)),
              isDense: true,
            ),
          ),
        ),
        // 分类/收藏/回收站筛选
        SizedBox(
          height: 40,
          child: ListView(
            scrollDirection: Axis.horizontal,
            padding: const EdgeInsets.symmetric(horizontal: 16),
            children: [
              _filterChip(ctx, '全部', !_trashMode && _categoryFilter == null && !_favOnly, () {
                setState(() {
                  _categoryFilter = null;
                  _favOnly = false;
                  _trashMode = false;
                });
              }),
              if (!_trashMode) ...[
                _filterChip(ctx, '收藏', _favOnly, () {
                  setState(() {
                    _favOnly = !_favOnly;
                    if (_favOnly) _categoryFilter = null;
                  });
                }),
                for (final c in vault.categories)
                  _filterChip(ctx, c, _categoryFilter == c, () {
                    setState(() {
                      _categoryFilter = _categoryFilter == c ? null : c;
                      if (_categoryFilter != null) _favOnly = false;
                    });
                  }),
              ],
              _filterChip(ctx, '回收站', _trashMode, () {
                setState(() => _trashMode = !_trashMode);
              }),
            ],
          ),
        ),
        // 状态条（仅同步中显示）
        if (vault.isSyncing)
          LinearProgressIndicator(
            backgroundColor: Colors.transparent,
            valueColor: AlwaysStoppedAnimation(Theme.of(ctx).colorScheme.primary),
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
                              style: TextStyle(color: Colors.grey.shade500),
                            ),
                          ),
                        ],
                      )
                    : ListView.builder(
                        padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 4),
                        itemCount: shown.length,
                        itemBuilder: (ctx, i) => _entryTile(ctx, shown[i]),
                      ),
          ),
        ),
      ],
    );
  }

  /// 回收站列表：条目 + 恢复按钮（恢复为待推送修改）
  Widget _trashList(BuildContext ctx, VaultProvider vault) {
    final trash = vault.trashEntries;
    if (trash.isEmpty) {
      return ListView(
        children: [
          const SizedBox(height: 80),
          Center(
            child: Text('回收站为空', style: TextStyle(color: Colors.grey.shade500)),
          ),
        ],
      );
    }
    return ListView.builder(
      padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 4),
      itemCount: trash.length,
      itemBuilder: (ctx, i) {
        final e = trash[i];
        return ListTile(
          leading: Icon(Icons.delete_outline, color: Colors.grey.shade500),
          title: Text(
            e.title,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(color: Colors.grey.shade500),
          ),
          subtitle: Text(
            e.username.isEmpty ? e.url : e.username,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(color: Colors.grey.shade600, fontSize: 13),
          ),
          trailing: TextButton.icon(
            icon: const Icon(Icons.restore, size: 16),
            label: const Text('恢复'),
            onPressed: () {
              vault.restoreEntry(e.id);
              ScaffoldMessenger.of(ctx).showSnackBar(
                SnackBar(
                  content: Text('「${e.title}」已恢复（待推送）'),
                  duration: const Duration(seconds: 2),
                ),
              );
            },
          ),
        );
      },
    );
  }

  Widget _filterChip(BuildContext ctx, String label, bool active, VoidCallback onTap) {
    final cs = Theme.of(ctx).colorScheme;
    return Padding(
      padding: const EdgeInsets.only(right: 8),
      child: FilterChip(
        label: Text(label),
        selected: active,
        onSelected: (_) => onTap(),
        showCheckmark: false,
        selectedColor: cs.primaryContainer,
        labelStyle: TextStyle(
          color: active ? cs.onPrimaryContainer : cs.onSurfaceVariant,
          fontSize: 12.5,
        ),
        visualDensity: VisualDensity.compact,
      ),
    );
  }

  /// 首字母头像：颜色由标题哈希决定（同一站点颜色稳定）
  Widget _entryTile(BuildContext ctx, Entry entry) {
    final title = entry.title.trim();
    final letter = title.isEmpty ? '?' : title[0].toUpperCase();
    final colors = Theme.of(ctx).colorScheme;
    final palette = [
      colors.primary,
      colors.secondary,
      colors.tertiary,
      colors.primaryContainer,
      colors.secondaryContainer,
    ];
    final color = palette[title.hashCode.abs() % palette.length];

    return ListTile(
      leading: CircleAvatar(
        backgroundColor: Color.alphaBlend(color.withOpacity(0.28), colors.surface),
        child: Text(
          letter,
          style: TextStyle(
            fontWeight: FontWeight.w700,
            fontSize: 15,
            color: color,
          ),
        ),
      ),
      title: Text(
        entry.title,
        style: const TextStyle(fontWeight: FontWeight.w500),
        maxLines: 1,
        overflow: TextOverflow.ellipsis,
      ),
      subtitle: Text(
        entry.username.isEmpty ? entry.url : entry.username,
        maxLines: 1,
        overflow: TextOverflow.ellipsis,
        style: TextStyle(color: Colors.grey.shade500, fontSize: 13),
      ),
      trailing: entry.favorite
          ? Icon(Icons.star, size: 18, color: Colors.amber.shade400)
          : null,
      onTap: () {
        Navigator.push(
          ctx,
          MaterialPageRoute(
            builder: (_) => EntryDetailScreen(entryId: entry.id),
          ),
        );
      },
    );
  }
}
