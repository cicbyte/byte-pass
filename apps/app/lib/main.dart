import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import 'services/vault_provider.dart';
import 'screens/home_screen.dart';
import 'screens/sync_screen.dart';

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
        theme: ThemeData(
          colorScheme: ColorScheme.fromSeed(
            seedColor: const Color(0xFF2563EB),
            brightness: Brightness.light,
          ),
          useMaterial3: true,
        ),
        darkTheme: ThemeData(
          colorScheme: ColorScheme.fromSeed(
            seedColor: const Color(0xFF60A5FA),
            brightness: Brightness.dark,
          ),
          useMaterial3: true,
        ),
        themeMode: ThemeMode.system,
        home: const HomeScreen(),
        routes: {
          '/sync': (ctx) => const SyncScreen(),
        },
      ),
    );
  }
}
