import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import 'screens/shell_screen.dart';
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
        themeMode: ThemeMode.light,
        home: const AppShell(),
      ),
    );
  }
}
