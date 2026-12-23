import math
import random

import pix

LINE = "#10140e"


def wrapped_outline(img, c):
    wide = pix.new(img.width * 3, img.height)
    for i in range(3):
        wide.paste(img, (i * img.width, 0))
    return pix.outline(wide, c).crop((img.width, 0, img.width * 2, img.height))


def moss():
    img = pix.new(32, 12)
    depth = [6, 7, 5, 4, 6, 8, 7, 4, 3, 4, 5, 7, 6, 4, 3, 5, 6, 5, 3, 3, 4, 6, 8, 9, 6, 4, 3, 4, 5, 4, 4, 5]
    rng = random.Random(7)
    for x, d in enumerate(depth):
        for y in range(d):
            c = "#3f8f36" if y < 2 else "#57b243" if y < d - 2 else "#2f6e2c"
            if rng.random() < 0.18:
                c = "#8fd655" if y < d - 2 else "#3f8f36"
            pix.put(img, x, y, c)
    for x, y in ((5, 8), (5, 9), (23, 9), (13, 7)):
        pix.put(img, x, y, "#3f8f36")
    img = wrapped_outline(img, LINE)
    for x in range(32):
        pix.put(img, x, 0, "#2f6e2c")
    cap = [".ooo.", "orwro", "orrwo", "ooooo", ".oso.", ".ooo."]
    pix.stamp(img, cap, {"o": LINE, "r": "#e8414f", "w": "#ffffff", "s": "#fff1d0"}, 13, 5)
    flower = [".p.", "pyp", ".p."]
    for x, y, c in ((2, 2, "#ff9ac0"), (20, 1, "#fff6c2"), (28, 3, "#c9a8ff")):
        pix.stamp(img, flower, {"p": c, "y": "#ffb01f"}, x, y)
    return img


def web():
    img = pix.new(24, 24)
    silk = "#eef2ff"
    corner = (23, 0)

    def line(a, b):
        steps = max(abs(b[0] - a[0]), abs(b[1] - a[1]), 1)
        for i in range(steps + 1):
            pix.put(img, round(a[0] + (b[0] - a[0]) * i / steps), round(a[1] + (b[1] - a[1]) * i / steps), silk)

    angles = [0, 22, 45, 68, 90]

    def point(deg, r):
        t = math.radians(deg)
        return (round(corner[0] - r * math.cos(t)), round(corner[1] + r * math.sin(t)))

    for a in (0, 30, 60, 90):
        line(corner, point(a, 22))
    for r in (10, 19):
        for a, b in ((0, 30), (30, 60), (60, 90)):
            mid = point((a + b) / 2, r - 3)
            line(point(a, r), mid)
            line(mid, point(b, r))
    line((7, 9), (7, 15))
    shaded = pix.new(24, 24)
    for y in range(24):
        for x in range(24):
            if img.getpixel((x, y))[3]:
                pix.put(shaded, x - 1, y + 1, "#3a3e58")
    shaded.alpha_composite(img)
    spider = [
        "o..........o",
        ".o..oooo..o.",
        "..ookkkkoo..",
        "oookwkkwkooo",
        "..okkkkkko..",
        ".o.okkkko.o.",
        "o...oooo...o",
    ]
    body = pix.new(24, 24)
    pix.stamp(body, spider, {"o": "#17121f", "k": "#17121f", "w": "#ff4a5a"}, 1, 15)
    shaded.alpha_composite(pix.outline(body, "#c9cede"))
    return shaded


def teeth():
    frames = []
    for gape in (0, 1, 2, 1):
        img = pix.new(32, 14)
        for x0, tall, wide in ((0, 8, 7), (7, 5, 5), (12, 9, 7), (19, 5, 5), (24, 7, 8)):
            h = tall - 2 + gape
            for k in range(h):
                half = (wide - 1) / 2 * (k + 1) / h
                mid = x0 + (wide - 1) / 2
                for x in range(math.ceil(mid - half - 0.01), int(mid + half + 0.01) + 1):
                    pix.put(img, x, 11 - h + k, "#fff8e0" if x <= mid else "#d9caa0")
        img = wrapped_outline(img, LINE)
        for x in range(32):
            top = 10 + (0 if x % 8 in (2, 3, 4, 5) else 1) - (1 if x % 16 == 3 else 0)
            pix.put(img, x, top - 1, LINE)
            for y in range(top, 14):
                pix.put(img, x, y, "#ff7a94" if y == top else "#c8324f" if y < 13 else "#7a1630")
        frames.append(img)
    return frames


def eyes():
    pal = {"o": LINE, "w": "#fff8e0", "y": "#ffd23f", "k": "#140a0a", "r": "#e8414f", "l": "#8a2a3a"}
    opened = ["oo.........", "orroo......", ".oorrroo...", ".owwwwrrro.", ".owwyyywwo.", ".owwykywwo.", "..owyyywo..", "...ooooo..."]
    aside = opened[:4] + [".oyyywwwwo.", ".oykywwwwo.", "..yyywwwo.."] + opened[7:]
    half = ["oo.........", "orroo......", ".oorrroo...", ".orrrrrrro.", ".olllllllo.", ".owwykywwo.", "..owyyywo..", "...ooooo..."]
    shut = ["...........", "oo.........", ".oo........", "..orroo....", "...oorrroo.", ".oooooooooo", "..k..k..k..", "..........."]
    frames = []
    for rows in (opened, aside, half, shut):
        img = pix.new(24, 10)
        left = pix.sprite(rows, pal)
        mirror = rows if rows is not aside else [r[::-1] for r in aside]
        right = pix.sprite(mirror, pal).transpose(0)
        img.alpha_composite(left, (0, 1))
        img.alpha_composite(right, (13, 1))
        frames.append(img)
    return frames


def build(root):
    out = root / "feral"
    out.mkdir(parents=True, exist_ok=True)
    moss().save(out / "moss.png")
    web().save(out / "web.png")
    pix.strip(teeth()).save(out / "teeth.png")
    pix.strip(eyes()).save(out / "eyes.png")
