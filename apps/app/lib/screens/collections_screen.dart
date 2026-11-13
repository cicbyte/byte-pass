import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import '../services/vault_provider.dart';
import '../theme/bp_theme.dart';
import '../widgets/bp_ui.dart';
import 'entry_detail_screen.dart';
import 'entry_edit_screen.dart';

/// 分类 Tab（对齐灵光「帮我管」：衬线大标题 + 右上角圆形加号 + 软卡片列表）
class CollectionsScreen extends StatelessWidget {
  final bool active;
  const CollectionsScreen({super.key, this.active = false});

  @override
  Widget build(BuildContext context) {
    return Consumer<VaultProvider>(
      builder: (ctx, vault, _) {
        final c = BpColors.of(ctx);
        if (!vault.isDecrypted) {
          return SafeArea(
            bottom: false,
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Padding(
                  padding: const EdgeInsets.fromLTRB(22, 14, 22, 0),
                  child: Text('分类', style: bpSerif(ctx, size: 32, weight: FontWeight.w500)),
                ),
                Expanded(
                  child: Center(
                    child: Text('解锁保险库后查看分类', style: TextStyle(fontSize: 13, color: c.sub)),
                  ),
                ),
              ],
            ),
          );
        }

        final all = vault.vaultData!.entries.where((e) => !e.deleted).toList();
        final counts = <String, int>{};
        final samples = <String, String>{};
        for (final e in all) {
          if (e.category.isEmpty) continue;
          counts[e.category] = (counts[e.category] ?? 0) + 1;
          samples.putIfAbsent(e.category, () => e.title);
        }
        final rows = counts.entries.toList()..sort((a, b) => b.value.compareTo(a.value));
        final uncategorized = all.where((e) => e.category.isEmpty).length;

        return SafeArea(
          bottom: false,
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Padding(
                padding: const EdgeInsets.fromLTRB(22, 14, 22, 0),
                child: Row(
                  children: [
                    Text('分类', style: bpSerif(ctx, size: 32, weight: FontWeight.w500)),
                    const Spacer(),
                    _PlusCircle(
                      onTap: () => Navigator.push(
                        ctx,
                        MaterialPageRoute(builder: (_) => const EntryEditScreen()),
                      ),
                    ),
                  ],
                ),
              ),
              Expanded(
                child: rows.isEmpty
                    ? _EmptyCollections(uncategorized: uncategorized)
                    : ListView(
                        padding: const EdgeInsets.fromLTRB(20, 18, 20, 28),
                        children: [
                          for (final it in rows)
                            Padding(
                              padding: const EdgeInsets.only(bottom: 12),
                              child: _CategoryCard(
                                category: it.key,
                                count: it.value,
                                sample: samples[it.key] ?? '',
                                onTap: () => _openCategory(ctx, vault, it.key),
                              ),
                            ),
                          if (uncategorized > 0)
                            Padding(
                              padding: const EdgeInsets.only(top: 4),
                              child: Text(
                                '另有 $uncategorized 个条目未分类',
                                style: TextStyle(fontSize: 12, color: c.sub2),
                              ),
                            ),
                        ],
                      ),
              ),
            ],
          ),
        );
      },
    );
  }

  void _openCategory(BuildContext ctx, VaultProvider vault, String category) {
    final list = vault.vaultData!.entries
        .where((e) => !e.deleted && e.category == category)
        .toList();
    Navigator.push(
      ctx,
      MaterialPageRoute(
        builder: (_) => Scaffold(
          body: SafeArea(
            bottom: false,
            child: ListView(
              padding: const EdgeInsets.fromLTRB(20, 8, 20, 24),
              children: [
                BpHeaderBar(title: category, onBack: () => Navigator.pop(ctx)),
                const SizedBox(height: 12),
                for (final e in list)
                  Padding(
                    padding: const EdgeInsets.only(bottom: 10),
                    child: Material(
                      color: BpColors.of(ctx).card,
                      borderRadius: BorderRadius.circular(22),
                      child: InkWell(
                        borderRadius: BorderRadius.circular(22),
                        onTap: () => Navigator.push(
                          ctx,
                          MaterialPageRoute(builder: (_) => EntryDetailScreen(entryId: e.id)),
                        ),
                        child: Container(
                          padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 12),
                          decoration: BoxDecoration(
                            borderRadius: BorderRadius.circular(22),
                            border: Border.all(color: BpColors.of(ctx).line),
                          ),
                          child: Row(
                            children: [
                              Container(
                                width: 44,
                                height: 44,
                                decoration: BoxDecoration(
                                  color: BpColors.of(ctx).card2,
                                  borderRadius: BorderRadius.circular(14),
                                ),
                                child: Icon(Icons.key_outlined,
                                    size: 20, color: BpColors.of(ctx).sub),
                              ),
                              const SizedBox(width: 12),
                              Expanded(
                                child: Column(
                                  crossAxisAlignment: CrossAxisAlignment.start,
                                  children: [
                                    Text(e.title,
                                        maxLines: 1,
                                        overflow: TextOverflow.ellipsis,
                                        style: TextStyle(
                                            fontSize: 14.5,
                                            fontWeight: FontWeight.w600,
                                            color: BpColors.of(ctx).ink)),
                                    const SizedBox(height: 2),
                                    Text(e.username.isEmpty ? e.url : e.username,
                                        maxLines: 1,
                                        overflow: TextOverflow.ellipsis,
                                        style: TextStyle(
                                            fontSize: 11.5, color: BpColors.of(ctx).sub)),
                                  ],
                                ),
                              ),
                              BpArrowCircle(onTap: null),
                            ],
                          ),
                        ),
                      ),
                    ),
                  ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

class _PlusCircle extends StatelessWidget {
  final VoidCallback onTap;
  const _PlusCircle({required this.onTap});

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    return Material(
      color: c.card,
      shape: const CircleBorder(),
      child: InkWell(
        onTap: onTap,
        customBorder: const CircleBorder(),
        child: Container(
          width: 42,
          height: 42,
          decoration: BoxDecoration(
            shape: BoxShape.circle,
            border: Border.all(color: c.line),
          ),
          child: Icon(Icons.add, size: 22, color: c.ink),
        ),
      ),
    );
  }
}

class _CategoryCard extends StatelessWidget {
  final String category;
  final int count;
  final String sample;
  final VoidCallback onTap;
  const _CategoryCard({
    required this.category,
    required this.count,
    required this.sample,
    required this.onTap,
  });

  IconData _iconFor(String cat) {
    final s = cat.toLowerCase();
    if (s.contains('开发') || s.contains('dev')) return Icons.code;
    if (s.contains('金融') || s.contains('支付') || s.contains('银行')) return Icons.account_balance_outlined;
    if (s.contains('社交')) return Icons.chat_bubble_outline;
    if (s.contains('购物')) return Icons.shopping_bag_outlined;
    if (s.contains('邮箱') || s.contains('mail')) return Icons.mail_outline;
    if (s.contains('游戏')) return Icons.sports_esports_outlined;
    return Icons.folder_open_outlined;
  }

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    return Material(
      color: c.card,
      borderRadius: BorderRadius.circular(24),
      child: InkWell(
        onTap: onTap,
        borderRadius: BorderRadius.circular(24),
        child: Container(
          padding: const EdgeInsets.fromLTRB(14, 14, 14, 14),
          decoration: BoxDecoration(
            borderRadius: BorderRadius.circular(24),
            border: Border.all(color: c.line),
          ),
          child: Row(
            children: [
              Container(
                width: 52,
                height: 52,
                decoration: BoxDecoration(
                  color: c.card2,
                  borderRadius: BorderRadius.circular(16),
                ),
                child: Icon(_iconFor(category), size: 24, color: c.sub),
              ),
              const SizedBox(width: 14),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(category,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: TextStyle(fontSize: 15, fontWeight: FontWeight.w600, color: c.ink)),
                    const SizedBox(height: 4),
                    Text('$count 个条目${sample.isEmpty ? '' : ' · $sample'}',
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: TextStyle(fontSize: 12, color: c.sub)),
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

class _EmptyCollections extends StatelessWidget {
  final int uncategorized;
  const _EmptyCollections({required this.uncategorized});

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    return Center(
      child: Padding(
        padding: const EdgeInsets.only(bottom: 60),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Container(
              width: 108,
              height: 108,
              decoration: BoxDecoration(color: c.card, shape: BoxShape.circle, border: Border.all(color: c.line)),
              child: Icon(Icons.folder_open_outlined, size: 44, color: c.sub2),
            ),
            const SizedBox(height: 18),
            Text('暂无分类', style: TextStyle(fontSize: 17, fontWeight: FontWeight.w600, color: c.ink)),
            const SizedBox(height: 6),
            Text(
              uncategorized > 0 ? '给条目加上分类后，会在这里汇总' : '新增条目时填写分类，方便查找',
              style: TextStyle(fontSize: 12.5, color: c.sub2),
            ),
          ],
        ),
      ),
    );
  }
}
