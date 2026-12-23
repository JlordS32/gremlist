import pix
from looks import common

THEME = common.theme(
    "Arcade",
    "silkscreen",
    ([20, 26, 20, 22], [5, 7, 5, 13], [8, 27, 8, 22], 4, 6),
    (5, False, 6),
    ("fall", 5),
    ("#0c1022", "#d4ffe4", "#6f93a8", "#ff2e88", "#8ffbff", "#0b0620", "#eafcff", "#22104a", "#8ffbff"),
    ("Enter player name", "Next mission?", "Insert coin.", "Cleared", ["Combo!", "Perfect!", "1UP"], "Stage start", "Bonus round"),
)

W, H = 56, 58
PANEL = H - 19


def frame(f):
    img = pix.new(W, H)

    def inside(x, y):
        if y < 21:
            return pix.rounded(x, y, 0, 0, W - 1, 24, 4)
        if y < PANEL:
            return 3 <= x <= W - 4
        if y < H - 4:
            return 0 <= x < W and not (y == PANEL and (x == 0 or x == W - 1))
        return 2 <= x <= 13 or W - 14 <= x <= W - 3 or (3 <= x <= W - 4 and y < H - 3)

    shape = pix.Shape(W, H, inside)

    def shade(x, y, d):
        if d == 0:
            return "#06030f"
        if y < 6:
            if y in (2, 3) and (x - 2) % 4 < 2:
                lit = ((x - 2) // 4 + f) % 4
                if lit == 0:
                    return "#fffbe0" if y == 2 else "#ffe14a"
                return "#a8246a"
            return "#ff2e88" if y > 1 else "#ff86bd"
        if y < 21:
            if y in (6, 20):
                return "#ff2e88"
            if x < 3 or x > W - 4:
                return "#ff2e88" if x < W // 2 else "#c4166a"
            return "#2b0f52"
        if y < PANEL:
            if x in (4, W - 6):
                return "#00e5ff"
            if x == 5 or x == W - 5:
                return "#1796c9"
            if x < 7 or x > W - 8:
                return "#3d1f78" if x < W // 2 else "#2c1459"
            if y in (21, PANEL - 1):
                return "#06030f"
            if x in (7, W - 8) or y in (22, PANEL - 2):
                return "#05050c"
            return "#0c1022"
        if y == PANEL:
            return "#06030f"
        if y < PANEL + 3:
            return "#8a5ae0"
        if y > H - 8:
            return "#00e5ff" if y == H - 7 else "#2c1459"
        return "#4b2a92"

    shape.paint(img, shade)
    k = {"k": "#06030f", "r": "#ff3b5c", "h": "#ffc2cd", "d": "#b3143a", "m": "#c9d2e8", "g": "#6c7696", "y": "#ffe14a", "o": "#c78f12", "c": "#00e5ff", "t": "#0b86a8", "w": "#ffffff"}
    tilt = [0, 1, 0, -1][f]
    pix.stamp(img, ["..kkkkkkk..", ".kgggggggk.", "..kkkkkkk.."], k, 3, PANEL + 7)
    pix.rect(img, 8 + tilt, PANEL + 3, 1, 5, "#c9d2e8")
    pix.rect(img, 9 + tilt, PANEL + 3, 1, 5, "#6c7696")
    pix.stamp(img, [".kkk.", "khrrk", "krrrk", "krrdk", ".kkk."], k, 6 + tilt, PANEL - 2)
    for x, y, light, body, dark, lit in ((W - 17, PANEL + 6, "w", "y", "o", 0), (W - 9, PANEL + 3, "w", "c", "t", 2)):
        rows = [".kkkk.", "k" + light + body + body + body + "k", "k" + body * 3 + dark + "k", "k" + dark * 4 + "k", ".kkkk."]
        pix.stamp(img, rows, k, x, y + (1 if f == lit else 0))
    for x, y in ((3, 9), (W - 6, 9), (3, 15), (W - 6, 15)):
        on = (y == 9) == (f % 2 == 0)
        pix.stamp(img, ["kkk", "kwk" if on else "kok", "kkk"], {"k": "#06030f", "w": "#fffbe0", "o": "#8a2a68"}, x, y)
    for x, y in ((9, 24), (10, 23), (11, 23), (9, 25)):
        pix.put(img, x, y, "#5a6a94")
    return img


BODY = [
    "..y..........y..",
    "..a..........a..",
    "...a..hhhh..a...",
    "....hhggggggg...",
    "...hggwwwwggg...",
    "..hgggwwkkwggg..",
    "..gggwwkkkkwgg..",
    "..gggwwkwkkwgg..",
    "..ggggwwkkwggd..",
    "..dgggggggggdd..",
    "...dgmwmwmgdd...",
    "....ddmmmmdd....",
]


def critter():
    pal = {"y": "#ffe14a", "a": "#c43ad0", "h": "#ff9cf5", "g": "#e14fe0", "d": "#96259c", "w": "#ffffff", "k": "#14082a", "m": "#3a0a3e"}
    blink = BODY[:4] + ["...hggggggggg...", "..hggggggggggg..", "..ggdkkkkkkdgg..", "..ggggdddddggg..", "..ggggggggggdd.."] + BODY[9:]
    flash = ["..w..........w.."] + BODY[1:4] + ["...hggggggggg...", "..hgggkggggkgg..", "..ggkgkggkgkgg..", "..ggggggggggg...", "..gggmmmmmmmdd..", "..dggmwwwwmgdd..", "...dgmmppmmd....", "....ddmmmmdd...."]
    pal["p"] = "#ff7aa8"
    legs = {
        "stand": [".d..d....d..d.", ".g..g....g..g.", "gg..g....g..gg"],
        "a": [".d..d....d..d.", "g...g....g...g", "g..gg...gg..gg"],
        "b": [".d..d....d..d.", "..g..g..g..g..", ".gg.gg..gg.gg."],
        "c": [".d..d....d..d.", "..g..g..g..g..", "..gg.g..g.gg.."],
    }
    return common.walker(
        (18, 20), {"a": BODY, "blink": blink, "flash": flash}, legs, pal, "#14082a",
        [("a", "stand", 0, 0), ("a", "c", 0, 0), ("blink", "stand", 0, 0)],
        [("a", "a", 0, 0), ("a", "stand", 0, -1), ("a", "b", 0, 0), ("a", "stand", 0, -1)],
        [("flash", "a", 0, 0), ("flash", "b", 0, -4)],
    )


def tick():
    box = pix.new(11, 11)
    pix.stamp(box, ["ccc.....ccc", "c.........c", "c.........c"] + ["..........."] * 5 + ["c.........c", "c.........c", "ccc.....ccc"], {"c": "#00e5ff"}, 0, 0)
    pal = {"k": "#5a0a30", "p": "#ff2e88", "w": "#ffd0e4", "y": "#ffe14a"}
    frames = [box.copy()]
    for rows in (
        ["...", ".y.", "..."],
        ["..y..", ".ywy.", "ywwwy", ".ywy.", "..y.."],
        ["y..y..y", ".y.y.y.", "..www..", "yywwwyy", "..www..", ".y.y.y.", "y..y..y"],
        [".pp.pp.", "pwwpppp", "pwppppp", "ppppppp", ".ppppp.", "..ppp..", "...p..."],
    ):
        img = box.copy()
        art = pix.sprite(rows, pal)
        img.alpha_composite(art, ((11 - art.width) // 2, (11 - art.height) // 2))
        frames.append(img)
    return frames


def burst():
    g = {"y": "#ffe14a", "w": "#ffffff", "p": "#ff2e88", "c": "#00e5ff"}
    return common.sprites([["..y..", ".ywy.", "ywwwy", ".ywy.", "..y.."], ["p...p", ".p.p.", ".....", ".p.p.", "p...p"], [".cc.", "cwcc", "cccc", ".cc."], ["..y..", "..y..", "yy.yy", "..y..", "..y.."]], g)


def drift():
    g = {"a": "#3a4a8a", "b": "#7a2a6a", "c": "#1d6c86"}
    return common.sprites([["a...a", ".a.a.", "aaaaa", "a.a.a", "a...a"], ["..b..", ".bbb.", "bb.bb", "bbbbb", ".b.b."], ["cc", "cc"]], g)


def sky():
    img = pix.new(64, 64, "#0b0620")
    for i in range(64):
        pix.put(img, i, 0, "#1c1046")
        pix.put(img, 0, i, "#1c1046")
        pix.put(img, i, 32, "#140b33")
        pix.put(img, 32, i, "#140b33")
    pix.scatter(img, 31, 14, "#4a3a86")
    pix.scatter(img, 32, 4, "#8ffbff")
    return img


def horizon():
    img = pix.new(160, 56)
    cx, cy, r = 80, 34, 22
    for y in range(cy - r, 36):
        gap = y > cy - 10 and (y - cy) % 4 == 0
        for x in range(cx - r, cx + r + 1):
            if (x - cx) ** 2 + (y - cy) ** 2 <= r * r and not gap:
                pix.put(img, x, y, "#ffe14a" if y < cy - 10 else "#ff9a3c" if y < cy - 1 else "#ff2e88")
    for x0, h, w in ((0, 14, 12), (12, 22, 10), (22, 10, 14), (36, 17, 9), (112, 20, 10), (122, 11, 14), (136, 24, 9), (145, 13, 15)):
        pix.rect(img, x0, 36 - h, w, h, "#1c0c3c")
        pix.rect(img, x0, 36 - h, w, 1, "#c43ad0")
        for y in range(39 - h, 34, 4):
            for x in range(x0 + 2, x0 + w - 2, 3):
                if (x * 7 + y * 3) % 5 < 2:
                    pix.put(img, x, y, "#00e5ff")
    pix.rect(img, 0, 36, 160, 20, "#160a30")
    pix.rect(img, 0, 36, 160, 1, "#ff2e88")
    for y in (38, 41, 45, 50):
        pix.rect(img, 0, y, 160, 1, "#5a2a9a")
    for x in range(160):
        for y in range(37, 56):
            depth = (y - 30) / 8
            u = ((x - 80) / depth) % 16
            if u < 1 / depth:
                pix.put(img, x, y, "#5a2a9a")
    return img


INVADER = [".a.a.", "aaaaa", "a.a.a", "a...a"]


def timer():
    line = "#06030f"
    frames = []
    spots = [(x, y) for y in (13, 6) for x in (4, 10, 16, 22)]
    for i in range(9):
        img = common.prop()
        cab = common.prop()
        pix.rect(cab, 1, 2, 30, 28, "#ff2e88")
        pix.rect(cab, 1, 2, 30, 1, "#ff86bd")
        pix.rect(cab, 1, 27, 30, 3, "#4b2a92")
        pix.rect(cab, 3, 4, 26, 22, "#05050c")
        for x in (1, 30):
            pix.put(cab, x, 2, pix.CLEAR)
        img.alpha_composite(common.edged(cab, line))
        pix.rect(img, 6, 28, 2, 1, "#ffe14a")
        pix.rect(img, 23, 28, 2, 1, "#00e5ff")
        pix.rect(img, 27, 28, 2, 1, "#00e5ff")
        if i < 8:
            for n, (x, y) in enumerate(spots):
                if n >= i:
                    colour = "#39ff8a" if y > 10 else "#ff6cf0"
                    pix.stamp(img, INVADER, {"a": colour}, x + i % 2, y)
            ship = 14
            if i:
                x, y = spots[i - 1]
                ship = x
                pix.stamp(img, ["y.y.y", ".yyy.", "yywyy", ".yyy.", "y.y.y"], {"y": "#ffe14a", "w": "#ffffff"}, x, y)
                pix.rect(img, x + 2, y + 6, 1, 20 - y - 6, "#ffffff")
            pix.stamp(img, ["..c..", ".ccc.", "ccccc"], {"c": "#00e5ff"}, ship, 21)
        else:
            pix.stamp(img, [
                "y...y.yyy.y..y",
                "y...y..y..yy.y",
                "y.y.y..y..y.yy",
                "yy.yy..y..y..y",
                "y...y.yyy.y..y",
            ], {"y": "#ffe14a"}, 9, 17)
            pix.stamp(img, [
                "ggggggggg",
                "g.ggggg.g",
                "g.ggggg.g",
                ".g.ggg.g.",
                "..ggggg..",
                "....g....",
                "..ggggg..",
            ], {"g": "#ffe14a"}, 11, 7)
            common.twinkle(img, [(6, 7), (25, 9)], "#ff2e88")
            common.twinkle(img, [(7, 14), (24, 5), (26, 22), (5, 22)], "#00e5ff")
        frames.append(img)
    return frames
