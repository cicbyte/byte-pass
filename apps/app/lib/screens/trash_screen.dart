import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import '../services/vault_provider.dart';
import '../theme/bp_theme.dart';
import '../widgets/bp_ui.dart';

/// 回收站（独立二级页面）：恢复条目
class TrashScreen extends StatelessWidget {
  const TrashScreen({super.key});

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      body: SafeArea(
        bottom: false,
        child: Consumer<VaultProvider>(
          builder: (ctx, vault, _) {
            final c = BpColors.of(ctx);
            final trash = vault.trashEntries;
            return ListView(
              padding: const EdgeInsets.fromLTRB(20, 8, 20, 28),
              children: [
                BpHeaderBar(title: '回收站', onBack: () => Navigator.pop(ctx)),
                const SizedBox(height: 12),
                if (trash.isEmpty)
                  Padding(
                    padding: const EdgeInsets.only(top: 120),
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
                        Text('回收站为空', style: bpSerif(ctx, size: 20, weight: FontWeight.w500)),
                      ],
                    ),
                  )
                else
                  for (final e in trash)
                    Padding(
                      padding: const EdgeInsets.only(bottom: 12),
                      child: Container(
                        padding: const EdgeInsets.fromLTRB(14, 12, 10, 12),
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
                              decoration: BoxDecoration(
                                color: c.card2,
                                borderRadius: BorderRadius.circular(14),
                              ),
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
                                      style: TextStyle(
                                          fontSize: 15, fontWeight: FontWeight.w600, color: c.ink)),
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
                                padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 8),
                                decoration: BoxDecoration(
                                  color: c.card2,
                                  borderRadius: BorderRadius.circular(999),
                                ),
                                child: Text('恢复',
                                    style: TextStyle(
                                        fontSize: 12.5, fontWeight: FontWeight.w600, color: c.ink)),
                              ),
                            ),
                          ],
                        ),
                      ),
                    ),
              ],
            );
          },
        ),
      ),
    );
  }
}
