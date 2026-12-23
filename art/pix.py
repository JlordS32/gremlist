import math
import random

from PIL import Image

CLEAR = (0, 0, 0, 0)


def rgb(value, alpha=255):
    value = value.lstrip("#")
    return (int(value[0:2], 16), int(value[2:4], 16), int(value[4:6], 16), alpha)


def new(w, h, fill=None):
    return Image.new("RGBA", (w, h), rgb(fill) if isinstance(fill, str) else (fill or CLEAR))


def colour(c):
    return rgb(c) if isinstance(c, str) else c


def put(img, x, y, c):
    if 0 <= x < img.width and 0 <= y < img.height:
        img.putpixel((x, y), colour(c))


def rect(img, x, y, w, h, c):
    for j in range(y, y + h):
        for i in range(x, x + w):
            put(img, i, j, c)


def wrap_put(img, x, y, c):
    put(img, x % img.width, y % img.height, c)


def sprite(rows, palette):
    rows = rows.split() if isinstance(rows, str) else rows
    width = max(len(r) for r in rows)
    img = new(width, len(rows))
    for y, row in enumerate(rows):
        for x, ch in enumerate(row):
            if ch != ".":
                put(img, x, y, palette[ch])
    return img


def stamp(img, rows, palette, x, y):
    img.alpha_composite(sprite(rows, palette), (x, y))


def paste(img, other, x, y):
    layer = new(img.width, img.height)
    layer.paste(other, (x, y))
    img.alpha_composite(layer)


def outline(img, c, corners=False):
    out = img.copy()
    steps = [(1, 0), (-1, 0), (0, 1), (0, -1)]
    if corners:
        steps += [(1, 1), (-1, -1), (1, -1), (-1, 1)]
    for y in range(img.height):
        for x in range(img.width):
            if img.getpixel((x, y))[3]:
                continue
            for dx, dy in steps:
                i, j = x + dx, y + dy
                if 0 <= i < img.width and 0 <= j < img.height and img.getpixel((i, j))[3] > 120:
                    put(out, x, y, c)
                    break
    return out


def strip(frames):
    w, h = frames[0].size
    img = new(w * len(frames), h)
    for i, frame in enumerate(frames):
        img.paste(frame, (i * w, 0))
    return img


def actor(size, body, legs, palette, line, dx=0, dy=0, legs_at=None):
    w, h = size
    layer = new(w, h)
    top = sprite(body, palette)
    x = (w - top.width) // 2 + dx
    feet = sprite(legs, palette) if legs else None
    foot_h = feet.height if feet else 0
    if feet:
        layer.alpha_composite(feet, ((w - feet.width) // 2, h - 1 - foot_h))
    y = h - 1 - foot_h - top.height + dy if legs_at is None else legs_at + dy
    paste(layer, top, x, y)
    return outline(layer, line)


class Shape:
    def __init__(self, w, h, inside):
        self.w, self.h = w, h
        self.cells = {(x, y) for y in range(h) for x in range(w) if inside(x, y)}

    def depth(self, x, y, limit=8):
        if (x, y) not in self.cells:
            return -1
        for d in range(limit):
            for dx, dy in ((d + 1, 0), (-d - 1, 0), (0, d + 1), (0, -d - 1)):
                if (x + dx, y + dy) not in self.cells:
                    return d
        return limit

    def paint(self, img, shade):
        for x, y in self.cells:
            c = shade(x, y, self.depth(x, y))
            if c is not None:
                put(img, x, y, c)


def rounded(x, y, x0, y0, x1, y1, r):
    if not (x0 <= x <= x1 and y0 <= y <= y1):
        return False
    cx = min(max(x, x0 + r), x1 - r)
    cy = min(max(y, y0 + r), y1 - r)
    return (x - cx) ** 2 + (y - cy) ** 2 <= r * r + r * 0.6


def disc(img, cx, cy, r, c):
    for y in range(int(cy - r) - 1, int(cy + r) + 2):
        for x in range(int(cx - r) - 1, int(cx + r) + 2):
            if (x - cx) ** 2 + (y - cy) ** 2 <= r * r + r * 0.4:
                put(img, x, y, c)


def scatter(img, seed, count, c, shape=((0, 0),)):
    rng = random.Random(seed)
    for _ in range(count):
        x, y = rng.randrange(img.width), rng.randrange(img.height)
        for dx, dy in shape:
            wrap_put(img, x + dx, y + dy, c)


def ridge(img, base, amp, waves, c, top_c=None, phase=0.0):
    for x in range(img.width):
        t = 2 * math.pi * x / img.width
        y = int(round(base + amp * math.sin(t * waves + phase) + amp * 0.4 * math.sin(t * (waves * 2 + 1) + phase * 2)))
        rect(img, x, y, 1, img.height - y, c)
        if top_c:
            put(img, x, y, top_c)
