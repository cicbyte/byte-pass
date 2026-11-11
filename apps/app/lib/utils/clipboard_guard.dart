/// 剪贴板守卫：密码类内容复制后 30 秒自动清除
///
/// 清除前校验剪贴板内容仍是本次复制的值——用户若已复制其它内容则不动。
library;

import 'dart:async';
import 'package:flutter/services.dart';

class ClipboardGuard {
  ClipboardGuard._();
  static final ClipboardGuard instance = ClipboardGuard._();

  static const clearAfter = Duration(seconds: 30);
  Timer? _timer;

  /// 复制并在超时后自动清除
  void copy(String value) {
    Clipboard.setData(ClipboardData(text: value));
    _timer?.cancel();
    _timer = Timer(clearAfter, () async {
      final data = await Clipboard.getData('text/plain');
      if (data?.text == value) {
        await Clipboard.setData(const ClipboardData(text: ''));
      }
    });
  }

  void dispose() {
    _timer?.cancel();
  }
}
