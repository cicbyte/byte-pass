import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import 'screens/home_screen.dart';
import 'screens/sync_screen.dart';
import 'services/vault_provider.dart';
import 'theme/bp_theme.dart';

void main() {
  runApp(const BytePassApp());
}

class BytePassApp extends StatelessWidget {
  const BytePassApp({super.key});

  @override
  Widget build(BuildContext context) {
    return ChangeNotifierProvider(
      create: (_) => VaultProvider(),
      child: MaterialApp(
        title: 'byte-pass',
        debugShowCheckedModeBanner: false,
        theme: bpLightTheme(),
        darkTheme: bpDarkTheme(),
        themeMode: ThemeMode.system,
        home: const HomeScreen(),
        routes: {
          '/sync': (ctx) => const SyncScreen(),
        },
      ),
    );
  }
}
