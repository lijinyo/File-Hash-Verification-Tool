"""
生成智验助手的应用图标（开发期一次性脚本，不参与运行时构建）。
依赖 Pillow：python -m pip install pillow
"""

from __future__ import annotations

from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

SIZE = 1024
OUT_DIR = Path(__file__).resolve().parent.parent / "src-tauri" / "icons"

TOP_COLOR = (43, 196, 143)
BOTTOM_COLOR = (7, 113, 79)
WHITE = (255, 255, 255, 255)


def lerp(a: int, b: int, t: float) -> int:
    return round(a + (b - a) * t)


def rounded_mask(size: int, radius: int) -> Image.Image:
    mask = Image.new("L", (size, size), 0)
    draw = ImageDraw.Draw(mask)
    margin = int(size * 0.055)
    draw.rounded_rectangle(
        (margin, margin, size - margin, size - margin),
        radius=radius,
        fill=255,
    )
    return mask


def gradient(size: int) -> Image.Image:
    image = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    pixels = image.load()
    margin = int(size * 0.055)
    inner = size - margin * 2
    for y in range(size):
        t = min(1.0, max(0.0, (y - margin) / inner))
        eased = t * t * (3 - 2 * t)
        base = (
            lerp(TOP_COLOR[0], BOTTOM_COLOR[0], eased),
            lerp(TOP_COLOR[1], BOTTOM_COLOR[1], eased),
            lerp(TOP_COLOR[2], BOTTOM_COLOR[2], eased),
            255,
        )
        for x in range(size):
            # 左上角柔光
            glow_x = max(0.0, 1 - (x - margin) / (inner * 0.8))
            glow_y = max(0.0, 1 - (y - margin) / (inner * 0.8))
            glow = min(0.18, glow_x * glow_y * 0.22)
            pixels[x, y] = (
                min(255, round(base[0] + 255 * glow)),
                min(255, round(base[1] + 255 * glow)),
                min(255, round(base[2] + 255 * glow)),
                255,
            )
    return image


def draw_round_line(
    draw: ImageDraw.ImageDraw,
    start: tuple[float, float],
    end: tuple[float, float],
    width: int,
    fill: tuple[int, int, int, int],
) -> None:
    draw.line((start, end), fill=fill, width=width)
    radius = width / 2
    for x, y in (start, end):
        draw.ellipse((x - radius, y - radius, x + radius, y + radius), fill=fill)


def make_icon() -> Image.Image:
    icon = gradient(SIZE)
    mask = rounded_mask(SIZE, radius=int(SIZE * 0.225))
    icon.putalpha(mask)

    # 内部细边缘高光
    overlay = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    odraw = ImageDraw.Draw(overlay)
    margin = int(SIZE * 0.055)
    odraw.rounded_rectangle(
        (margin + 3, margin + 3, SIZE - margin - 3, SIZE - margin - 3),
        radius=int(SIZE * 0.218),
        outline=(255, 255, 255, 30),
        width=4,
    )
    icon = Image.alpha_composite(icon, overlay)

    # 哈希符号 #：两条斜竖线 + 两条横线
    draw = ImageDraw.Draw(icon)
    stroke = int(SIZE * 0.052)
    left_x = SIZE * 0.405
    right_x = SIZE * 0.595
    skew = SIZE * 0.045
    top = SIZE * 0.285
    bottom = SIZE * 0.715

    draw_round_line(
        draw, (left_x + skew, top), (left_x - skew, bottom), stroke, WHITE
    )
    draw_round_line(
        draw, (right_x + skew, top), (right_x - skew, bottom), stroke, WHITE
    )
    draw_round_line(
        draw,
        (SIZE * 0.285, SIZE * 0.425),
        (SIZE * 0.715, SIZE * 0.425),
        stroke,
        WHITE,
    )
    draw_round_line(
        draw,
        (SIZE * 0.285, SIZE * 0.575),
        (SIZE * 0.715, SIZE * 0.575),
        stroke,
        WHITE,
    )

    # 轻微投影，提升小尺寸辨识度
    shadow = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    sdraw = ImageDraw.Draw(shadow)
    sdraw.rounded_rectangle(
        (margin + 8, margin + 16, SIZE - margin + 8, SIZE - margin + 16),
        radius=int(SIZE * 0.225),
        fill=(0, 40, 25, 60),
    )
    shadow = shadow.filter(ImageFilter.GaussianBlur(SIZE * 0.018))
    canvas = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    canvas.alpha_composite(shadow)
    canvas.alpha_composite(icon)
    return canvas


def main() -> None:
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    master = make_icon()

    for name, size in (
        ("32x32.png", 32),
        ("128x128.png", 128),
        ("128x128@2x.png", 256),
        ("icon.png", 512),
    ):
        master.resize((size, size), Image.Resampling.LANCZOS).save(
            OUT_DIR / name, "PNG"
        )

    ico_sizes = [(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]
    master.save(OUT_DIR / "icon.ico", format="ICO", sizes=ico_sizes)
    print(f"icons generated in {OUT_DIR}")


if __name__ == "__main__":
    main()
