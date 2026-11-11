import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import '../services/vault_provider.dart';

class HomeScreen extends StatelessWidget {
  const HomeScreen({super.key});

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: const Text('byte-pass'),
        backgroundColor: Theme.of(context).colorScheme.surface,
        actions: [
          IconButton(
            icon: const Icon(Icons.sync),
            tooltip: '同步',
            onPressed: () => Navigator.pushNamed(context, '/sync'),
          ),
        ],
      ),
      body: Consumer<VaultProvider>(
        builder: (ctx, vault, _) {
          if (!vault.hasVault) {
            return _buildEmpty(ctx, vault);
          }
          return _buildVaultInfo(ctx, vault);
        },
      ),
    );
  }

  Widget _buildEmpty(BuildContext ctx, VaultProvider vault) {
    return Center(
      child: Column(
        mainAxisAlignment: MainAxisAlignment.center,
        children: [
          Icon(Icons.lock_outline, size: 72, color: Colors.grey.shade600),
          const SizedBox(height: 16),
          Text(
            '尚未同步保险库',
            style: Theme.of(ctx).textTheme.headlineSmall,
          ),
          const SizedBox(height: 8),
          Text(
            '在桌面端开启同步服务器\n然后扫码或手动输入配对信息',
            textAlign: TextAlign.center,
            style: Theme.of(ctx).textTheme.bodyMedium?.copyWith(
                  color: Colors.grey,
                ),
          ),
          const SizedBox(height: 24),
          FilledButton.icon(
            icon: const Icon(Icons.sync),
            label: const Text('去配对'),
            onPressed: () => Navigator.pushNamed(ctx, '/sync'),
          ),
        ],
      ),
    );
  }

  Widget _buildVaultInfo(BuildContext ctx, VaultProvider vault) {
    final v = vault.localVault!;
    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        _infoCard(
          '保险库信息',
          [
            _row('版本', 'v${v.header.version}'),
            _row('修订号', '${v.header.revision}'),
            _row('加密算法', v.header.cipher),
            _row('KDF', v.header.kdf.algorithm),
            if (v.header.hint.isNotEmpty) _row('提示', v.header.hint),
          ],
        ),
        const SizedBox(height: 12),
        _infoCard(
          '同步状态',
          [
            _row('状态', vault.status),
            _row('本地 revision', '${vault.localRevision}'),
            _row('远端 revision', '${vault.remoteRevision}'),
            if (vault.needsSync)
              Padding(
                padding: const EdgeInsets.only(top: 8),
                child: Text(
                  '远端有新版本，请拉取',
                  style: TextStyle(color: Colors.orange.shade300, fontSize: 13),
                ),
              ),
          ],
        ),
        const SizedBox(height: 24),
        Text(
          ' vault 数据已加密存储于本地。\n'
          '条目浏览功能需要集成 Argon2id 解密（开发中）。\n'
          '当前版本专注于同步协议验证。',
          textAlign: TextAlign.center,
          style: TextStyle(color: Colors.grey.shade500, fontSize: 12),
        ),
      ],
    );
  }

  Widget _infoCard(String title, List<Widget> children) {
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(title, style: const TextStyle(fontWeight: FontWeight.bold)),
            const SizedBox(height: 8),
            ...children,
          ],
        ),
      ),
    );
  }

  Widget _row(String label, String value) {
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 4),
      child: Row(
        mainAxisAlignment: MainAxisAlignment.spaceBetween,
        children: [
          Text(label, style: const TextStyle(color: Colors.grey)),
          Text(value),
        ],
      ),
    );
  }
}
