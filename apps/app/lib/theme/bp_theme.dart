/// 移动端视觉令牌：参考「灵光」的浅色柔和风格
///
/// 暖白底、白色大圆角软卡片（极淡描边）、深墨文字、淡青蓝点缀；
/// 主按钮为深色胶囊。所有取色集中于此。
library;

import 'package:flutter/material.dart';

@immutable
class BpColors extends ThemeExtension<BpColors> {
  const BpColors({
    required this.brand,
    required this.brandSoft,
    required this.ink,
    required this.sub,
    required this.sub2,
    required this.line,
    required this.lineStrong,
    required this.bg,
    required this.card,
    required this.card2,
    required this.card3,
    required this.danger,
    required this.dangerSoft,
    required this.star,
    required this.amber,
    required this.amberSoft,
    required this.ice,
    required this.iceSoft,
    required this.button,
    required this.buttonText,
    required this.tileBg,
    required this.tileFg,
  });

  /// 强调色（淡青蓝）
  final Color brand;
  final Color brandSoft;
  final Color ink;
  final Color sub;
  final Color sub2;
  final Color line;
  final Color lineStrong;
  final Color bg;
  final Color card;
  final Color card2;
  final Color card3;
  final Color danger;
  final Color dangerSoft;
  final Color star;
  final Color amber;
  final Color amberSoft;
  final Color ice;
  final Color iceSoft;

  /// 主按钮底色与文字色（深色胶囊）
  final Color button;
  final Color buttonText;

  /// 站点图标色块（背景/前景，6 组闭环）
  final List<Color> tileBg;
  final List<Color> tileFg;

  int _toneIndex(String key) => key.isEmpty ? 0 : key.hashCode.abs() % tileBg.length;

  Color tileBgFor(String key) => tileBg[_toneIndex(key)];
  Color tileFgFor(String key) => tileFg[_toneIndex(key)];

  /// 灵光浅色主题（深色模式下仍沿用浅色，保证视觉一致）
  static const BpColors light = BpColors(
    brand: Color(0xFF3C9E92),
    brandSoft: Color(0xFFE3F3EF),
    ink: Color(0xFF1C1F22),
    sub: Color(0xFF6E757C),
    sub2: Color(0xFFA3A9AF),
    line: Color(0xFFEDEEF0),
    lineStrong: Color(0xFFDDDFE3),
    bg: Color(0xFFFAFAFA),
    card: Color(0xFFFFFFFF),
    card2: Color(0xFFF4F5F6),
    card3: Color(0xFFE9EBEE),
    danger: Color(0xFFC25B4E),
    dangerSoft: Color(0xFFFAE8E5),
    star: Color(0xFFE0A63C),
    amber: Color(0xFFB77A1C),
    amberSoft: Color(0xFFFBF1DC),
    ice: Color(0xFF4F8FB8),
    iceSoft: Color(0xFFE4F0F7),
    button: Color(0xFF1C1F22),
    buttonText: Color(0xFFFFFFFF),
    tileBg: [Color(0xFFEAF1F8), Color(0xFFE4F3F0), Color(0xFFF8E9EC), Color(0xFFF8F0E4), Color(0xFFECEEF2), Color(0xFFE7EFF5)],
    tileFg: [Color(0xFF3B6E9C), Color(0xFF3C9E92), Color(0xFFB05A70), Color(0xFFA87A28), Color(0xFF5A6674), Color(0xFF4A7A9E)],
  );

  static const BpColors dark = light;

  static BpColors of(BuildContext context) =>
      Theme.of(context).extension<BpColors>() ?? light;

  @override
  BpColors copyWith({
    Color? brand,
    Color? brandSoft,
    Color? ink,
    Color? sub,
    Color? sub2,
    Color? line,
    Color? lineStrong,
    Color? bg,
    Color? card,
    Color? card2,
    Color? card3,
    Color? danger,
    Color? dangerSoft,
    Color? star,
    Color? amber,
    Color? amberSoft,
    Color? ice,
    Color? iceSoft,
    Color? button,
    Color? buttonText,
    List<Color>? tileBg,
    List<Color>? tileFg,
  }) {
    return BpColors(
      brand: brand ?? this.brand,
      brandSoft: brandSoft ?? this.brandSoft,
      ink: ink ?? this.ink,
      sub: sub ?? this.sub,
      sub2: sub2 ?? this.sub2,
      line: line ?? this.line,
      lineStrong: lineStrong ?? this.lineStrong,
      bg: bg ?? this.bg,
      card: card ?? this.card,
      card2: card2 ?? this.card2,
      card3: card3 ?? this.card3,
      danger: danger ?? this.danger,
      dangerSoft: dangerSoft ?? this.dangerSoft,
      star: star ?? this.star,
      amber: amber ?? this.amber,
      amberSoft: amberSoft ?? this.amberSoft,
      ice: ice ?? this.ice,
      iceSoft: iceSoft ?? this.iceSoft,
      button: button ?? this.button,
      buttonText: buttonText ?? this.buttonText,
      tileBg: tileBg ?? this.tileBg,
      tileFg: tileFg ?? this.tileFg,
    );
  }

  @override
  BpColors lerp(BpColors? other, double t) {
    if (other is! BpColors) return this;
    return BpColors(
      brand: Color.lerp(brand, other.brand, t)!,
      brandSoft: Color.lerp(brandSoft, other.brandSoft, t)!,
      ink: Color.lerp(ink, other.ink, t)!,
      sub: Color.lerp(sub, other.sub, t)!,
      sub2: Color.lerp(sub2, other.sub2, t)!,
      line: Color.lerp(line, other.line, t)!,
      lineStrong: Color.lerp(lineStrong, other.lineStrong, t)!,
      bg: Color.lerp(bg, other.bg, t)!,
      card: Color.lerp(card, other.card, t)!,
      card2: Color.lerp(card2, other.card2, t)!,
      card3: Color.lerp(card3, other.card3, t)!,
      danger: Color.lerp(danger, other.danger, t)!,
      dangerSoft: Color.lerp(dangerSoft, other.dangerSoft, t)!,
      star: Color.lerp(star, other.star, t)!,
      amber: Color.lerp(amber, other.amber, t)!,
      amberSoft: Color.lerp(amberSoft, other.amberSoft, t)!,
      ice: Color.lerp(ice, other.ice, t)!,
      iceSoft: Color.lerp(iceSoft, other.iceSoft, t)!,
      button: Color.lerp(button, other.button, t)!,
      buttonText: Color.lerp(buttonText, other.buttonText, t)!,
      tileBg: [
        for (var i = 0; i < tileBg.length; i++)
          Color.lerp(tileBg[i], other.tileBg[i], t)!,
      ],
      tileFg: [
        for (var i = 0; i < tileFg.length; i++)
          Color.lerp(tileFg[i], other.tileFg[i], t)!,
      ],
    );
  }
}

/// 衬线标题字体（中文用系统 Noto Serif CJK，回退默认）
const List<String> kSerifFallback = ['NotoSerifCJK-Regular', 'Noto Serif CJK SC', 'Source Han Serif SC'];

ThemeData bpLightTheme() => _base(Brightness.light, BpColors.light);

ThemeData bpDarkTheme() => _base(Brightness.light, BpColors.light);

ThemeData _base(Brightness brightness, BpColors c) {
  final scheme = ColorScheme(
    brightness: brightness,
    primary: c.button,
    onPrimary: c.buttonText,
    secondary: c.brand,
    onSecondary: c.buttonText,
    error: c.danger,
    onError: c.buttonText,
    surface: c.card,
    onSurface: c.ink,
    surfaceContainerHighest: c.card2,
    onSurfaceVariant: c.sub,
    outline: c.line,
    outlineVariant: c.line,
    shadow: Colors.black,
    scrim: Colors.black,
    inverseSurface: c.ink,
    onInverseSurface: c.bg,
    inversePrimary: c.brandSoft,
  );
  final base = ThemeData(useMaterial3: true, colorScheme: scheme, brightness: brightness);
  return base.copyWith(
    scaffoldBackgroundColor: c.bg,
    canvasColor: c.bg,
    dividerColor: c.line,
    splashFactory: NoSplash.splashFactory,
    highlightColor: Colors.transparent,
    extensions: [c],
    textTheme: base.textTheme.apply(bodyColor: c.ink, displayColor: c.ink),
    iconTheme: IconThemeData(color: c.sub, size: 18),
    appBarTheme: AppBarTheme(
      backgroundColor: c.bg,
      foregroundColor: c.ink,
      elevation: 0,
      scrolledUnderElevation: 0,
      centerTitle: true,
      titleTextStyle: TextStyle(fontSize: 14, fontWeight: FontWeight.w600, color: c.ink),
    ),
    inputDecorationTheme: InputDecorationTheme(
      filled: false,
      hintStyle: TextStyle(color: c.sub2, fontSize: 13),
      labelStyle: TextStyle(color: c.sub2, fontSize: 11),
      isDense: true,
    ),
    filledButtonTheme: FilledButtonThemeData(
      style: FilledButton.styleFrom(
        backgroundColor: c.button,
        foregroundColor: c.buttonText,
        minimumSize: const Size.fromHeight(52),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(999)),
        textStyle: const TextStyle(fontSize: 15, fontWeight: FontWeight.w600),
      ),
    ),
    outlinedButtonTheme: OutlinedButtonThemeData(
      style: OutlinedButton.styleFrom(
        foregroundColor: c.ink,
        backgroundColor: c.card,
        side: BorderSide(color: c.lineStrong),
        minimumSize: const Size.fromHeight(48),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(999)),
        textStyle: const TextStyle(fontSize: 13, fontWeight: FontWeight.w500),
      ),
    ),
    textButtonTheme: TextButtonThemeData(
      style: TextButton.styleFrom(
        foregroundColor: c.ink,
        textStyle: const TextStyle(fontSize: 13, fontWeight: FontWeight.w500),
      ),
    ),
    switchTheme: SwitchThemeData(
      thumbColor: WidgetStateProperty.all(Colors.white),
      trackColor: WidgetStateProperty.resolveWith(
        (s) => s.contains(WidgetState.selected) ? c.button : c.card3,
      ),
      trackOutlineColor: WidgetStateProperty.all(Colors.transparent),
    ),
    sliderTheme: SliderThemeData(
      activeTrackColor: c.button,
      inactiveTrackColor: c.card3,
      thumbColor: Colors.white,
      overlayColor: Colors.transparent,
      trackHeight: 4,
      thumbShape: const RoundSliderThumbShape(enabledThumbRadius: 7),
    ),
    snackBarTheme: SnackBarThemeData(
      backgroundColor: c.ink,
      contentTextStyle: TextStyle(color: c.bg, fontSize: 13),
      behavior: SnackBarBehavior.floating,
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16)),
    ),
    dialogTheme: DialogThemeData(
      backgroundColor: c.card,
      surfaceTintColor: Colors.transparent,
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(24)),
      titleTextStyle: TextStyle(fontSize: 17, fontWeight: FontWeight.w600, color: c.ink),
      contentTextStyle: TextStyle(fontSize: 13, height: 1.5, color: c.sub),
    ),
    bottomSheetTheme: BottomSheetThemeData(
      backgroundColor: c.card,
      surfaceTintColor: Colors.transparent,
      shape: const RoundedRectangleBorder(
        borderRadius: BorderRadius.vertical(top: Radius.circular(26)),
      ),
    ),
    progressIndicatorTheme: ProgressIndicatorThemeData(color: c.button),
  );
}
