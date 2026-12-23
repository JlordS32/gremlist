import math

import pix
from looks import common

THEME = common.theme(
    "Elder Duck",
    "jersey",
    ([20, 35, 20, 18], [9, 17, 9, 12], [9, 35, 9, 18], 12, 8),
    (2, True, 5),
    ("swim", 6),
    ("#1a1230", "#f6f0c0", "#a99cd0", "#ffd23f", "#2a1406", "#0a0618", "#f6f0c0", "#24143c", "#f6f0c0"),
    ("Name the unnameable", "What must be offered?", "The void quacks softly.", "Consumed", ["QUACK.", "It is pleased", "It saw that", "Squeak of doom"], "It awakens", "It slumbers"),
)
THEME["unlock"] = 100

W, H = 56, 69
LINE = "#05020c"
DUCK = {"o": LINE, "y": "#ffd23f", "h": "#fff3a0", "d": "#c8901a", "a": "#ff8a1f", "r": "#d0461a", "w": "#ffffff", "k": "#10041c", "p": "#8a3ac8", "v": "#5a2090", "g": "#8affc0"}


def eyeball(img, x, y, r, open_, look=0):
    pix.disc(img, x, y, r + 1, LINE)
    if open_ <= 0:
        pix.disc(img, x, y, r, "#c8901a")
        pix.rect(img, x - r, y, 2 * r + 1, 1, LINE)
        return
    pix.disc(img, x, y, r, "#ffffff" if r < 3 else "#e8ffd8")
    iris = max(1, r - 2)
    pix.disc(img, x + look, y, iris, "#e8289a")
    pix.rect(img, x + look, y - iris, 1, 2 * iris + 1, LINE)
    pix.put(img, x - 1 + look, y - 1, "#ffffff")
    if open_ == 1:
        pix.rect(img, x - r, y - r, 2 * r + 1, r, "#c8901a")
        pix.rect(img, x - r, y, 2 * r + 1, 1, LINE)


def tentacle(img, x, y, length, f, phase, thick=2):
    path = []
    for k in range(length):
        sway = math.sin(2 * math.pi * (f / 12) + k * 0.55 + phase) * min(2.2, k * 0.3)
        path.append((round(x + sway), y + k, max(1, round(thick * (1 - k / length) + 0.6))))
    for px_, py, w in path:
        pix.rect(img, px_ - w // 2 - 1, py, w + 2, 2, LINE)
    for k, (px_, py, w) in enumerate(path):
        pix.rect(img, px_ - w // 2, py, w, 1, "#8a3ac8" if k % 3 else "#b060e8")
        if k % 3 == 0:
            pix.put(img, px_, py, "#8affc0")


def frame(f):
    img = pix.new(W, H)
    low = H - 18
    pix.rect(img, 1, 28, W - 2, low - 22, LINE)
    pix.rect(img, 2, 28, W - 4, low - 23, "#5a2090")
    pix.rect(img, 5, 31, W - 10, low - 28, "#1a1230")
    for y in range(31, low + 4):
        if y % 8 == (f // 3) % 8:
            pix.rect(img, 2, y, 2, 2, "#8affc0")
        if y % 8 == (4 - f // 3) % 8:
            pix.rect(img, W - 4, y, 2, 2, "#8affc0")

    head = pix.Shape(W, H, lambda x, y: pix.rounded(x, y, 0, 8, W - 1, 40, 12) and y <= 30)
    head.paint(img, lambda x, y, d: LINE if d == 0 else "#fff3a0" if d == 1 and y < 14 else "#c8901a" if y > 26 else "#ffd23f")
    for x in range(1, W - 1):
        drip = (1, 2, 3, 2, 1, 0, 0, 0)[x % 8]
        pix.rect(img, x, 30, 1, drip, "#c8901a")
        pix.put(img, x, 30 + drip, LINE)
    for x, flip in ((3, 1), (W - 15, -1)):
        wide = pix.new(14, 14)
        state = 2
        if f == 9:
            state = 1
        if f == 10:
            state = 0
        look = (0, 0, 0, 1, 1, 1, 0, 0, -1, 0, 0, 0)[f]
        eyeball(wide, 6, 7, 5, state, look)
        for k in range(12):
            y = 1 + (k // 3 if flip > 0 else (11 - k) // 3)
            pix.rect(wide, k, y, 1, 2, LINE)
        img.alpha_composite(wide, (x, 3))
    for i, (x, y, r) in enumerate(((19, 4, 3), (W - 20, 5, 2), (10, 1, 1), (W - 8, 1, 1))):
        age = (f + i * 3) % 12
        eyeball(img, x, y + 1, r, 0 if age < 2 else 1 if age in (2, 11) else 2)
    crest = ["..y.y..", ".yhyhy.", "..yyy.."]
    pix.stamp(img, crest, DUCK, 25, 6)
    pix.rect(img, 0, low + 3, W, 8, LINE)
    for x in range(1, W - 1):
        top = low + 3 + (1, 0, 0, 1, 2, 3, 3, 2)[(x + f // 3 * 2) % 8]
        pix.rect(img, x, top, 1, low + 10 - top, "#5a2090")
        pix.put(img, x, top, "#b060e8")
    for x in range(4, W - 2, 8):
        tentacle(img, x, low + 9, 7 if (x // 8) % 2 == 0 else 5, f, x * 0.7, 3)
    eyeball(img, 8, low + 7, 2, 0 if f in (4, 5) else 2)
    bill = common.prop()
    open_ = (0, 0, 0, 0, 1, 2, 3, 3, 2, 1, 0, 0)[f]
    pix.rect(bill, 2, 2, 12, 3, "#ff8a1f")
    pix.rect(bill, 3, 1, 10, 1, "#ffb04a")
    pix.put(bill, 5, 3, "#d0461a")
    pix.put(bill, 10, 3, "#d0461a")
    if open_:
        pix.rect(bill, 3, 5, 10, open_, "#3a0420")
    pix.rect(bill, 3, 5 + open_, 10, 2, "#d0461a")
    img.alpha_composite(pix.outline(bill, LINE).crop((0, 0, 16, 13)), (W - 17, low + 2))
    return img


BODY = [
    "........ooo.....",
    ".......oyyyo....",
    "......oywyyyo...",
    "......oywkyyoaao",
    "......oyyyyyaaao",
    ".o.....oyyyorro.",
    "oyo..oooyyyo....",
    "oyyooyyyyyyyo...",
    "oyyyyyhhhyyyyo..",
    "oyyyydddddyyyo..",
    ".odyyyyyyyydo...",
    "..oddddddddo....",
]


def critter():
    frames = {"idle": [], "walk": [], "cheer": []}
    plan = [("idle", 0, 0), ("idle", 0, 3), ("idle", 1, 6), ("walk", 0, 0), ("walk", -1, 3), ("walk", 0, 6), ("walk", -1, 9), ("cheer", 0, 0), ("cheer", 1, 6)]
    for key, dy, f in plan:
        img = pix.new(20, 22)
        for k, x in enumerate((5, 8, 11)):
            tentacle(img, x, 14 + dy, 6, f, k * 2, 1.6)
        body = pix.new(20, 22)
        pix.stamp(body, BODY, DUCK, 2, 3 + dy)
        eyeball(body, 12, 3 + dy, 1, 2 if f != 6 or key == "cheer" else 0)
        img.alpha_composite(body)
        if key == "cheer":
            eyeball(img, 3, 4 + f // 3, 2, 2)
            eyeball(img, 16, 3, 1, 2)
            common.twinkle(img, [(17, 17 - f), (2, 12)], "#8affc0")
        frames[key].append(pix.outline(img, "#f6f0c0") if key == "cheer" else img)
    return frames


def tick():
    box = pix.new(11, 11)
    pix.stamp(box, ["...ooooo...", "..o.....o..", ".o.......o.", "o.........o", "o.........o", "o.........o", "o.........o", "o.........o", ".o.......o.", "..o.....o..", "...ooooo..."], {"o": "#a99cd0"}, 0, 0)
    frames = [box.copy()]
    for state in (0, 1, 2):
        img = box.copy()
        eyeball(img, 5, 5, 3, state)
        frames.append(img)
    img = box.copy()
    pix.stamp(img, ["...yyy...", "..yyyyy..", "..ywkyaaa", "..yyyyaa.", "y..yyy...", "yyyyyyyy.", "yyhhhyyy.", ".yyyyyy.."], DUCK, 1, 2)
    frames.append(img)
    return frames


def burst():
    return common.sprites([[".ooo.", "owwwo", "owpko", "owwwo", ".ooo."], [".yy..", "ywyaa", ".yy..", "yyyy.", ".yy.."], ["g...g", ".g.g.", "..w..", ".g.g.", "g...g"]], DUCK)


def drift():
    g = {"y": "#b8901a", "a": "#c8641a", "p": "#6a3aa8", "g": "#3a8a6a", "w": "#a99cd0"}
    return common.sprites([[".yy..", "yyyaa", "yy...", "yyyy.", ".yy.."], [".www.", "wgpgw", ".www.", ".....", "....."], ["..p..", ".p...", ".pp..", "..p..", ".p..."]], g)


def sky():
    img = pix.new(64, 64, "#0a0618")
    pix.scatter(img, 61, 24, "#2a1c4a")
    pix.scatter(img, 62, 6, "#a99cd0")
    pix.scatter(img, 63, 3, "#8affc0")
    pix.scatter(img, 64, 1, "#e8289a", ((0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)))
    return img


def horizon():
    img = pix.new(192, 64)
    pix.disc(img, 96, 34, 22, "#7a5a18")
    pix.disc(img, 96, 34, 20, "#b8901a")
    for x, y, r in ((87, 28, 4), (106, 28, 4), (96, 17, 3)):
        eyeball(img, x, y, r, 2)
    pix.rect(img, 88, 38, 17, 4, "#c8641a")
    pix.rect(img, 90, 42, 13, 2, "#8a3a10")
    pix.rect(img, 0, 46, 192, 18, "#1c1040")
    for x in range(192):
        y = 46 + round(1.5 * math.sin(x * 2 * math.pi / 24))
        pix.rect(img, x, y, 1, 3, "#3a2470")
        pix.put(img, x, y, "#8a6ad0")
        if x % 24 < 8:
            pix.put(img, x, 55, "#4a3088")
    for i, x in enumerate((18, 44, 66, 126, 150, 176)):
        tentacle(img, x, 30 + i % 3 * 4, 20 - i % 3 * 4, i * 2, i, 3)
    pix.stamp(img, ["..w..", ".ww..", "bbbbb", ".bbb."], {"w": "#e8ecff", "b": "#8a5226"}, 30, 50)
    return img


def small_duck(img, x, y, third=False, rim="#f6f0c0"):
    c = pix.new(32, 32)
    pix.stamp(c, BODY, DUCK, x, y)
    if third:
        eyeball(c, x + 10, y, 1, 2)
    img.alpha_composite(common.edged(c, LINE, rim))


def water(img, i, level=25):
    pix.rect(img, 1, level, 30, 31 - level, "#3a2470")
    for x in range(1, 31):
        pix.put(img, x, level + (1 if (x + i * 2) % 8 < 4 else 0), "#8a6ad0")


def timer():
    frames = []
    for i in range(11):
        img = common.prop()
        if i == 0:
            small_duck(img, 8, 13)
        elif i == 1:
            small_duck(img, 8, 13)
            pix.stamp(img, ["ww", ".w", "w.", ".w"], {"w": "#8affc0"}, 24, 6)
        elif i == 2:
            small_duck(img, 8, 13, True)
        elif i == 3:
            small_duck(img, 8, 12, True)
            eyeball(img, 7, 10, 2, 2)
        elif i == 4:
            small_duck(img, 8, 11, True)
            eyeball(img, 6, 10, 2, 2)
            eyeball(img, 26, 7, 2, 2)
            eyeball(img, 17, 4, 1, 2)
        elif i < 8:
            for k, x in enumerate((5, 27, 9, 23)[: (i - 4) * 2]):
                length = 8 + (i - 4) * 3
                t = common.prop()
                tentacle(t, x, 26 - length, length, i * 3, k * 2, 3)
                img.alpha_composite(t)
            small_duck(img, 8, 12 - (i - 4), True, "#8affc0" if i == 7 else "#f6f0c0")
        else:
            r = (8, 11, 13)[i - 8]
            big = common.prop()
            pix.disc(big, 16, 16, r, "#ffd23f")
            pix.disc(big, 16 - r // 3, 16 - r // 3, r // 4, "#fff3a0")
            pix.rect(big, 16 - r // 2, 18, r + 1, 3 + i - 8, "#ff8a1f")
            pix.rect(big, 16 - r // 2 + 1, 21 + i - 8, r - 1, 2, "#d0461a")
            img.alpha_composite(common.edged(big, LINE, "#8affc0" if i % 2 else "#e8289a"))
            eyeball(img, 16 - r // 2, 13, 1 + (i - 8), 2)
            eyeball(img, 16 + r // 2, 13, 1 + (i - 8), 2)
            if i >= 9:
                eyeball(img, 16, 16 - r + 3, i - 8, 2)
            if i == 10:
                for x, y in ((3, 4), (29, 4), (3, 27), (29, 27)):
                    eyeball(img, x, y, 1, 2)
        water(img, i, 25 if i < 8 else 27)
        if i >= 5:
            for x, y in ((3, 3), (28, 2), (29, 18), (2, 16))[: i - 4]:
                if i < 10:
                    common.twinkle(img, [(x, y)], "#e8289a")
        frames.append(img)
    img = common.prop()
    small_duck(img, 8, 13)
    water(img, 3)
    pix.stamp(img, ["ggg", "..g", ".g.", "...", ".g."], {"g": "#8affc0"}, 25, 3)
    common.twinkle(img, [(15, 5), (27, 19), (4, 18)], "#ffd23f")
    frames.append(img)
    return frames
