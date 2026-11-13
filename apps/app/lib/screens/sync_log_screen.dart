import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import '../services/vault_provider.dart';
import '../theme/bp_theme.dart';
import '../widgets/bp_ui.dart';

/// 同步记录（独立二级页面）
class SyncLogScreen extends StatelessWidget {
  const SyncLogScreen({super.key});

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      body: SafeArea(
        bottom: false,
        child: Consumer<VaultProvider>(
          builder: (ctx, vault, _) {
            final c = BpColors.of(ctx);
            final log = vault.syncLog;
            return ListView(
              padding: const EdgeInsets.fromLTRB(20, 8, 20, 28),
              children: [
                BpHeaderBar(title: '同步记录', onBack: () => Navigator.pop(ctx)),
                const SizedBox(height: 12),
                if (log.isEmpty)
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
                          child: Icon(Icons.history, size: 38, color: c.sub2),
                        ),
                        const SizedBox(height: 16),
                        Text('暂无同步记录', style: bpSerif(ctx, size: 20, weight: FontWeight.w500)),
                        const SizedBox(height: 6),
                        Text('拉取或推送保险库后会记录在这里',
                            style: TextStyle(fontSize: 13, color: c.sub)),
                      ],
                    ),
                  )
                else
                  Container(
                    decoration: BoxDecoration(
                      color: c.card,
                      borderRadius: BorderRadius.circular(22),
                      border: Border.all(color: c.line),
                    ),
                    child: Column(
                      children: [
                        for (var i = 0; i < log.length; i++) ...[
                          Padding(
                            padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 13),
                            child: Row(
                              children: [
                                Container(
                                  width: 34,
                                  height: 34,
                                  decoration: BoxDecoration(
                                    color: c.card2,
                                    borderRadius: BorderRadius.circular(12),
                                  ),
                                  child: Icon(
                                    log[i].kind == '拉取' ? Icons.download : Icons.upload,
                                    size: 16,
                                    color: c.sub,
                                  ),
                                ),
                                const SizedBox(width: 12),
                                Expanded(
                                  child: Text('${log[i].kind}保险库',
                                      style: TextStyle(fontSize: 14, fontWeight: FontWeight.w500, color: c.ink)),
                                ),
                                Text('rev ${log[i].revision}',
                                    style: TextStyle(fontSize: 11.5, color: c.sub2, fontFamily: 'monospace')),
                                const SizedBox(width: 10),
                                Text(
                                  '${log[i].at.hour.toString().padLeft(2, '0')}:${log[i].at.minute.toString().padLeft(2, '0')}',
                                  style: TextStyle(fontSize: 11.5, color: c.sub2),
                                ),
                              ],
                            ),
                          ),
                          if (i != log.length - 1)
                            Padding(
                              padding: const EdgeInsets.only(left: 62),
                              child: Divider(height: 1, color: c.line),
                            ),
                        ],
                      ],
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
