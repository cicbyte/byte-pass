import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import '../models/vault_models.dart';
import '../services/vault_provider.dart';
import '../theme/bp_theme.dart';
import '../widgets/bp_ui.dart';
import '../widgets/vault_picker.dart';
import 'entry_detail_screen.dart';
import 'entry_edit_screen.dart';
import 'locked_vault_view.dart';
import 'sync_screen.dart';

/// 保险库首页（灵光风格：圆形头钮 + 衬线大标题 + 白色软卡片条目 + 底部 Tab）
class HomeScreen extends StatefulWidget {
  const HomeScreen({super.key});

  @override
  State<HomeScreen> createState() => _HomeScreenState();
}

class _HomeScreenState extends State<HomeScreen> {
  final _searchCtrl = TextEditingController();
  String? _categoryFilter;
  bool _favOnly = false;
  bool _trashMode = false;
  bool _showCategories = false;
  bool _showSearch = false;

  @override
  void dispose() {
    _searchCtrl.dispose();
    super.dispose();
  }

  void _setQuery(VaultProvider vault, String q) {
    _searchCtrl.text = q;
    _searchCtrl.selection = TextSelection.collapsed(offset: q.length);
    vault.setSearchQuery(q);
  }

  @override
  Widget build(BuildContext context) {
    return Consumer<VaultProvider>(
      builder: (ctx, vault, _) {
        final decrypted = vault.isDecrypted;
        return SafeArea(
          bottom: false,
          child: !decrypted
              ? (vault.syncConfig != null
                  ? LockedVaultView(
                      vault: vault,
                      onOpenSync: () => _openSync(ctx),
                    )
                  : _UnpairedView(vault: vault))
              : _vaultView(ctx, vault),
        );
      },
    );
  }

  Widget _vaultView(BuildContext ctx, VaultProvider vault) {
    final c = BpColors.of(ctx);
    final isSearching = vault.searchQuery.isNotEmpty;
    final all = vault.entries;
    final favCount = all.where((e) => e.favorite).length;
    final trashCount = vault.trashEntries.length;
    final catCounts = <String, int>{};
    for (final e in all) {
      if (e.category.isNotEmpty) {
        catCounts[e.category] = (catCounts[e.category] ?? 0) + 1;
      }
    }

    final shown = all.where((e) {
      if (_favOnly && !e.favorite) return false;
      if (_categoryFilter != null && e.category != _categoryFilter) return false;
      return true;
    }).toList();

    final now = DateTime.now();
    final dateLabel = '${now.month}/${now.day}';

    return Column(
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(20, 8, 20, 0),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(
                children: [
                  BpIconBox(
                    icon: _showSearch ? Icons.close : Icons.search,
                    size: 42,
                    iconSize: 20,
                    onTap: () {
                      setState(() => _showSearch = !_showSearch);
                      if (!_showSearch && vault.searchQuery.isNotEmpty) {
                        _setQuery(vault, '');
                      }
                    },
                    tooltip: _showSearch ? '关闭搜索' : '搜索',
                  ),
                  const Spacer(),
                  _ConnectPill(
                    paired: true,
                    unsynced: vault.hasUnsyncedChanges,
                    label: vault.hasUnsyncedChanges ? '同步 · ${vault.pendingCount}' : '连接服务',
                    onTap: () => _openSync(ctx),
                  ),
                  const SizedBox(width: 8),
                  BpIconBox(icon: Icons.lock_outline, size: 42, iconSize: 18, onTap: vault.lockLocal, tooltip: '锁定'),
                  const SizedBox(width: 8),
                  BpIconBox(
                    icon: Icons.add,
                    size: 42,
                    iconSize: 22,
                    bg: c.button,
                    color: c.buttonText,
                    border: false,
                    onTap: () => Navigator.push(
                      ctx,
                      MaterialPageRoute(builder: (_) => const EntryEditScreen()),
                    ),
                    tooltip: '新增条目',
                  ),
                ],
              ),
              const SizedBox(height: 18),
              Row(
                children: [
                  Text(
                    dateLabel,
                    style: bpSerif(ctx, size: 18, weight: FontWeight.w400, color: c.sub, height: 1.2),
                  ),
                  const SizedBox(width: 10),
                  VaultChip(vault: vault),
                ],
              ),
              const SizedBox(height: 6),
              Text(
                _trashMode ? '回收站' : '妥善保管的\n每一个密码',
                style: bpSerif(ctx, size: 32, weight: FontWeight.w500, height: 1.35),
              ),
              if (_showSearch) ...[
                const SizedBox(height: 14),
                Container(
                  height: 46,
                  padding: const EdgeInsets.symmetric(horizontal: 16),
                  decoration: BoxDecoration(
                    color: c.card,
                    borderRadius: BorderRadius.circular(999),
                    border: Border.all(color: c.line),
                  ),
                  child: Row(
                    children: [
                      Icon(Icons.search, size: 18, color: c.sub2),
                      const SizedBox(width: 8),
                      Expanded(
                        child: TextField(
                          controller: _searchCtrl,
                          autofocus: true,
                          onChanged: (q) {
                            vault.setSearchQuery(q);
                            setState(() {});
                          },
                          style: TextStyle(fontSize: 14, color: c.ink),
                          decoration: bpInputDecoration(ctx, hint: '搜索标题、用户名、网址或分类'),
                        ),
                      ),
                      if (vault.searchQuery.isNotEmpty)
                        GestureDetector(
                          onTap: () {
                            _setQuery(vault, '');
                            setState(() {});
                          },
                          child: Icon(Icons.close, size: 17, color: c.sub2),
                        ),
                    ],
                  ),
                ),
              ],
              const SizedBox(height: 14),
              _FilterTabs(
                allCount: all.length,
                favCount: favCount,
                trashCount: trashCount,
                active: _trashMode ? 'trash' : (_favOnly ? 'fav' : (_categoryFilter != null ? 'category' : 'all')),
                onAll: () => setState(() {
                  _trashMode = false;
                  _favOnly = false;
                  _categoryFilter = null;
                  _showCategories = false;
                }),
                onFav: () => setState(() {
                  _trashMode = false;
                  _favOnly = !_favOnly;
                  _categoryFilter = null;
                }),
                onCategory: () => setState(() {
                  _trashMode = false;
                  _favOnly = false;
                  _showCategories = !_showCategories;
                }),
                onTrash: () => setState(() {
                  _trashMode = !_trashMode;
                  _favOnly = false;
                  _categoryFilter = null;
                  _showCategories = false;
                }),
              ),
              if (!_trashMode && _showCategories) ...[
                const SizedBox(height: 12),
                _CategoryTray(
                  counts: catCounts,
                  selected: _categoryFilter,
                  onSelect: (cat) => setState(() {
                    _categoryFilter = _categoryFilter == cat ? null : cat;
                  }),
                  onClear: () => setState(() {
                    _categoryFilter = null;
                    _showCategories = false;
                  }),
                ),
              ],
            ],
          ),
        ),
        Expanded(
          child: _trashMode
              ? ListView(
                  padding: const EdgeInsets.fromLTRB(20, 14, 20, 24),
                  children: [_TrashSection(vault: vault)],
                )
              : all.isEmpty && !isSearching
                  ? _EmptyEntries(query: '', onClear: () {})
                  : ListView(
                      padding: const EdgeInsets.fromLTRB(20, 14, 20, 24),
                      children: [
                        if (isSearching) ...[
                          Text('${shown.length} 个结果',
                              style: TextStyle(fontSize: 12, color: c.sub2)),
                          const SizedBox(height: 8),
                        ],
                        if (shown.isEmpty)
                          _EmptyEntries(query: vault.searchQuery, onClear: () {
                            _setQuery(vault, '');
                            setState(() {});
                          })
                        else
                          for (final e in shown)
                            Padding(
                              padding: const EdgeInsets.only(bottom: 12),
                              child: _EntryCard(
                                entry: e,
                                query: vault.searchQuery,
                                onTap: () => Navigator.push(
                                  ctx,
                                  MaterialPageRoute(
                                    builder: (_) => EntryDetailScreen(entryId: e.id),
                                  ),
                                ),
                              ),
                            ),
                      ],
                    ),
        ),
      ],
    );
  }

  void _openSync(BuildContext ctx) {
    Navigator.push(ctx, MaterialPageRoute(builder: (_) => const SyncScreen()));
  }
}

/// 右上角胶囊按钮（连接服务 / 同步）
class _ConnectPill extends StatelessWidget {
  final bool paired;
  final bool unsynced;
  final String label;
  final VoidCallback onTap;
  const _ConnectPill({
    required this.paired,
    required this.unsynced,
    required this.label,
    required this.onTap,
  });

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    return Material(
      color: c.card,
      borderRadius: BorderRadius.circular(999),
      child: InkWell(
        onTap: onTap,
        borderRadius: BorderRadius.circular(999),
        child: Container(
          height: 42,
          padding: const EdgeInsets.symmetric(horizontal: 14),
          decoration: BoxDecoration(
            borderRadius: BorderRadius.circular(999),
            border: Border.all(color: c.line),
          ),
          child: Row(
            mainAxisSize: MainAxisSize.min,
            children: [
              Icon(
                unsynced ? Icons.sync : (paired ? Icons.grid_view_rounded : Icons.link_off),
                size: 16,
                color: unsynced ? c.amber : c.ink,
              ),
              const SizedBox(width: 6),
              Text(
                label,
                style: TextStyle(
                  fontSize: 13,
                  fontWeight: FontWeight.w500,
                  color: unsynced ? c.amber : c.ink,
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

/// 下划线页签：全部 / 收藏 / 分类 / 回收站
class _FilterTabs extends StatelessWidget {
  final int allCount;
  final int favCount;
  final int trashCount;
  final String active;
  final VoidCallback onAll;
  final VoidCallback onFav;
  final VoidCallback onCategory;
  final VoidCallback onTrash;

  const _FilterTabs({
    required this.allCount,
    required this.favCount,
    required this.trashCount,
    required this.active,
    required this.onAll,
    required this.onFav,
    required this.onCategory,
    required this.onTrash,
  });

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    Widget tab(String label, String key, VoidCallback onTap) {
      final selected = active == key;
      return GestureDetector(
        behavior: HitTestBehavior.opaque,
        onTap: onTap,
        child: Padding(
          padding: const EdgeInsets.only(right: 18),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(
                label,
                style: TextStyle(
                  fontSize: 14.5,
                  fontWeight: selected ? FontWeight.w600 : FontWeight.w400,
                  color: selected ? c.ink : c.sub2,
                ),
              ),
              const SizedBox(height: 5),
              Container(
                height: 2.5,
                width: selected ? 22 : 0,
                decoration: BoxDecoration(
                  color: c.ink,
                  borderRadius: BorderRadius.circular(2),
                ),
              ),
            ],
          ),
        ),
      );
    }

    return SingleChildScrollView(
      scrollDirection: Axis.horizontal,
      child: Row(
        children: [
          tab('全部 $allCount', 'all', onAll),
          tab('收藏 $favCount', 'fav', onFav),
          tab('分类', 'category', onCategory),
          tab('回收站 $trashCount', 'trash', onTrash),
        ],
      ),
    );
  }
}

/// 分类托盘
class _CategoryTray extends StatelessWidget {
  final Map<String, int> counts;
  final String? selected;
  final ValueChanged<String> onSelect;
  final VoidCallback onClear;

  const _CategoryTray({
    required this.counts,
    required this.selected,
    required this.onSelect,
    required this.onClear,
  });

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    final items = counts.entries.toList()..sort((a, b) => b.value.compareTo(a.value));
    return Container(
      padding: const EdgeInsets.all(14),
      decoration: BoxDecoration(
        color: c.card,
        borderRadius: BorderRadius.circular(22),
        border: Border.all(color: c.line),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Text('选择分类', style: TextStyle(fontSize: 12, color: c.sub2)),
              const Spacer(),
              GestureDetector(
                onTap: onClear,
                child: Text('清除筛选', style: TextStyle(fontSize: 12, color: c.sub)),
              ),
            ],
          ),
          const SizedBox(height: 10),
          if (items.isEmpty)
            Text('暂无分类', style: TextStyle(fontSize: 12.5, color: c.sub2))
          else
            Wrap(
              spacing: 8,
              runSpacing: 8,
              children: [
                for (final it in items)
                  GestureDetector(
                    onTap: () => onSelect(it.key),
                    child: Container(
                      padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 7),
                      decoration: BoxDecoration(
                        color: selected == it.key ? c.button : c.card2,
                        borderRadius: BorderRadius.circular(999),
                      ),
                      child: Text(
                        '${it.key} ${it.value}',
                        style: TextStyle(
                          fontSize: 12,
                          fontWeight: FontWeight.w500,
                          color: selected == it.key ? c.buttonText : c.sub,
                        ),
                      ),
                    ),
                  ),
              ],
            ),
        ],
      ),
    );
  }
}

/// 空状态
class _EmptyEntries extends StatelessWidget {
  final String query;
  final VoidCallback onClear;
  const _EmptyEntries({required this.query, required this.onClear});

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    final searching = query.isNotEmpty;
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 80, horizontal: 20),
      child: Column(
        children: [
          Container(
            width: 108,
            height: 108,
            decoration: BoxDecoration(
              color: c.card,
              shape: BoxShape.circle,
              border: Border.all(color: c.line),
            ),
            child: Icon(searching ? Icons.search : Icons.inbox_outlined, size: 42, color: c.sub2),
          ),
          const SizedBox(height: 20),
          Text(
            searching ? '没有找到匹配项' : '还没有保存的密码',
            textAlign: TextAlign.center,
            style: bpSerif(context, size: 22, weight: FontWeight.w500),
          ),
          const SizedBox(height: 8),
          Text(
            searching ? '没有与 “$query” 匹配的条目' : '点击右上角 + 新增第一个条目',
            textAlign: TextAlign.center,
            style: TextStyle(fontSize: 13, color: c.sub, height: 1.5),
          ),
          if (searching) ...[
            const SizedBox(height: 18),
            OutlinedButton(
              onPressed: onClear,
              style: OutlinedButton.styleFrom(
                minimumSize: const Size(128, 44),
                padding: const EdgeInsets.symmetric(horizontal: 22),
              ),
              child: const Text('清除搜索'),
            ),
          ],
        ],
      ),
    );
  }
}

/// 回收站区块
class _TrashSection extends StatelessWidget {
  final VaultProvider vault;
  const _TrashSection({required this.vault});

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    final trash = vault.trashEntries;
    if (trash.isEmpty) {
      return Padding(
        padding: const EdgeInsets.symmetric(vertical: 100),
        child: Center(
          child: Column(
            children: [
              Container(
                width: 96,
                height: 96,
                decoration: BoxDecoration(
                  color: c.card,
                  shape: BoxShape.circle,
                  border: Border.all(color: c.line),
                ),
                child: Icon(Icons.delete_outline, size: 38, color: c.sub2),
              ),
              const SizedBox(height: 16),
              Text('回收站为空', style: bpSerif(context, size: 20, weight: FontWeight.w500)),
            ],
          ),
        ),
      );
    }
    return Column(
      children: [
        for (final e in trash)
          Padding(
            padding: const EdgeInsets.only(bottom: 12),
            child: Container(
              padding: const EdgeInsets.fromLTRB(14, 12, 14, 12),
              decoration: BoxDecoration(
                color: c.card,
                borderRadius: BorderRadius.circular(24),
                border: Border.all(color: c.line),
              ),
              child: Row(
                children: [
                  Container(
                    width: 46,
                    height: 46,
                    decoration: BoxDecoration(color: c.card2, borderRadius: BorderRadius.circular(14)),
                    child: Icon(Icons.delete_outline, size: 20, color: c.sub2),
                  ),
                  const SizedBox(width: 12),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(e.title,
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                            style: TextStyle(fontSize: 15, fontWeight: FontWeight.w600, color: c.ink)),
                        const SizedBox(height: 2),
                        Text(e.username.isEmpty ? e.url : e.username,
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                            style: TextStyle(fontSize: 12, color: c.sub)),
                      ],
                    ),
                  ),
                  GestureDetector(
                    onTap: () => vault.restoreEntry(e.id),
                    child: Container(
                      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 7),
                      decoration: BoxDecoration(
                        shape: BoxShape.circle,
                        border: Border.all(color: c.lineStrong),
                      ),
                      child: Icon(Icons.restore, size: 17, color: c.ink),
                    ),
                  ),
                ],
              ),
            ),
          ),
      ],
    );
  }
}

/// 条目卡（灵光卡片：左侧软图标 + 标题/副标题 + 右侧圆形箭头）
class _EntryCard extends StatelessWidget {
  final Entry entry;
  final String query;
  final VoidCallback onTap;
  const _EntryCard({required this.entry, required this.query, required this.onTap});

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    final title = entry.title.isEmpty ? '未命名' : entry.title;
    final subtitle = entry.username.isEmpty ? entry.url : entry.username;
    return Material(
      color: c.card,
      borderRadius: BorderRadius.circular(26),
      child: InkWell(
        onTap: onTap,
        borderRadius: BorderRadius.circular(26),
        child: Container(
          padding: const EdgeInsets.fromLTRB(14, 14, 14, 14),
          decoration: BoxDecoration(
            borderRadius: BorderRadius.circular(26),
            border: Border.all(color: c.line),
          ),
          child: Row(
            children: [
              BpSiteIcon(title: title, url: entry.url, size: 52, iconSize: 24),
              const SizedBox(width: 14),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Row(
                      children: [
                        Flexible(child: _HighlightedTitle(title: title, query: query)),
                        if (entry.favorite) ...[
                          const SizedBox(width: 5),
                          Icon(Icons.star_rounded, size: 15, color: c.star),
                        ],
                        if (entry.totpSecret.isNotEmpty) ...[
                          const SizedBox(width: 6),
                          Container(
                            padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 2),
                            decoration: BoxDecoration(
                              color: c.brandSoft,
                              borderRadius: BorderRadius.circular(999),
                            ),
                            child: Text(
                              'TOTP',
                              style: TextStyle(fontSize: 9, fontWeight: FontWeight.w600, color: c.brand),
                            ),
                          ),
                        ],
                      ],
                    ),
                    const SizedBox(height: 3),
                    Text(
                      subtitle.isEmpty ? (entry.category.isEmpty ? '—' : entry.category) : subtitle,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(fontSize: 12, color: c.sub),
                    ),
                  ],
                ),
              ),
              const SizedBox(width: 8),
              BpArrowCircle(onTap: onTap),
            ],
          ),
        ),
      ),
    );
  }
}

class _HighlightedTitle extends StatelessWidget {
  final String title;
  final String query;
  const _HighlightedTitle({required this.title, required this.query});

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    final base = TextStyle(fontSize: 15, fontWeight: FontWeight.w600, color: c.ink);
    final q = query.trim();
    if (q.isEmpty) {
      return Text(title, maxLines: 1, overflow: TextOverflow.ellipsis, style: base);
    }
    final idx = title.toLowerCase().indexOf(q.toLowerCase());
    if (idx < 0) {
      return Text(title, maxLines: 1, overflow: TextOverflow.ellipsis, style: base);
    }
    return Text.rich(
      TextSpan(
        style: base,
        children: [
          TextSpan(text: title.substring(0, idx), style: base),
          TextSpan(
            text: title.substring(idx, idx + q.length),
            style: base.copyWith(color: c.brand, fontWeight: FontWeight.w700),
          ),
          TextSpan(text: title.substring(idx + q.length), style: base),
        ],
      ),
      maxLines: 1,
      overflow: TextOverflow.ellipsis,
    );
  }
}

/// 站点图标（按标题/域名取色 + 首字母；常见站点用专属图标语义色块）
class BpSiteIcon extends StatelessWidget {
  final String title;
  final String url;
  final double size;
  final double iconSize;
  const BpSiteIcon({
    super.key,
    required this.title,
    this.url = '',
    this.size = 52,
    this.iconSize = 24,
  });

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    final key = url.isNotEmpty ? url : title;
    final fg = c.tileFgFor(key);
    final bg = c.tileBgFor(key);
    final letter = title.isEmpty ? '?' : title.characters.first.toUpperCase();
    final icon = _siteIcon(title, url);
    return Container(
      width: size,
      height: size,
      decoration: BoxDecoration(
        color: bg,
        borderRadius: BorderRadius.circular((size * 0.3).clamp(12, 18)),
      ),
      child: icon != null
          ? Icon(icon, size: iconSize, color: fg)
          : Center(
              child: Text(
                letter,
                style: TextStyle(fontSize: iconSize * 0.78, fontWeight: FontWeight.w700, color: fg),
              ),
            ),
    );
  }

  IconData? _siteIcon(String title, String url) {
    final s = '${title.toLowerCase()} ${url.toLowerCase()}';
    if (s.contains('github')) return Icons.code;
    if (s.contains('gitlab')) return Icons.commit;
    if (s.contains('gitea')) return Icons.merge;
    if (s.contains('google') || s.contains('gmail')) return Icons.mail_outline;
    if (s.contains('figma')) return Icons.draw_outlined;
    if (s.contains('cloudflare')) return Icons.cloud_outlined;
    if (s.contains('docker')) return Icons.widgets_outlined;
    if (s.contains('linear')) return Icons.layers_outlined;
    if (s.contains('bank') || s.contains('银行')) return Icons.account_balance_outlined;
    return null;
  }
}

// ===== 未配对空态 =====

class _UnpairedView extends StatelessWidget {
  final VaultProvider vault;
  const _UnpairedView({required this.vault});

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    return Padding(
      padding: const EdgeInsets.fromLTRB(22, 10, 22, 24),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              BpIconBox(
                icon: Icons.settings_outlined,
                size: 42,
                iconSize: 19,
                onTap: () => Navigator.push(context, MaterialPageRoute(builder: (_) => const SyncScreen())),
                tooltip: '连接配置',
              ),
              const Spacer(),
              BpPill('未配对', dot: true),
            ],
          ),
          const SizedBox(height: 22),
          Text('还没有连接\n你的桌面端', style: bpSerif(context, size: 32, weight: FontWeight.w500, height: 1.35)),
          const SizedBox(height: 8),
          Text(
            '在桌面端开启局域网同步，扫码或手动填入连接信息即可。',
            style: TextStyle(fontSize: 13.5, color: c.sub, height: 1.5),
          ),
          const Spacer(),
          Center(child: _PhoneDesktopDiagram()),
          const Spacer(),
          FilledButton.icon(
            onPressed: () => _pushSync(context, scan: true),
            icon: const Icon(Icons.qr_code_scanner, size: 19),
            label: const Text('扫码配对'),
          ),
          const SizedBox(height: 10),
          OutlinedButton.icon(
            onPressed: () => _pushSync(context, scan: false),
            icon: const Icon(Icons.keyboard_alt_outlined, size: 18),
            label: const Text('手动输入配对信息'),
          ),
        ],
      ),
    );
  }

  void _pushSync(BuildContext ctx, {required bool scan}) {
    Navigator.push(ctx, MaterialPageRoute(builder: (_) => SyncScreen(startScan: scan)));
  }
}

class _PhoneDesktopDiagram extends StatelessWidget {
  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    Widget device({required IconData icon, required String label, required double w, required double h}) {
      return Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          Container(
            width: w,
            height: h,
            decoration: BoxDecoration(
              color: c.card,
              borderRadius: BorderRadius.circular(20),
              border: Border.all(color: c.line),
            ),
            child: Column(
              mainAxisAlignment: MainAxisAlignment.center,
              children: [
                Icon(icon, size: 26, color: c.sub),
                const SizedBox(height: 8),
                Container(
                    width: w * 0.42,
                    height: 4,
                    decoration: BoxDecoration(color: c.lineStrong, borderRadius: BorderRadius.circular(2))),
                const SizedBox(height: 4),
                Container(
                    width: w * 0.28,
                    height: 4,
                    decoration: BoxDecoration(color: c.line, borderRadius: BorderRadius.circular(2))),
              ],
            ),
          ),
          const SizedBox(height: 8),
          Text(label, style: TextStyle(fontSize: 11, color: c.sub2)),
        ],
      );
    }

    return Row(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: [
        device(icon: Icons.lock_outline, label: '离线保险库', w: 76, h: 124),
        Padding(
          padding: const EdgeInsets.symmetric(horizontal: 10),
          child: Icon(Icons.link, size: 20, color: c.sub2),
        ),
        device(icon: Icons.personal_video_outlined, label: '等待配对', w: 112, h: 90),
      ],
    );
  }
}
