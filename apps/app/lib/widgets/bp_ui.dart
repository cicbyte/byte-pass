/// 通用小部件：灵光风格 —— 软圆角卡片、圆形图标钮、胶囊按钮、衬线标题
library bp_ui;

import 'package:flutter/material.dart';
import '../theme/bp_theme.dart';

/// 卡片面板（白色软圆角，极淡描边）
BoxDecoration bpPanel(BuildContext ctx, {double radius = 22, bool strong = false}) {
  final c = BpColors.of(ctx);
  return BoxDecoration(
    color: c.card,
    borderRadius: BorderRadius.circular(radius),
    border: Border.all(color: strong ? c.lineStrong : c.line),
  );
}

/// 衬线大标题样式（灵光风：细字重、大字号的宋体/衬线）
TextStyle bpSerif(BuildContext ctx, {double size = 32, FontWeight weight = FontWeight.w500, Color? color, double height = 1.35}) {
  final c = BpColors.of(ctx);
  return TextStyle(
    fontSize: size,
    fontWeight: weight,
    color: color ?? c.ink,
    height: height,
    fontFamily: 'serif',
    fontFamilyFallback: kSerifFallback,
  );
}

/// 顶部小标题（大写 eyebrow 风格）
class BpEyebrow extends StatelessWidget {
  final String text;
  const BpEyebrow(this.text, {super.key});

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    return Text(
      text,
      style: TextStyle(fontSize: 11, fontWeight: FontWeight.w500, color: c.sub2),
    );
  }
}

/// 状态胶囊（图标/圆点 + 文案）
class BpPill extends StatelessWidget {
  final String label;
  final Color? color;
  final Color? bg;
  final IconData? icon;
  final bool dot;
  final EdgeInsets padding;

  const BpPill(
    this.label, {
    super.key,
    this.color,
    this.bg,
    this.icon,
    this.dot = false,
    this.padding = const EdgeInsets.symmetric(horizontal: 10, vertical: 5),
  });

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    final fg = color ?? c.sub;
    return Container(
      padding: padding,
      decoration: BoxDecoration(
        color: bg ?? c.card2,
        borderRadius: BorderRadius.circular(999),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          if (dot) ...[
            Container(
              width: 5,
              height: 5,
              decoration: BoxDecoration(color: fg, shape: BoxShape.circle),
            ),
            const SizedBox(width: 5),
          ],
          if (icon != null) ...[
            Icon(icon, size: 12, color: fg),
            const SizedBox(width: 4),
          ],
          Text(
            label,
            style: TextStyle(fontSize: 11, fontWeight: FontWeight.w500, color: fg),
          ),
        ],
      ),
    );
  }
}

/// 圆形图标钮（返回 / 同步 / 复制等），默认白底圆形
class BpIconBox extends StatelessWidget {
  final IconData icon;
  final VoidCallback? onTap;
  final double size;
  final double iconSize;
  final Color? color;
  final Color? bg;
  final double? radius;
  final String? tooltip;
  final bool border;

  const BpIconBox({
    super.key,
    required this.icon,
    this.onTap,
    this.size = 42,
    this.iconSize = 19,
    this.color,
    this.bg,
    this.radius,
    this.tooltip,
    this.border = true,
  });

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    final r = radius ?? size / 2;
    final box = Material(
      color: bg ?? c.card,
      borderRadius: BorderRadius.circular(r),
      child: InkWell(
        onTap: onTap,
        borderRadius: BorderRadius.circular(r),
        child: Container(
          width: size,
          height: size,
          decoration: border
              ? BoxDecoration(
                  borderRadius: BorderRadius.circular(r),
                  border: Border.all(color: c.line),
                )
              : null,
          child: Icon(icon, size: iconSize, color: color ?? c.ink),
        ),
      ),
    );
    return tooltip == null ? box : Tooltip(message: tooltip!, child: box);
  }
}

/// 列表行右侧的圆形描边箭头按钮（灵光卡片右侧的 ↗）
class BpArrowCircle extends StatelessWidget {
  final VoidCallback? onTap;
  final IconData icon;
  final double size;
  const BpArrowCircle({super.key, this.onTap, this.icon = Icons.north_east, this.size = 38});

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    return Material(
      color: Colors.transparent,
      shape: const CircleBorder(),
      child: InkWell(
        onTap: onTap,
        customBorder: const CircleBorder(),
        child: Container(
          width: size,
          height: size,
          decoration: BoxDecoration(
            shape: BoxShape.circle,
            border: Border.all(color: c.lineStrong),
          ),
          child: Icon(icon, size: size * 0.42, color: c.ink),
        ),
      ),
    );
  }
}

/// 评价徽标（复制成功、配对成功等）
class BpStatusLine extends StatelessWidget {
  final IconData icon;
  final String text;
  final Color? color;
  const BpStatusLine(this.text, {super.key, this.icon = Icons.check_circle_outline, this.color});

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    final fg = color ?? c.brand;
    return Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        Icon(icon, size: 13, color: fg),
        const SizedBox(width: 5),
        Flexible(
          child: Text(text, style: TextStyle(fontSize: 11, fontWeight: FontWeight.w500, color: fg)),
        ),
      ],
    );
  }
}

/// 页面顶部返回 + 居中标题 + 可选右侧
class BpHeaderBar extends StatelessWidget {
  final String title;
  final VoidCallback? onBack;
  final Widget? trailing;
  const BpHeaderBar({super.key, required this.title, this.onBack, this.trailing});

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    return HeightBar(
      child: Stack(
        alignment: Alignment.center,
        children: [
          if (onBack != null)
            Align(
              alignment: Alignment.centerLeft,
              child: BpIconBox(icon: Icons.arrow_back_ios_new, size: 40, iconSize: 16, onTap: onBack, tooltip: '返回'),
            ),
          Text(title, style: TextStyle(fontSize: 16, fontWeight: FontWeight.w600, color: c.ink)),
          if (trailing != null) Align(alignment: Alignment.centerRight, child: trailing),
        ],
      ),
    );
  }
}

/// 44 高 header 容器
class HeightBar extends StatelessWidget {
  final Widget child;
  const HeightBar({super.key, required this.child});

  @override
  Widget build(BuildContext context) => SizedBox(height: 44, child: child);
}

/// 输入框外壳：白色软圆角卡片 + 小标签 + 值
class BpFieldBox extends StatelessWidget {
  final String label;
  final Widget child;
  final Widget? suffix;
  final EdgeInsets padding;
  const BpFieldBox({
    super.key,
    required this.label,
    required this.child,
    this.suffix,
    this.padding = const EdgeInsets.fromLTRB(16, 11, 10, 11),
  });

  @override
  Widget build(BuildContext context) {
    final c = BpColors.of(context);
    return Container(
      padding: padding,
      decoration: BoxDecoration(
        color: c.card,
        borderRadius: BorderRadius.circular(18),
        border: Border.all(color: c.line),
      ),
      child: Row(
        children: [
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(label, style: TextStyle(fontSize: 11, color: c.sub2, fontWeight: FontWeight.w400)),
                const SizedBox(height: 3),
                child,
              ],
            ),
          ),
          if (suffix != null) ...[const SizedBox(width: 8), suffix!],
        ],
      ),
    );
  }
}

/// 无边框输入样式（放在 BpFieldBox 内）
InputDecoration bpInputDecoration(BuildContext ctx, {String? hint}) {
  final c = BpColors.of(ctx);
  return InputDecoration(
    hintText: hint,
    hintStyle: TextStyle(fontSize: 13, color: c.sub2),
    border: InputBorder.none,
    enabledBorder: InputBorder.none,
    focusedBorder: InputBorder.none,
    isDense: true,
    contentPadding: EdgeInsets.zero,
  );
}
