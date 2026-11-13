import 'package:flutter/material.dart';
import 'package:mobile_scanner/mobile_scanner.dart';
import '../services/sync_service.dart';
import '../theme/bp_theme.dart';
import '../widgets/bp_ui.dart';

/// 扫码配对：全屏相机取景（对齐 Pencil 原型）
/// - 识别到 bp-sync:// 配对串后，关闭相机并弹出「已识别配对码」结果 sheet，
///   展示主机/端口/配对密钥/设备 ID，主按钮「拉取并解密」携带原文返回上一页。
/// - 相机权限被拒/不可用时展示替代视图（手动输入配对信息/前往系统设置）。
class PairingScanScreen extends StatefulWidget {
  const PairingScanScreen({super.key});

  @override
  State<PairingScanScreen> createState() => _PairingScanScreenState();
}

class _PairingScanScreenState extends State<PairingScanScreen> {
  final _controller = MobileScannerController(
    formats: const [BarcodeFormat.qrCode],
    detectionSpeed: DetectionSpeed.noDuplicates,
  );

  bool _done = false;
  String? _missHint;
  String? _detected;
  Object? _cameraError;

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  void _onDetect(BarcodeCapture capture) {
    if (_done) return;
    for (final barcode in capture.barcodes) {
      final value = barcode.rawValue;
      if (value == null) continue;
      if (value.startsWith('bp-sync://')) {
        if (SyncConfig.fromQrData(value, 'mobile-check') == null) {
          if (mounted && _missHint != value) {
            setState(() => _missHint = '配对码格式不完整，请在桌面端刷新二维码');
          }
          continue;
        }
        _done = true;
        setState(() => _detected = value);
        _controller.stop();
        return;
      }
      if (value != _missHint && mounted) {
        setState(() => _missHint = value.length > 24 ? '${value.substring(0, 24)}…' : value);
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final detected = _detected;
    if (detected != null) return _ResultSheet(uri: detected);
    if (_cameraError != null) {
      return Scaffold(body: _CameraDenied(error: _cameraError!));
    }

    final c = BpColors.of(context);
    return Scaffold(
      backgroundColor: Colors.black,
      body: Stack(
        fit: StackFit.expand,
        children: [
          MobileScanner(
            controller: _controller,
            onDetect: _onDetect,
            errorBuilder: (ctx, error) {
              if (_cameraError != error) {
                WidgetsBinding.instance.addPostFrameCallback((_) {
                  if (mounted) setState(() => _cameraError = error);
                });
              }
              return const SizedBox.shrink();
            },
          ),
          // 顶部暗色渐变
          Positioned(
            left: 0,
            right: 0,
            top: 0,
            height: 220,
            child: IgnorePointer(
              child: DecoratedBox(
                decoration: BoxDecoration(
                  gradient: LinearGradient(
                    begin: Alignment.topCenter,
                    end: Alignment.bottomCenter,
                    colors: [Colors.black.withValues(alpha: 0.72), Colors.transparent],
                  ),
                ),
              ),
            ),
          ),
          // 取景框四角
          Center(
            child: SizedBox(
              width: 280,
              height: 280,
              child: CustomPaint(painter: _ViewfinderPainter(color: c.brand)),
            ),
          ),
          // 标题 + 关闭 + 手电筒
          SafeArea(
            child: Column(
              children: [
                const SizedBox(height: 10),
                SizedBox(
                  height: 44,
                  child: Stack(
                    alignment: Alignment.center,
                    children: [
                      Positioned(
                        left: 20,
                        child: _glassBtn(
                          icon: Icons.close,
                          tooltip: '关闭',
                          onTap: () => Navigator.pop(context),
                        ),
                      ),
                      Positioned(
                        right: 20,
                        child: _glassBtn(
                          icon: Icons.flashlight_on_outlined,
                          tooltip: '手电筒',
                          onTap: () => _controller.toggleTorch(),
                        ),
                      ),
                      Column(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          const Text('扫码配对',
                              style: TextStyle(fontSize: 18, fontWeight: FontWeight.w600, color: Colors.white)),
                          const SizedBox(height: 2),
                          Text('对准桌面端的配对二维码',
                              style: TextStyle(fontSize: 11, color: Colors.white.withValues(alpha: 0.72))),
                        ],
                      ),
                    ],
                  ),
                ),
                const Spacer(),
                // 取景提示
                Padding(
                  padding: const EdgeInsets.only(bottom: 54),
                  child: Container(
                    padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 8),
                    decoration: BoxDecoration(
                      color: Colors.black.withValues(alpha: 0.55),
                      borderRadius: BorderRadius.circular(10),
                    ),
                    child: Text(
                      _missHint == null ? '正在识别配对码…' : '$_missHint\n不是 byte-pass 配对码',
                      textAlign: TextAlign.center,
                      style: TextStyle(fontSize: 11, color: Colors.white.withValues(alpha: 0.88)),
                    ),
                  ),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _glassBtn({required IconData icon, required String tooltip, required VoidCallback onTap}) {
    return Tooltip(
      message: tooltip,
      child: Material(
        color: Colors.white.withValues(alpha: 0.12),
        shape: const CircleBorder(),
        child: InkWell(
          customBorder: const CircleBorder(),
          onTap: onTap,
          child: SizedBox(
            width: 40,
            height: 40,
            child: Icon(icon, size: 18, color: Colors.white),
          ),
        ),
      ),
    );
  }
}

/// 取景框四角 + 中间扫描线
class _ViewfinderPainter extends CustomPainter {
  final Color color;
  const _ViewfinderPainter({required this.color});

  @override
  void paint(Canvas canvas, Size size) {
    final corner = Paint()
      ..color = color
      ..strokeWidth = 3
      ..strokeCap = StrokeCap.round
      ..style = PaintingStyle.stroke;
    const len = 28.0;
    final w = size.width;
    final h = size.height;

    void bracket(Offset o, double dx, double dy) {
      canvas.drawLine(o, o.translate(dx * len, 0), corner);
      canvas.drawLine(o, o.translate(0, dy * len), corner);
    }

    bracket(Offset.zero, 1, 1);
    bracket(Offset(w, 0), -1, 1);
    bracket(Offset(0, h), 1, -1);
    bracket(Offset(w, h), -1, -1);

    final line = Paint()
      ..color = color.withValues(alpha: 0.35)
      ..strokeWidth = 1.5;
    canvas.drawLine(Offset(8, h / 2), Offset(w - 8, h / 2), line);
  }

  @override
  bool shouldRepaint(covariant _ViewfinderPainter oldDelegate) => oldDelegate.color != color;
}

/// 识别结果 sheet（解析成功后展示配对信息）
class _ResultSheet extends StatelessWidget {
  final String uri;
  const _ResultSheet({required this.uri});

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    final cfg = SyncConfig.fromQrData(uri, 'mobile-preview');
    final host = cfg?.host ?? '—';
    final port = cfg?.port.toString() ?? '—';
    final key = cfg?.pairingKey ?? '';
    final keyMasked = key.length <= 12 ? key : '${key.substring(0, 6)}…${key.substring(key.length - 4)}';
    final device = cfg?.serverDeviceId ?? '—';

    return Scaffold(
      backgroundColor: c.bg,
      body: SafeArea(
        child: ListView(
          padding: const EdgeInsets.fromLTRB(20, 8, 20, 24),
          children: [
            BpHeaderBar(title: '扫码配对', onBack: () => Navigator.pop(context)),
            const SizedBox(height: 20),
            // 模拟相机识别成功画面（静态示意）
            Container(
              height: 170,
              decoration: BoxDecoration(
                color: c.card2,
                borderRadius: BorderRadius.circular(24),
                border: Border.all(color: c.line),
              ),
              alignment: Alignment.center,
              child: Column(
                mainAxisSize: MainAxisSize.min,
                children: [
                  Container(
                    width: 92,
                    height: 92,
                    decoration: BoxDecoration(
                      color: c.card,
                      borderRadius: BorderRadius.circular(18),
                    ),
                    child: Icon(Icons.qr_code_2, size: 72, color: c.ink),
                  ),
                  const SizedBox(height: 8),
                  Text('正在识别配对码…', style: TextStyle(fontSize: 10.5, color: c.sub)),
                ],
              ),
            ),
            const SizedBox(height: 18),
            Row(
              children: [
                Text('已识别配对码', style: TextStyle(fontSize: 14, fontWeight: FontWeight.w600, color: c.ink)),
                const Spacer(),
                BpPill('待确认', color: c.brand, bg: c.brandSoft),
              ],
            ),
            const SizedBox(height: 12),
            Container(
              padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 4),
              decoration: BoxDecoration(
                color: c.card,
                borderRadius: BorderRadius.circular(22),
                border: Border.all(color: c.line),
              ),
              child: Column(
                children: [
                  _kv(context, '主机', host),
                  _kv(context, '端口', port),
                  _kv(context, '配对密钥', keyMasked, mono: true),
                  _kv(context, '设备 ID', device, last: true, bold: true),
                ],
              ),
            ),
            const SizedBox(height: 14),
            Container(
              padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 10),
              decoration: BoxDecoration(
                color: c.brandSoft,
                borderRadius: BorderRadius.circular(10),
              ),
              child: Row(
                children: [
                  Icon(Icons.verified_outlined, size: 14, color: c.brand),
                  const SizedBox(width: 8),
                  Expanded(
                    child: Text('已识别有效配对串 · 返回后自动尝试配对',
                        style: TextStyle(fontSize: 10.5, fontWeight: FontWeight.w600, color: c.brand)),
                  ),
                ],
              ),
            ),
            const SizedBox(height: 24),
            FilledButton.icon(
              onPressed: () => Navigator.pop(context, uri),
              icon: const Icon(Icons.download, size: 18),
              label: const Text('返回并配对'),
            ),
          ],
        ),
      ),
    );
  }

  Widget _kv(BuildContext context, String label, String value, {bool mono = false, bool last = false, bool bold = false}) {
    final c = BpColors.of(context);
    return Column(
      children: [
        Padding(
          padding: const EdgeInsets.symmetric(vertical: 11),
          child: Row(
            children: [
              Text(label, style: TextStyle(fontSize: 10, color: c.sub2)),
              const Spacer(),
              Text(
                value,
                style: TextStyle(
                  fontSize: 10.5,
                  fontWeight: bold ? FontWeight.w600 : FontWeight.w500,
                  color: bold ? c.ink : c.sub,
                  fontFamily: mono ? 'monospace' : null,
                ),
              ),
            ],
          ),
        ),
        if (!last) Divider(height: 1, color: c.line),
      ],
    );
  }
}

/// 相机权限被拒 / 不可用视图
class _CameraDenied extends StatelessWidget {
  final Object error;
  const _CameraDenied({required this.error});

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    final denied = error is MobileScannerException &&
        (error as MobileScannerException).errorCode == MobileScannerErrorCode.permissionDenied;
    return ColoredBox(
      color: c.bg,
      child: SafeArea(
        child: Column(
          children: [
            Expanded(
              child: ListView(
                padding: const EdgeInsets.fromLTRB(20, 8, 20, 24),
                children: [
                  BpHeaderBar(title: '扫码配对', onBack: () => Navigator.pop(context)),
                  const SizedBox(height: 70),
                  Center(
                    child: Column(
                      children: [
                        Stack(
                          clipBehavior: Clip.none,
                          children: [
                            Container(
                              width: 96,
                              height: 96,
                              decoration: BoxDecoration(
                                color: c.card,
                                shape: BoxShape.circle,
                                border: Border.all(color: c.line),
                              ),
                              child: Icon(Icons.no_photography_outlined, size: 34, color: c.sub2),
                            ),
                            Positioned(
                              right: -2,
                              top: -2,
                              child: Container(
                                width: 26,
                                height: 26,
                                decoration: BoxDecoration(
                                  color: c.amberSoft,
                                  shape: BoxShape.circle,
                                  border: Border.all(color: c.card2),
                                ),
                                child: Icon(Icons.warning_amber_rounded, size: 15, color: c.amber),
                              ),
                            ),
                          ],
                        ),
                        const SizedBox(height: 16),
                        BpPill(denied ? '相机权限被拒绝' : '相机不可用', color: c.amber, bg: c.amberSoft),
                        const SizedBox(height: 14),
                        Text('无法使用相机',
                            style: TextStyle(fontSize: 24, fontWeight: FontWeight.w700, color: c.ink)),
                        const SizedBox(height: 6),
                        Text('请在系统设置中允许访问相机，或改用下方手动输入。',
                            textAlign: TextAlign.center,
                            style: TextStyle(fontSize: 12.5, color: c.sub)),
                        const SizedBox(height: 18),
                        Container(
                          padding: const EdgeInsets.all(12),
                          decoration: BoxDecoration(
                            color: c.card,
                            borderRadius: BorderRadius.circular(12),
                            border: Border.all(color: c.line),
                          ),
                          child: Row(
                            children: [
                              Icon(Icons.translate, size: 14, color: c.sub2),
                              const SizedBox(width: 8),
                              Expanded(
                                child: Text('仍可手动输入 IP、端口与配对密钥完成配对。',
                                    style: TextStyle(fontSize: 10.5, color: c.sub)),
                              ),
                            ],
                          ),
                        ),
                      ],
                    ),
                  ),
                ],
              ),
            ),
            Padding(
              padding: const EdgeInsets.fromLTRB(20, 10, 20, 24),
              child: Column(
                children: [
                  FilledButton.icon(
                    onPressed: () => Navigator.pop(context),
                    icon: const Icon(Icons.keyboard_alt_outlined, size: 18),
                    label: const Text('手动输入配对信息'),
                  ),
                  const SizedBox(height: 10),
                  OutlinedButton.icon(
                    onPressed: () => Navigator.pop(context),
                    icon: const Icon(Icons.settings_outlined, size: 17),
                    label: const Text('前往系统设置'),
                  ),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }
}
