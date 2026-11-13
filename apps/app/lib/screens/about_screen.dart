import 'package:flutter/material.dart';
import '../theme/bp_theme.dart';
import '../widgets/bp_ui.dart';

/// 关于 byte-pass（独立二级页面）
class AboutScreen extends StatelessWidget {
  const AboutScreen({super.key});

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    return Scaffold(
      body: SafeArea(
        bottom: false,
        child: ListView(
          padding: const EdgeInsets.fromLTRB(20, 8, 20, 28),
          children: [
            BpHeaderBar(title: '关于 byte-pass', onBack: () => Navigator.pop(context)),
            const SizedBox(height: 28),
            Center(
              child: Container(
                width: 96,
                height: 96,
                decoration: BoxDecoration(
                  shape: BoxShape.circle,
                  gradient: LinearGradient(
                    begin: Alignment.topLeft,
                    end: Alignment.bottomRight,
                    colors: [c.iceSoft, c.brandSoft],
                  ),
                ),
                child: Icon(Icons.shield_outlined, size: 42, color: c.ink),
              ),
            ),
            const SizedBox(height: 16),
            Text('byte-pass', textAlign: TextAlign.center, style: bpSerif(context, size: 26, weight: FontWeight.w500)),
            const SizedBox(height: 4),
            Text('版本 0.1.0', textAlign: TextAlign.center, style: TextStyle(fontSize: 12.5, color: c.sub2)),
            const SizedBox(height: 24),
            Container(
              padding: const EdgeInsets.all(18),
              decoration: BoxDecoration(
                color: c.card,
                borderRadius: BorderRadius.circular(24),
                border: Border.all(color: c.line),
              ),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text('本地优先的密码管理器', style: TextStyle(fontSize: 15, fontWeight: FontWeight.w600, color: c.ink)),
                  const SizedBox(height: 8),
                  Text(
                    '保险库在本机以 Argon2id + XChaCha20-Poly1305 加密，局域网同步到桌面端，不经过云端。',
                    style: TextStyle(fontSize: 13, color: c.sub, height: 1.6),
                  ),
                ],
              ),
            ),
            const SizedBox(height: 16),
            _InfoRow(icon: Icons.lock_outline, label: '加密算法', value: 'Argon2id · XChaCha20-Poly1305'),
            const SizedBox(height: 10),
            _InfoRow(icon: Icons.sync, label: '同步方式', value: '局域网 · 端到端密文'),
            const SizedBox(height: 10),
            _InfoRow(icon: Icons.devices_outlined, label: '平台支持', value: 'Android / iOS · 桌面端'),
          ],
        ),
      ),
    );
  }
}

class _InfoRow extends StatelessWidget {
  final IconData icon;
  final String label;
  final String value;
  const _InfoRow({required this.icon, required this.label, required this.value});

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 13),
      decoration: BoxDecoration(
        color: c.card,
        borderRadius: BorderRadius.circular(20),
        border: Border.all(color: c.line),
      ),
      child: Row(
        children: [
          Icon(icon, size: 18, color: c.sub),
          const SizedBox(width: 12),
          Text(label, style: TextStyle(fontSize: 13.5, color: c.ink)),
          const Spacer(),
          Text(value, style: TextStyle(fontSize: 12, color: c.sub2)),
        ],
      ),
    );
  }
}
