import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import '../services/vault_provider.dart';
import '../theme/bp_theme.dart';
import '../widgets/bp_ui.dart';
import '../widgets/vault_picker.dart';
import 'entry_edit_screen.dart';
import 'sync_screen.dart';

/// 「我的」Tab（对齐灵光：头像/昵称、三宫格快捷操作、分组白卡设置列表）
class MeScreen extends StatelessWidget {
  const MeScreen({super.key});

  @override
  Widget build(BuildContext context) {
    return Consumer<VaultProvider>(
      builder: (ctx, vault, _) {
        final c = BpColors.of(ctx);
        final cfg = vault.syncConfig;
        final entries = vault.vaultData?.entries.where((e) => !e.deleted).length ?? 0;
        final fav = vault.vaultData?.entries.where((e) => !e.deleted && e.favorite).length ?? 0;
        final pinnedName = vault.vaultName.isNotEmpty ? vault.vaultName : 'byte-pass';

        return SafeArea(
          bottom: false,
          child: ListView(
            padding: const EdgeInsets.fromLTRB(20, 10, 20, 28),
            children: [
              Row(
                children: [
                  Container(
                    width: 72,
                    height: 72,
                    decoration: BoxDecoration(
                      shape: BoxShape.circle,
                      gradient: LinearGradient(
                        begin: Alignment.topLeft,
                        end: Alignment.bottomRight,
                        colors: [c.iceSoft, c.brandSoft],
                      ),
                    ),
                    child: Icon(Icons.shield_outlined, size: 32, color: c.ink),
                  ),
                  const SizedBox(width: 16),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(
                          pinnedName,
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: TextStyle(fontSize: 19, fontWeight: FontWeight.w600, color: c.ink),
                        ),
                        const SizedBox(height: 5),
                        Row(
                          children: [
                            Text('$entries 个条目', style: TextStyle(fontSize: 12, color: c.sub)),
                            const SizedBox(width: 14),
                            Text('$fav 个收藏', style: TextStyle(fontSize: 12, color: c.sub)),
                          ],
                        ),
                      ],
                    ),
                  ),
                  BpPill(
                    vault.isDecrypted ? '已解锁' : (cfg != null ? '已锁定' : '未配对'),
                    color: vault.isDecrypted ? c.brand : c.sub,
                    bg: vault.isDecrypted ? c.brandSoft : c.card2,
                    dot: true,
                  ),
                ],
              ),
              const SizedBox(height: 14),
              Text(
                vault.isDecrypted ? '本地保险库已在本机解密，修改需推送后同步到桌面端。' : '保险库处于锁定状态，解锁后可查看条目。',
                style: TextStyle(fontSize: 12.5, color: c.sub, height: 1.5),
              ),
              const SizedBox(height: 18),
              Row(
                children: [
                  Expanded(
                    child: _QuickTile(
                      icon: Icons.sync,
                      label: cfg != null ? '同步连接' : '连接桌面端',
                      onTap: () => _openSync(ctx),
                    ),
                  ),
                  const SizedBox(width: 10),
                  Expanded(
                    child: _QuickTile(
                      icon: Icons.add,
                      label: '新建条目',
                      onTap: vault.isDecrypted
                          ? () => Navigator.push(
                                ctx,
                                MaterialPageRoute(builder: (_) => const EntryEditScreen()),
                              )
                          : null,
                    ),
                  ),
                  const SizedBox(width: 10),
                  Expanded(
                    child: _QuickTile(
                      icon: Icons.lock_outline,
                      label: '立即锁定',
                      onTap: vault.isDecrypted ? vault.lockLocal : null,
                    ),
                  ),
                ],
              ),
              const SizedBox(height: 16),
              _GroupCard(
                children: [
                  _RowItem(
                    icon: Icons.inventory_2_outlined,
                    title: '切换保险库',
                    trailing: vault.vaultName.isNotEmpty ? vault.vaultName : '未选择',
                    onTap: () => showVaultPicker(ctx, vault),
                  ),
                  _RowItem(
                    icon: Icons.devices_outlined,
                    title: '桌面端连接',
                    trailing: cfg != null ? '${cfg.host}:${cfg.port}' : '未配对',
                    onTap: () => _openSync(ctx),
                  ),
                  _RowItem(
                    icon: vault.biometricEnrolled
                        ? Icons.fingerprint
                        : Icons.fingerprint_outlined,
                    title: '指纹 / 面容解锁',
                    trailing: vault.biometricEnrolled
                        ? '已启用'
                        : (vault.biometricAvailable ? '未启用' : '不可用'),
                    onTap: () => _showBiometricInfo(ctx, vault),
                  ),
                ],
              ),
              const SizedBox(height: 12),
              _GroupCard(
                children: [
                  _RowItem(
                    icon: Icons.history,
                    title: '同步记录',
                    trailing: vault.syncLog.isEmpty ? '暂无' : '${vault.syncLog.length} 条',
                    onTap: () => _showSyncLog(ctx, vault),
                  ),
                  _RowItem(
                    icon: Icons.inventory_2_outlined,
                    title: '回收站',
                    trailing: '${vault.trashEntries.length} 项',
                    onTap: vault.isDecrypted
                        ? () => _showTrash(ctx, vault)
                        : null,
                  ),
                ],
              ),
              const SizedBox(height: 12),
              _GroupCard(
                children: [
                  _RowItem(
                    icon: Icons.info_outline,
                    title: '关于 byte-pass',
                    trailing: 'v0.1.0',
                    onTap: () => _showAbout(ctx),
                  ),
                ],
              ),
            ],
          ),
        );
      },
    );
  }

  void _openSync(BuildContext ctx) {
    Navigator.push(ctx, MaterialPageRoute(builder: (_) => const SyncScreen()));
  }

  void _showBiometricInfo(BuildContext ctx, VaultProvider vault) {
    showModalBottomSheet<void>(
      context: ctx,
      builder: (bctx) {
        final c = BpColors.of(bctx);
        return Padding(
          padding: const EdgeInsets.fromLTRB(22, 10, 22, 28),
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
              Text('指纹 / 面容解锁', style: TextStyle(fontSize: 18, fontWeight: FontWeight.w600, color: c.ink)),
              const SizedBox(height: 8),
              Text(
                vault.biometricEnrolled
                    ? '已启用：再次打开 App 时可通过指纹 / 面容快速解锁。关闭后需输入主密码。'
                    : (vault.biometricAvailable
                        ? '先用主密码解锁一次即可启用（主密钥会封存在系统安全存储中）。'
                        : '当前设备没有可用的生物识别或锁屏凭据。'),
                style: TextStyle(fontSize: 13, color: c.sub, height: 1.5),
              ),
              if (vault.biometricEnrolled) ...[
                const SizedBox(height: 18),
                OutlinedButton(
                  onPressed: () async {
                    await vault.disableBiometric();
                    if (bctx.mounted) Navigator.pop(bctx);
                  },
                  child: const Text('关闭指纹 / 面容解锁'),
                ),
              ],
            ],
          ),
        );
      },
    );
  }

  void _showSyncLog(BuildContext ctx, VaultProvider vault) {
    showModalBottomSheet<void>(
      context: ctx,
      builder: (bctx) {
        final c = BpColors.of(bctx);
        final log = vault.syncLog;
        return Padding(
          padding: const EdgeInsets.fromLTRB(22, 10, 22, 28),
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
              Text('同步记录', style: TextStyle(fontSize: 18, fontWeight: FontWeight.w600, color: c.ink)),
              const SizedBox(height: 10),
              if (log.isEmpty)
                Text('本次运行还没有同步操作', style: TextStyle(fontSize: 13, color: c.sub))
              else
                for (final e in log)
                  Padding(
                    padding: const EdgeInsets.symmetric(vertical: 7),
                    child: Row(
                      children: [
                        Icon(
                          e.kind == '拉取' ? Icons.download : Icons.upload,
                          size: 15,
                          color: c.sub,
                        ),
                        const SizedBox(width: 10),
                        Text('${e.kind}保险库 · rev ${e.revision}',
                            style: TextStyle(fontSize: 13, color: c.ink)),
                        const Spacer(),
                        Text(
                          '${e.at.hour.toString().padLeft(2, '0')}:${e.at.minute.toString().padLeft(2, '0')}',
                          style: TextStyle(fontSize: 11.5, color: c.sub2),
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

  void _showTrash(BuildContext ctx, VaultProvider vault) {
    showModalBottomSheet<void>(
      context: ctx,
      isScrollControlled: true,
      builder: (bctx) {
        return Consumer<VaultProvider>(
          builder: (cctx, v, _) {
            final c = BpColors.of(cctx);
            final trash = v.trashEntries;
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
                    Text('回收站', style: TextStyle(fontSize: 18, fontWeight: FontWeight.w600, color: c.ink)),
                    const SizedBox(height: 10),
                    if (trash.isEmpty)
                      Text('回收站为空', style: TextStyle(fontSize: 13, color: c.sub))
                    else
                      ConstrainedBox(
                        constraints: BoxConstraints(maxHeight: MediaQuery.of(cctx).size.height * 0.6),
                        child: ListView(
                          shrinkWrap: true,
                          children: [
                            for (final e in trash)
                              Padding(
                                padding: const EdgeInsets.only(bottom: 8),
                                child: Container(
                                  padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 10),
                                  decoration: BoxDecoration(
                                    color: c.card,
                                    borderRadius: BorderRadius.circular(18),
                                    border: Border.all(color: c.line),
                                  ),
                                  child: Row(
                                    children: [
                                      Expanded(
                                        child: Column(
                                          crossAxisAlignment: CrossAxisAlignment.start,
                                          children: [
                                            Text(e.title,
                                                maxLines: 1,
                                                overflow: TextOverflow.ellipsis,
                                                style: TextStyle(fontSize: 14, fontWeight: FontWeight.w600, color: c.ink)),
                                            Text(e.username.isEmpty ? e.url : e.username,
                                                maxLines: 1,
                                                overflow: TextOverflow.ellipsis,
                                                style: TextStyle(fontSize: 11.5, color: c.sub)),
                                          ],
                                        ),
                                      ),
                                      GestureDetector(
                                        onTap: () => v.restoreEntry(e.id),
                                        child: Container(
                                          padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 7),
                                          decoration: BoxDecoration(color: c.card2, borderRadius: BorderRadius.circular(999)),
                                          child: Text('恢复',
                                              style: TextStyle(fontSize: 12, fontWeight: FontWeight.w600, color: c.ink)),
                                        ),
                                      ),
                                    ],
                                  ),
                                ),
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
  }

  void _showAbout(BuildContext ctx) {
    showModalBottomSheet<void>(
      context: ctx,
      builder: (bctx) {
        final c = BpColors.of(bctx);
        return Padding(
          padding: const EdgeInsets.fromLTRB(22, 10, 22, 28),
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
              const SizedBox(height: 18),
              Text('byte-pass', style: TextStyle(fontSize: 18, fontWeight: FontWeight.w600, color: c.ink)),
              const SizedBox(height: 6),
              Text(
                '本地优先的密码管理器。保险库在本机以 Argon2id + XChaCha20-Poly1305 加密，局域网同步到桌面端，不经过云端。',
                style: TextStyle(fontSize: 13, color: c.sub, height: 1.5),
              ),
            ],
          ),
        );
      },
    );
  }
}

class _QuickTile extends StatelessWidget {
  final IconData icon;
  final String label;
  final VoidCallback? onTap;
  const _QuickTile({required this.icon, required this.label, this.onTap});

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    final disabled = onTap == null;
    return Material(
      color: c.card,
      borderRadius: BorderRadius.circular(22),
      child: InkWell(
        onTap: onTap,
        borderRadius: BorderRadius.circular(22),
        child: Container(
          padding: const EdgeInsets.symmetric(vertical: 16),
          decoration: BoxDecoration(
            borderRadius: BorderRadius.circular(22),
            border: Border.all(color: c.line),
          ),
          child: Column(
            children: [
              Icon(icon, size: 24, color: disabled ? c.sub2 : c.ink),
              const SizedBox(height: 8),
              Text(label,
                  style: TextStyle(fontSize: 12.5, fontWeight: FontWeight.w500, color: disabled ? c.sub2 : c.ink)),
            ],
          ),
        ),
      ),
    );
  }
}

class _GroupCard extends StatelessWidget {
  final List<Widget> children;
  const _GroupCard({required this.children});

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    return Container(
      decoration: BoxDecoration(
        color: c.card,
        borderRadius: BorderRadius.circular(22),
        border: Border.all(color: c.line),
      ),
      child: Column(
        children: [
          for (var i = 0; i < children.length; i++) ...[
            children[i],
            if (i != children.length - 1)
              Padding(
                padding: const EdgeInsets.only(left: 54),
                child: Divider(height: 1, color: c.line),
              ),
          ],
        ],
      ),
    );
  }
}

class _RowItem extends StatelessWidget {
  final IconData icon;
  final String title;
  final String? trailing;
  final VoidCallback? onTap;
  const _RowItem({required this.icon, required this.title, this.trailing, this.onTap});

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    final enabled = onTap != null;
    return InkWell(
      onTap: onTap,
      borderRadius: BorderRadius.circular(22),
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
        child: Row(
          children: [
            Icon(icon, size: 20, color: enabled ? c.ink : c.sub2),
            const SizedBox(width: 14),
            Expanded(
              child: Text(title, style: TextStyle(fontSize: 14, fontWeight: FontWeight.w500, color: enabled ? c.ink : c.sub2)),
            ),
            if (trailing != null)
              Text(trailing!, style: TextStyle(fontSize: 12, color: c.sub2)),
            const SizedBox(width: 4),
            Icon(Icons.chevron_right, size: 18, color: c.sub2),
          ],
        ),
      ),
    );
  }
}
