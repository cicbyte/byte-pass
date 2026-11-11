import 'package:flutter/material.dart';
import 'package:mobile_scanner/mobile_scanner.dart';

/// 扫码配对：全屏相机取景，识别 bp-sync:// 配对码后携带原文返回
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
  String? _missHint; // 扫到非配对码时的提示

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
        _done = true;
        Navigator.of(context).pop(value);
        return;
      }
      if (value != _missHint) {
        // 扫到了二维码但不是配对码，给出提示并继续等待
        setState(() => _missHint = value.length > 24 ? '${value.substring(0, 24)}…' : value);
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      backgroundColor: Colors.black,
      appBar: AppBar(
        title: const Text('扫码配对'),
        backgroundColor: Colors.black,
        foregroundColor: Colors.white,
        actions: [
          // 手电筒（暗环境扫码）
          IconButton(
            icon: const Icon(Icons.flashlight_on_outlined),
            tooltip: '手电筒',
            onPressed: () => _controller.toggleTorch(),
          ),
        ],
      ),
      body: Stack(
        children: [
          MobileScanner(
            controller: _controller,
            onDetect: _onDetect,
            errorBuilder: (ctx, error) => _cameraError(ctx, error),
          ),
          // 取景框
          Center(
            child: Container(
              width: 240,
              height: 240,
              decoration: BoxDecoration(
                border: Border.all(color: Colors.white70, width: 2),
                borderRadius: BorderRadius.circular(16),
              ),
            ),
          ),
          // 底部提示
          Positioned(
            left: 0,
            right: 0,
            bottom: 48,
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                Container(
                  margin: const EdgeInsets.symmetric(horizontal: 32),
                  padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 10),
                  decoration: BoxDecoration(
                    color: Colors.black54,
                    borderRadius: BorderRadius.circular(10),
                  ),
                  child: Text(
                    _missHint == null
                        ? '对准桌面端 设置 → 同步 中的二维码'
                        : '$_missHint\n不是 byte-pass 配对码',
                    textAlign: TextAlign.center,
                    style: const TextStyle(color: Colors.white, fontSize: 13),
                  ),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  /// 相机不可用（未授权/被占用）：提示改用手动输入
  Widget _cameraError(BuildContext ctx, Object error) {
    final denied = error is MobileScannerException &&
        error.errorCode == MobileScannerErrorCode.permissionDenied;
    return Center(
      child: Padding(
        padding: const EdgeInsets.all(32),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Icon(Icons.no_photography, size: 56, color: Colors.grey.shade400),
            const SizedBox(height: 16),
            Text(
              denied ? '相机权限被拒绝' : '相机不可用',
              style: const TextStyle(color: Colors.white, fontSize: 16),
            ),
            const SizedBox(height: 8),
            const Text(
              '可在系统设置中授予相机权限，\n或返回使用手动输入配对',
              textAlign: TextAlign.center,
              style: TextStyle(color: Colors.white54, fontSize: 13),
            ),
            const SizedBox(height: 20),
            OutlinedButton(
              onPressed: () => Navigator.of(ctx).pop(),
              child: const Text('返回手动输入'),
            ),
          ],
        ),
      ),
    );
  }
}
