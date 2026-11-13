import 'package:flutter/material.dart';
import '../services/vault_provider.dart';
import '../theme/bp_theme.dart';
import 'bp_ui.dart';

/// 多保险库切换面板：列出桌面端库 + 本地已缓存库，切换后各库用各自主密码 / 生物密钥解锁
Future<void> showVaultPicker(BuildContext ctx, VaultProvider vault) async {
  final messenger = ScaffoldMessenger.maybeOf(ctx);
  var refreshStarted = false;

  final picked = await showModalBottomSheet<String>(
    context: ctx,
    builder: (bctx) {
      return StatefulBuilder(
        builder: (bctx, setSheetState) {
          // 立刻用本地已知列表打开，再后台刷新一次桌面端列表，避免断网时点开卡 10 秒
          if (!refreshStarted) {
            refreshStarted = true;
            _refreshOnce(vault, () {
              if (bctx.mounted) setSheetState(() {});
            });
          }
          final c = BpColors.of(bctx);
          final names = <String>{
            ...vault.remoteVaults.map((v) => v.name),
            ...vault.cachedVaultNames,
          }.where((n) => n.isNotEmpty).toList();
          return SafeArea(
            child: Padding(
              padding: const EdgeInsets.fromLTRB(22, 10, 22, 20),
              child: Column(
                mainAxisSize: MainAxisSize.min,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Center(
                    child: Container(
                      width: 36,
                      height: 4,
                      decoration: BoxDecoration(
                        color: c.lineStrong,
                        borderRadius: BorderRadius.circular(2),
                      ),
                    ),
                  ),
                  const SizedBox(height: 18),
                  Text('切换保险库',
                      style: TextStyle(
                          fontSize: 18,
                          fontWeight: FontWeight.w600,
                          color: c.ink)),
                  const SizedBox(height: 4),
                  Text(
                    '每个保险库使用各自的主密码，切换后需重新解锁。',
                    style: TextStyle(fontSize: 12.5, color: c.sub),
                  ),
                  const SizedBox(height: 14),
                  if (names.isEmpty)
                    Padding(
                      padding: const EdgeInsets.symmetric(vertical: 18),
                      child: Text('连接桌面端后显示保险库列表',
                          style: TextStyle(fontSize: 13, color: c.sub2)),
                    )
                  else
                    ConstrainedBox(
                      constraints: BoxConstraints(
                          maxHeight: MediaQuery.of(bctx).size.height * 0.55),
                      child: ListView(
                        shrinkWrap: true,
                        children: [
                          for (final name in names)
                            _VaultRow(
                              name: name,
                              active: name == vault.activeVaultName,
                              remoteActive: name == vault.remoteActiveVault,
                              cached: vault.hasCachedVault(name),
                              onTap: () => Navigator.pop(bctx, name),
                            ),
                        ],
                      ),
                    ),
                ],
              ),
            ),
          );
        },
      );
    },
  );

  if (picked == null || !ctx.mounted) return;
  final err = await vault.selectVault(picked);
  if (!ctx.mounted) return;
  if (err != null) {
    messenger?.showSnackBar(SnackBar(content: Text(err)));
  } else {
    if (vault.isDecrypted) {
      messenger?.showSnackBar(SnackBar(content: Text('已切换到 $picked')));
    }
  }
}

void _refreshOnce(VaultProvider vault, VoidCallback onDone) {
  vault.refreshRemoteVaults().whenComplete(onDone);
}

/// 顶部当前库名小胶囊（点开切换）
class VaultChip extends StatelessWidget {
  final VaultProvider vault;
  const VaultChip({super.key, required this.vault});

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    final label = vault.vaultName.isEmpty ? '选择保险库' : vault.vaultName;
    return Material(
      color: c.card,
      borderRadius: BorderRadius.circular(999),
      child: InkWell(
        onTap: () => showVaultPicker(context, vault),
        borderRadius: BorderRadius.circular(999),
        child: Container(
          height: 30,
          padding: const EdgeInsets.only(left: 11, right: 7),
          decoration: BoxDecoration(
            borderRadius: BorderRadius.circular(999),
            border: Border.all(color: c.line),
          ),
          child: Row(
            mainAxisSize: MainAxisSize.min,
            children: [
              Icon(Icons.inventory_2_outlined, size: 13, color: c.sub),
              const SizedBox(width: 5),
              ConstrainedBox(
                constraints: const BoxConstraints(maxWidth: 140),
                child: Text(
                  label,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(
                      fontSize: 12, fontWeight: FontWeight.w500, color: c.ink),
                ),
              ),
              Icon(Icons.expand_more, size: 15, color: c.sub2),
            ],
          ),
        ),
      ),
    );
  }
}

class _VaultRow extends StatelessWidget {
  final String name;
  final bool active;
  final bool remoteActive;
  final bool cached;
  final VoidCallback onTap;
  const _VaultRow({
    required this.name,
    required this.active,
    required this.remoteActive,
    required this.cached,
    required this.onTap,
  });

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    final subtitle = [
      if (remoteActive) '桌面端当前打开',
      if (cached) '已缓存',
      if (!remoteActive && !cached) '未缓存，解锁时拉取',
    ].join(' · ');
    return Padding(
      padding: const EdgeInsets.only(bottom: 8),
      child: Material(
        color: active ? c.card2 : c.card,
        borderRadius: BorderRadius.circular(18),
        child: InkWell(
          onTap: onTap,
          borderRadius: BorderRadius.circular(18),
          child: Container(
            padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 11),
            decoration: BoxDecoration(
              borderRadius: BorderRadius.circular(18),
              border: Border.all(color: active ? c.lineStrong : c.line),
            ),
            child: Row(
              children: [
                Icon(
                  active ? Icons.lock_rounded : Icons.lock_outline,
                  size: 18,
                  color: active ? c.ink : c.sub,
                ),
                const SizedBox(width: 12),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(name,
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: TextStyle(
                            fontSize: 14.5,
                            fontWeight: FontWeight.w600,
                            color: c.ink,
                          )),
                      if (subtitle.isNotEmpty) ...[
                        const SizedBox(height: 2),
                        Text(subtitle,
                            style: TextStyle(fontSize: 11.5, color: c.sub2)),
                      ],
                    ],
                  ),
                ),
                if (active) BpPill('当前', color: c.brand, bg: c.brandSoft),
              ],
            ),
          ),
        ),
      ),
    );
  }
}
