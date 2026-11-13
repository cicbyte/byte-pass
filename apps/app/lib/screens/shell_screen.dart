import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import '../services/vault_provider.dart';
import '../theme/bp_theme.dart';
import 'home_screen.dart';
import 'sync_screen.dart';
import 'me_screen.dart';
import 'collections_screen.dart';

/// 底部 Tab 壳：保险库 / 分类 / 同步 / 我的（灵光风格）
class AppShell extends StatefulWidget {
  const AppShell({super.key});

  @override
  State<AppShell> createState() => _AppShellState();
}

class _AppShellState extends State<AppShell> {
  int _index = 0;

  @override
  Widget build(BuildContext context) {
    return Consumer<VaultProvider>(
      builder: (ctx, vault, _) {
        // 未解锁（锁定 / 未配对）时全屏显示登录/配对入口，不展示底部 Tab
        if (!vault.isDecrypted) {
          return const Scaffold(body: HomeScreen());
        }
        return Scaffold(
          body: IndexedStack(
            index: _index,
            children: [
              const HomeScreen(),
              CollectionsScreen(active: _index == 1),
              const SyncScreen(embedded: true),
              const MeScreen(),
            ],
          ),
          bottomNavigationBar: _BottomTabs(
            index: _index,
            onTap: (i) => setState(() => _index = i),
          ),
        );
      },
    );
  }
}

class _BottomTabs extends StatelessWidget {
  final int index;
  final ValueChanged<int> onTap;
  const _BottomTabs({required this.index, required this.onTap});

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    final items = [
      (Icons.lock_outline, Icons.lock_rounded, '保险库'),
      (Icons.grid_view_outlined, Icons.grid_view_rounded, '分类'),
      (Icons.sync_outlined, Icons.sync_rounded, '同步'),
      (Icons.person_outline, Icons.person_rounded, '我的'),
    ];
    return Container(
      decoration: BoxDecoration(
        color: c.bg,
        border: Border(top: BorderSide(color: c.line, width: 0.6)),
      ),
      child: SafeArea(
        top: false,
        child: SizedBox(
          height: 62,
          child: Row(
            children: [
              for (var i = 0; i < items.length; i++)
                Expanded(
                  child: GestureDetector(
                    behavior: HitTestBehavior.opaque,
                    onTap: () => onTap(i),
                    child: Column(
                      mainAxisAlignment: MainAxisAlignment.center,
                      children: [
                        Icon(
                          index == i ? items[i].$2 : items[i].$1,
                          size: 24,
                          color: index == i ? c.ink : c.sub2,
                        ),
                        const SizedBox(height: 3),
                        Text(
                          items[i].$3,
                          style: TextStyle(
                            fontSize: 10.5,
                            fontWeight: index == i ? FontWeight.w600 : FontWeight.w400,
                            color: index == i ? c.ink : c.sub2,
                          ),
                        ),
                      ],
                    ),
                  ),
                ),
            ],
          ),
        ),
      ),
    );
  }
}
