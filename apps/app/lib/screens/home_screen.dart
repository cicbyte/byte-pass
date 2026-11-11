import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:provider/provider.dart';
import '../models/vault_models.dart';
import '../services/vault_provider.dart';
import 'entry_detail_screen.dart';
import 'sync_screen.dart';

class HomeScreen extends StatefulWidget {
  const HomeScreen({super.key});

  @override
  State<HomeScreen> createState() => _HomeScreenState();
}

class _HomeScreenState extends State<HomeScreen> {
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
            return _emptyState(ctx);
          }
          if (!vault.isDecrypted) {
            return _lockedState(ctx, vault);
          }
          return _entryList(ctx, vault);
        },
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
    return Column(
      children: [
        // 搜索栏
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 8, 16, 4),
          child: TextField(
            onChanged: vault.setSearchQuery,
            decoration: InputDecoration(
              hintText: '搜索标题、用户名、URL...',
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
        // 状态条（仅同步中显示）
        if (vault.isSyncing)
          LinearProgressIndicator(
            backgroundColor: Colors.transparent,
            valueColor: AlwaysStoppedAnimation(Theme.of(ctx).colorScheme.primary),
          ),
        // 条目列表
        Expanded(
          child: vault.entries.isEmpty
              ? Center(
                  child: Text(
                    vault.searchQuery.isNotEmpty ? '无匹配结果' : '暂无条目',
                    style: TextStyle(color: Colors.grey.shade500),
                  ),
                )
              : ListView.builder(
                  padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 4),
                  itemCount: vault.entries.length,
                  itemBuilder: (ctx, i) {
                    final entry = vault.entries[i];
                    return _entryTile(ctx, entry);
                  },
                ),
        ),
      ],
    );
  }

  Widget _entryTile(BuildContext ctx, Entry entry) {
    return ListTile(
      leading: CircleAvatar(
        backgroundColor: Theme.of(ctx).colorScheme.primaryContainer,
        child: Icon(
          entry.url.contains('github') ? Icons.code
          : entry.url.contains('mail') ? Icons.email
          : entry.url.isNotEmpty ? Icons.language
          : Icons.vpn_key,
          color: Theme.of(ctx).colorScheme.onPrimaryContainer,
          size: 20,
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
