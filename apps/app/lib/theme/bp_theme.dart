library;

import 'package:flutter/material.dart';

/// 保险库视觉令牌（移动端）
///
/// 冷白底 + 品牌蓝主导 + 六色分类块；深色按「底压深、面板抬升、
/// 文字近白不发灰」派生。全部取色集中在此，屏幕层不再散落硬编码。
@immutable
class BpColors extends ThemeExtension<BpColors> {
  const BpColors({
    required this.brand,
    required this.ink,
    required this.sub,
    required this.line,
    required this.bg,
    required this.card,
    required this.danger,
    required this.star,
    required this.tilePalette,
  });

  /// 品牌蓝（激活、主按钮、TOTP 码）
  final Color brand;

  /// 主文字
  final Color ink;

  /// 次要文字（对比度 ≥4.5:1）
  final Color sub;

  /// 分隔线 / 描边
  final Color line;

  /// 页面底色
  final Color bg;

  /// 卡片面
  final Color card;

  /// 危险操作
  final Color danger;

  /// 收藏星标
  final Color star;

  /// 分类色块（六色，按标题哈希稳定取用）
  final List<Color> tilePalette;

  /// 标题 → 稳定分类色（同一站点永远同色）
  Color tileFor(String title) =>
      tilePalette[title.hashCode.abs() % tilePalette.length];

  static const BpColors light = BpColors(
    brand: Color(0xFF2E5BFF),
    ink: Color(0xFF18202E),
    sub: Color(0xFF6A7383),
    line: Color(0xFFE2E7F2),
    bg: Color(0xFFF1F4FB),
    card: Color(0xFFFFFFFF),
    danger: Color(0xFFD33A3F),
    star: Color(0xFFE8A93C),
    tilePalette: [
      Color(0xFF3D6BE8),
      Color(0xFF7A4FD6),
      Color(0xFFF0823C),
      Color(0xFF2FA360),
      Color(0xFF1F9E92),
      Color(0xFFD99A2B),
    ],
  );

  static const BpColors dark = BpColors(
    brand: Color(0xFF7C97FF),
    ink: Color(0xFFF1F4FA),
    sub: Color(0xFFA9B2C2),
    line: Color(0xFF2A3448),
    bg: Color(0xFF0E1322),
    card: Color(0xFF1A2233),
    danger: Color(0xFFF2555A),
    star: Color(0xFFF0BC5A),
    tilePalette: [
      Color(0xFF5C84F0),
      Color(0xFF9B77E3),
      Color(0xFFF59A5F),
      Color(0xFF4FBF7E),
      Color(0xFF36B3A6),
      Color(0xFFE5AF4E),
    ],
  );

  static BpColors of(BuildContext context) =>
      Theme.of(context).extension<BpColors>() ?? light;

  @override
  BpColors copyWith({
    Color? brand,
    Color? ink,
    Color? sub,
    Color? line,
    Color? bg,
    Color? card,
    Color? danger,
    Color? star,
    List<Color>? tilePalette,
  }) {
    return BpColors(
      brand: brand ?? this.brand,
      ink: ink ?? this.ink,
      sub: sub ?? this.sub,
      line: line ?? this.line,
      bg: bg ?? this.bg,
      card: card ?? this.card,
      danger: danger ?? this.danger,
      star: star ?? this.star,
      tilePalette: tilePalette ?? this.tilePalette,
    );
  }

  @override
  BpColors lerp(BpColors? other, double t) {
    if (other is! BpColors) return this;
    return BpColors(
      brand: Color.lerp(brand, other.brand, t)!,
      ink: Color.lerp(ink, other.ink, t)!,
      sub: Color.lerp(sub, other.sub, t)!,
      line: Color.lerp(line, other.line, t)!,
      bg: Color.lerp(bg, other.bg, t)!,
      card: Color.lerp(card, other.card, t)!,
      danger: Color.lerp(danger, other.danger, t)!,
      star: Color.lerp(star, other.star, t)!,
      tilePalette: [
        for (var i = 0; i < tilePalette.length; i++)
          Color.lerp(tilePalette[i], other.tilePalette[i], t)!,
      ],
    );
  }
}

/// 构建浅色主题
ThemeData bpLightTheme() {
  const c = BpColors.light;
  final scheme = ColorScheme.light(
    primary: c.brand,
    onPrimary: Colors.white,
    secondary: c.brand,
    onSecondary: Colors.white,
    surface: c.card,
    onSurface: c.ink,
    surfaceContainerHighest: c.bg,
    onSurfaceVariant: c.sub,
    error: c.danger,
    onError: Colors.white,
    outlineVariant: c.line,
  );
  return _base(scheme, c);
}

/// 构建深色主题（面板明显抬升、文字近白）
ThemeData bpDarkTheme() {
  const c = BpColors.dark;
  final scheme = ColorScheme.dark(
    primary: c.brand,
    onPrimary: const Color(0xFF101728),
    secondary: c.brand,
    onSecondary: const Color(0xFF101728),
    surface: c.card,
    onSurface: c.ink,
    surfaceContainerHighest: const Color(0xFF232C40),
    onSurfaceVariant: c.sub,
    error: c.danger,
    onError: const Color(0xFF2A0D0F),
    outlineVariant: c.line,
  );
  return _base(scheme, c);
}

ThemeData _base(ColorScheme scheme, BpColors c) {
  final base = ThemeData(useMaterial3: true, colorScheme: scheme);
  return base.copyWith(
    scaffoldBackgroundColor: c.bg,
    extensions: [c],
    appBarTheme: AppBarTheme(
      backgroundColor: c.bg,
      foregroundColor: c.ink,
      elevation: 0,
      scrolledUnderElevation: 0,
      centerTitle: false,
      titleTextStyle: TextStyle(
        fontSize: 16,
        fontWeight: FontWeight.w700,
        color: c.ink,
      ),
    ),
    inputDecorationTheme: InputDecorationTheme(
      filled: true,
      fillColor: c.card,
      hintStyle: TextStyle(color: c.sub),
      labelStyle: TextStyle(color: c.sub),
      contentPadding: const EdgeInsets.symmetric(horizontal: 16, vertical: 12),
      enabledBorder: OutlineInputBorder(
        borderRadius: BorderRadius.circular(14),
        borderSide: BorderSide(color: c.line),
      ),
      focusedBorder: OutlineInputBorder(
        borderRadius: BorderRadius.circular(14),
        borderSide: BorderSide(color: c.brand, width: 1.6),
      ),
      errorBorder: OutlineInputBorder(
        borderRadius: BorderRadius.circular(14),
        borderSide: BorderSide(color: c.danger),
      ),
      focusedErrorBorder: OutlineInputBorder(
        borderRadius: BorderRadius.circular(14),
        borderSide: BorderSide(color: c.danger, width: 1.6),
      ),
    ),
    filledButtonTheme: FilledButtonThemeData(
      style: FilledButton.styleFrom(
        backgroundColor: scheme.brightness == Brightness.light
            ? c.ink
            : c.brand,
        foregroundColor: scheme.brightness == Brightness.light
            ? Colors.white
            : const Color(0xFF101728),
        minimumSize: const Size.fromHeight(48),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(14)),
        textStyle: const TextStyle(fontSize: 15, fontWeight: FontWeight.w800),
      ),
    ),
    outlinedButtonTheme: OutlinedButtonThemeData(
      style: OutlinedButton.styleFrom(
        foregroundColor: c.ink,
        side: BorderSide(color: c.line),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(14)),
      ),
    ),
    switchTheme: SwitchThemeData(
      thumbColor: WidgetStateProperty.resolveWith(
        (s) => s.contains(WidgetState.selected) ? Colors.white : c.sub,
      ),
      trackColor: WidgetStateProperty.resolveWith(
        (s) => s.contains(WidgetState.selected) ? c.brand : c.line,
      ),
    ),
    snackBarTheme: SnackBarThemeData(
      backgroundColor: c.ink,
      contentTextStyle: TextStyle(color: c.bg),
      behavior: SnackBarBehavior.floating,
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
    ),
    progressIndicatorTheme: ProgressIndicatorThemeData(color: c.brand),
  );
}
