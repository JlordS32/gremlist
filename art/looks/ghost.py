import pix
from looks import common

THEME = common.theme(
    "Ghost",
    "jersey",
    ([20, 29, 20, 15], [7, 15, 7, 12], [8, 30, 8, 13], 8, 6),
    (1, True, 5),
    ("rise", 6),
    ("#e8ebff", "#23203a", "#716e98", "#7a4dff", "#3a2f6b", "#141230", "#e8ecff", "#252150", "#e8ecff"),
    ("Name this haunting", "What still haunts you?", "Nothing here. Suspicious.", "At peace", ["Boo-tiful", "Exorcised", "Rest in peace"], "Haunting hour", "Back to the crypt"),
)

W, H = 56, 52
TAIL = [6, 5, 3, 1, 0, 1, 3, 5]


def hem(x, f):
    return H - 2 - TAIL[(x - 20 - f) % 8]


def frame(f):
    img = pix.new(W, H)

    def inside(x, y):
        if pix.rounded(x, y, 2, 1, W - 3, H + 30, 19) and y <= hem(x, f):
            return True
        nub = 1 if f in (2, 3, 4) else 0
        return pix.rounded(x, y, 0, 37 + nub, 5, 43 + nub, 2) or pix.rounded(x, y, W - 6, 37 - nub, W - 1, 43 - nub, 2)

    shape = pix.Shape(W, H, inside)

    def shade(x, y, d):
        if d == 0:
            return pix.rgb("#6f68b4", 225)
        if d == 1:
            return pix.rgb("#ffffff" if x < W // 3 and y < 30 else "#b9bcf2", 215)
        if x > W - 8:
            return pix.rgb("#c9ccf6", 232)
        if d == 2:
            return pix.rgb("#dadefc", 232)
        return pix.rgb("#e8ebff", 244)

    shape.paint(img, shade)
    for x, y in list(shape.cells):
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            i, j = x + dx, y + dy
            if 0 <= i < W and 0 <= j < H and (i, j) not in shape.cells:
                pix.put(img, i, j, pix.rgb("#9aa0ff", 70))
    for x in range(9, W - 9):
        if (x - 20) % 4 < 2:
            pix.put(img, x, 28, "#b4b4e6")
    face = {"k": "#1d1838", "w": "#ffffff", "p": "#ff9fc0"}
    eye = [".kkk.", "kkwwk", "kkwwk", "kkkkk", "kkkkk", "kkkkk", ".kkk."]
    if f == 6:
        eye = [".....", ".....", ".....", "k...k", "kkkkk", ".....", "....."]
    for x in (11, W - 16):
        pix.stamp(img, eye, face, x, 6)
    for x in (6, W - 10):
        pix.stamp(img, ["pppp", ".pp."], face, x, 12)
    return img


BODY = [
    ".....hhhh.....",
    "...hhwwwwww...",
    "..hwwwwwwwww..",
    "..hwwwwwwwwws.",
    ".hwwwkkwwwkks.",
    ".hwwwkkwwwkks.",
    ".hwwpwwwwwwps.",
    "awwwwwwkkwwwsa",
    "aawwwwwkkwwsaa",
    "..wwwwwwwwwss.",
    "..wwwwwwwwwss.",
    "..wwwwwwwwsss.",
]


def critter():
    pal = {"h": "#ffffff", "w": "#dfe3ff", "s": "#aeb2ea", "k": "#231d45", "p": "#ff9fc0", "a": "#cfd3fb"}
    feet_a = BODY + ["..ww..www..ss.", "..s....s....s."]
    feet_b = BODY + ["...www..wwss..", "....s....ss..."]
    blink = feet_a[:4] + [".hwwwwwwwwwws.", ".hwwwkkwwwkks."] + feet_a[6:]
    lean = [r[1:] + "." if i < 6 else r for i, r in enumerate(feet_b)]
    boo = [
        "a....hhhh....a",
        "aa.hhwwwwww.aa",
        ".ahwwwwwwwwwa.",
        "..hwwwwwwwwws.",
        ".hwwkwwwwwkws.",
        ".hwwwkwwwkwws.",
        ".hwwkwwwwwkps.",
        ".wwwwwkkkwwws.",
        ".wwwwwkppkwss.",
        "..wwwwwkkwwss.",
        "..wwwwwwwwwss.",
        "..wwwwwwwwsss.",
        "..ww..www..ss.",
        "..s....s....s.",
    ]
    body = {"a": feet_a, "b": feet_b, "blink": blink, "lean": lean, "boo": boo}
    return common.walker(
        (18, 20), body, {}, pal, "#4a4492",
        [("a", None, 0, -1), ("b", None, 0, -1), ("a", None, 0, -1), ("blink", None, 0, -1)],
        [("a", None, 1, -1), ("lean", None, 1, -2), ("a", None, 1, -1), ("b", None, 1, -1)],
        [("boo", None, 0, -1), ("boo", None, 0, -4)],
    )


def tick():
    box = pix.new(11, 11)
    pix.stamp(box, [
        "...ooooo...",
        "..o.....o..",
        ".o.......o.",
        ".o.......o.",
        ".o.......o.",
        ".o.......o.",
        ".o.......o.",
        ".o.......o.",
        ".o.......o.",
        ".ooooooooo.",
        "...........",
    ], {"o": "#4f4894"}, 0, 0)
    stone = [
        "..ooooo..",
        ".ollllso.",
        "olllllsso",
        "olllllwso",
        "ollllwwso",
        "owllwwsso",
        "owwwwlsso",
        "olwwlllso",
        "ggooooogg",
    ]
    pal = {"o": "#3a2f6b", "l": "#a98cff", "s": "#7a4dff", "w": "#ffffff", "g": "#57b78a"}
    full = pix.sprite(stone, pal)
    frames = [box.copy()]
    for rise in (3, 6):
        img = box.copy()
        img.alpha_composite(full.crop((0, 0, 9, rise)), (1, 10 - rise))
        pix.put(img, 0, 8, "#4f4894")
        pix.put(img, 10, 7, "#4f4894")
        frames.append(img)
    for lift in (1, 0):
        img = box.copy()
        img.alpha_composite(full, (1, 1 - lift))
        if lift:
            for x, y in ((0, 1), (10, 2), (0, 7), (10, 8)):
                pix.put(img, x, y, "#7a4dff")
        frames.append(img)
    return frames


def burst():
    g = {"w": "#ffffff", "o": "#7a4dff", "k": "#2a2350", "t": "#8ff0d0"}
    return common.sprites([[".ooo.", "owwwo", "okwko", "owwwo", "o.o.o"], ["..t..", "..t..", "ttwtt", "..t..", "..t.."], ["o...o", ".....", "..o..", ".....", "o...o"]], g)


def drift():
    g = {"w": "#8079c8", "k": "#f4f5ff", "t": "#3fa690"}
    soul = [".www.", "wkwkw", "wwwww", "w.w.w", "....."]
    soul_b = [".www.", "wkwkw", "wwwww", ".w.w.", "....."]
    wisp = ["..t..", ".tt..", ".ttt.", ".ttt.", "..t.."]
    return common.sprites([soul, soul_b, wisp], g)


def sky():
    img = pix.new(64, 64, "#141230")
    pix.scatter(img, 4, 22, "#3b376b")
    pix.scatter(img, 9, 6, "#9c98d8")
    pix.scatter(img, 11, 2, "#6d69ab", ((0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)))
    return img


def horizon():
    img = pix.new(160, 56)
    pix.disc(img, 84, 17, 12, "#e9e6c8")
    pix.disc(img, 80, 13, 3, "#cfccae")
    pix.disc(img, 88, 21, 2, "#cfccae")
    pix.disc(img, 89, 11, 1, "#cfccae")
    pix.ridge(img, 38, 4, 2, "#211d45", "#35306a")
    tree = [
        "b.....b....b..",
        ".b....b...b...",
        "..bb..b..b....",
        "....b.bbb...bb",
        "..b..bbb..bb..",
        "...bbbbbbb....",
        "......bbb.....",
        "......bbb.....",
        "......bbb.....",
        "......bbb.....",
        "......bbb.....",
        "......bbb.....",
        ".....bbbbb....",
        "....bbbbbbb...",
    ]
    pix.stamp(img, tree, {"b": "#0a0918"}, 16, 26)
    stone = ["..lllll..", ".lmmmmms.", "lmmmmmmms", "lmmkkkmms", "lmmmkmmms", "lmmmkmmms", "lmmmmmmms", "lmmmmmmms", "lmmmmmmms"]
    cross = ["...lm...", "...ms...", "llmmmmms", "mmmmmsss", "...ms...", "...ms...", "...ms...", "...ms...", "..mmss.."]
    pal = {"l": "#9a97c4", "m": "#6b6896", "s": "#484573", "k": "#2c2950"}
    for x, y, art in ((40, 39, stone), (58, 42, cross), (84, 38, stone), (112, 41, cross), (140, 40, stone), (2, 43, cross)):
        pix.stamp(img, art, pal, x, y)
    pix.ridge(img, 49, 2, 3, "#0e0c22", "#2b2756", 0.8)
    for x in (30, 74, 100, 150):
        pix.stamp(img, ["g.g.g", "ggggg"], {"g": "#2b2756"}, x, 47)
    return img


def timer():
    line = "#3a2f6b"
    frames = []
    heights = [20, 18, 15, 13, 10, 8, 6, 4]
    for i, height in enumerate(heights):
        img = common.prop()
        top = 28 - height
        dish = common.prop()
        pix.rect(dish, 6, 28, 20, 2, "#8f7ad8")
        pix.rect(dish, 9, 30, 14, 1, "#5f4ca8")
        pix.rect(dish, 26, 25, 3, 2, "#8f7ad8")
        pix.rect(dish, 28, 26, 2, 3, "#8f7ad8")
        pool = 2 + i
        pix.rect(dish, 16 - min(9, pool), 27, 2 * min(9, pool), 1, "#c9b8ff")
        pix.rect(dish, 11, top, 10, height, "#a98cff")
        pix.rect(dish, 11, top, 3, height, "#c9b8ff")
        pix.rect(dish, 19, top, 2, height, "#7a5ad8")
        pix.rect(dish, 11, top, 10, 1, "#e4dcff")
        for x, length in ((10, 2 + i), (15, i), (21, 1 + i * 2 // 2)):
            length = min(length, height - 1)
            if length > 0:
                pix.rect(dish, x, top + 1, 1 + (x == 10), length, "#c9b8ff")
        img.alpha_composite(common.edged(dish, line))
        flame = common.prop()
        sway = (0, 1, 0, -1)[i % 4]
        tall = 8 if i < 6 else 5
        for k in range(tall):
            half = [0, 0, 1, 1, 2, 2, 2, 1][k + 8 - tall]
            x = 16 + (sway if k < 2 else 0)
            pix.rect(flame, x - half, top - 2 - tall + k, 2 * half + 1, 1, "#ff9a2a")
        pix.rect(flame, 15, top - 5, 3, 3, "#ffe14a")
        pix.put(flame, 16, top - 3, "#ffffff")
        img.alpha_composite(common.edged(flame, "#a8421a"))
        pix.rect(img, 16, top - 2, 1, 2, "#1d1838")
        frames.append(img)
    img = common.prop()
    base = common.prop()
    pix.rect(base, 6, 28, 20, 2, "#8f7ad8")
    pix.rect(base, 9, 30, 14, 1, "#5f4ca8")
    pix.rect(base, 7, 26, 18, 2, "#c9b8ff")
    pix.rect(base, 11, 24, 10, 3, "#a98cff")
    pix.rect(base, 16, 22, 1, 2, "#1d1838")
    img.alpha_composite(common.edged(base, line))
    soul = common.prop()
    pix.stamp(soul, [
        "......wwwwww......",
        "....wwwwwwwwww....",
        "w..wwwwwwwwwwww..w",
        "ww.wwkwwwwwwkww.ww",
        ".wwwkwkwwwwkwkwww.",
        "..wwwwwwwwwwwwww..",
        "...wpwwkkkkwwpw...",
        "...wwwwwkkwwwww...",
        "....wwwwwwwwww....",
        ".....wwwwwwww.....",
        ".......wwwww......",
        ".........www......",
        "........ww........",
    ], {"w": "#ffffff", "k": "#231d45", "p": "#ff9fc0"}, 7, 4)
    img.alpha_composite(common.edged(soul, line))
    common.twinkle(img, [(3, 4), (29, 6), (3, 20), (28, 18)], "#7a4dff", "#ffd23f")
    frames.append(img)
    return frames
