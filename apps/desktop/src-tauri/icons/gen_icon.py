"""
生成 byte-pass 任务栏图标（方案 A：盾牌 + 锁孔）

输出：
  icon.png  — 512x512 高清 PNG
  icon.ico  — 多尺寸 ICO（16/24/32/48/64/128/256）
"""
from PIL import Image, ImageDraw
import math

BLUE = (96, 165, 250, 255)      # #60A5FA
BLUE_DARK = (59, 130, 246, 255) # #3B82F6
BG = (15, 23, 42, 255)          # #0F172A 深色底


def make_logo(size: int) -> Image.Image:
    SS = 4
    S = size * SS
    canvas = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = ImageDraw.Draw(canvas)
    k = S / 128

    # 1. 圆形深色底
    d.ellipse([8*k, 8*k, 120*k, 120*k], fill=BG)

    # 2. 盾牌轮廓（贝塞尔近似用多边形）
    shield_pts = [
        (64*k, 16*k),   # 顶
        (22*k, 36*k),   # 左上
        (22*k, 68*k),   # 左中
        (64*k, 112*k),  # 底
        (106*k, 68*k),  # 右中
        (106*k, 36*k),  # 右上
    ]
    # 填充半透明蓝
    d.polygon(shield_pts, fill=(96, 165, 250, 40))
    # 描边
    d.polygon(shield_pts, outline=(96, 165, 250, 200), width=int(2.5*k))

    # 3. 锁孔：圆环 + 竖条
    cx, cy = 64*k, 58*k
    r = 13*k
    d.ellipse([cx-r, cy-r, cx+r, cy+r], outline=BLUE, width=int(3*k))
    # 竖条
    bar_w = 7*k
    bar_top = cy + r * 0.6
    bar_bot = cy + r * 0.6 + 20*k
    d.rounded_rectangle(
        [cx - bar_w/2, bar_top, cx + bar_w/2, bar_bot],
        radius=bar_w/2, fill=BLUE
    )

    return canvas.resize((size, size), Image.LANCZOS)


def main():
    import os
    out_dir = os.path.dirname(os.path.abspath(__file__))

    big = make_logo(512)
    big.save(os.path.join(out_dir, "icon.png"))
    print("✓ icon.png (512x512)")

    ico_sizes = [(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]
    ico_src = make_logo(256)
    ico_src.save(os.path.join(out_dir, "icon.ico"), format="ICO", sizes=ico_sizes)
    print(f"✓ icon.ico ({[s[0] for s in ico_sizes]})")


if __name__ == "__main__":
    main()
