import pix
from looks import common

THEME = common.theme(
    "Cursed Tome",
    "patrick",
    ([20, 30, 20, 27], [7, 14, 7, 13], [8, 30, 8, 24], 8, 5),
    (8, False, 5),
    ("drift", 4),
    ("#e2d3a8", "#2b0c1e", "#80585a", "#a01848", "#ffe6b8", "#190a1c", "#f4e4bc", "#47172f", "#f4e4bc"),
    ("Speak its true name", "What must be fed?", "It hungers.", "Devoured", ["DELICIOUS", "MORE.", "The void thanks you"], "The ritual", "It slumbers"),
)

W, H = 56, 66
SKIN = {"line": "#1c0612", "flesh": "#8c2f4e", "light": "#bd5468", "dark": "#5c1a38", "vein": "#4a2a78"}
PAPER = "#e2d3a8"


def frame(f):
    img = pix.new(W, H)
    side = [0, 0, 1, 2, 2, 1, 0, 0]

    def inside(x, y):
        ragged = side[y % 8] // 2
        core = 2 - ragged <= x <= W - 3 + ragged and 9 <= y <= H - 5
        roll = pix.rounded(x, y, 0, 7, W - 1, 28, 6)
        bulbs = (x - 11) ** 2 + (y - 9) ** 2 <= 70 or (x - (W - 10)) ** 2 + (y - 11) ** 2 <= 38 or (x - (W - 18)) ** 2 + (y - 7) ** 2 <= 14
        curls = pix.rounded(x, y, 0, H - 13, 7, H - 1, 4) or pix.rounded(x, y, W - 8, H - 13, W - 1, H - 1, 4)
        return core or roll or bulbs or curls

    shape = pix.Shape(W, H, inside)
    base = H - 23

    def paper(x, y):
        rag = [0, 0, 1, 1, 0, 0, 0, 1]
        return 6 + rag[y % 8] <= x <= W - 7 - rag[(y + 3) % 8] and 29 <= y < base

    def shade(x, y, d):
        if d == 0:
            return SKIN["line"]
        if paper(x, y):
            if not paper(x - 1, y) or not paper(x + 1, y) or y == 29:
                return "#bfa674"
            return PAPER
        if paper(x - 1, y) or paper(x + 1, y) or paper(x, y + 1) or paper(x, y - 1):
            return SKIN["line"]
        if y == 27:
            return SKIN["line"]
        if d == 1 and (y < 27 or x < 6):
            return SKIN["light"]
        if y > 22 and y < 27 or x > W - 5 or y > H - 8:
            return SKIN["dark"]
        return SKIN["flesh"]

    shape.paint(img, shade)
    for y in range(29, H - 10):
        for x, bend in ((3, side[y % 8] // 2), (W - 4, -(side[(y + 4) % 8] // 2))):
            pix.put(img, x + bend, y, SKIN["vein"])
    for x in range(20, W - 20):
        if (x - 20) % 16 in (2, 3, 4, 10):
            pix.put(img, x, 10 + ((x - 20) % 16 == 3), SKIN["dark"])
    maw(img, f, base)
    eyes(img, f)
    return img


def maw(img, f, base):
    gap = [0, 0, 1, 2, 2, 1, 0, -1][f]
    pix.rect(img, 6, base, W - 12, 14, "#1c0612")
    pix.rect(img, 7, base + 5, W - 14, 3, "#3a0a22")
    for x in range(7, W - 7):
        u = (x - 20) % 8
        fang = [2, 3, 5, 6, 4, 3, 2, 0][u] if (x - 20) % 16 < 8 else [2, 3, 4, 4, 3, 2, 2, 0][u]
        for i in range(fang):
            pix.put(img, x, base + i, "#fff6d8" if u < 4 else "#d8c490")
        low = [0, 2, 3, 4, 5, 3, 2, 1][(x - 16) % 8]
        bottom = base + 12 + gap
        for i in range(low):
            pix.put(img, x, bottom - i, "#fff0c8" if (x - 16) % 8 < 5 else "#c9b07a")
        pix.put(img, x, bottom + 1, SKIN["light"])
        pix.put(img, x, bottom + 2, SKIN["flesh"])
        pix.put(img, x, base - 1, SKIN["light"])
    lick = [0, 1, 2, 3, 3, 2, 1, 0][f]
    tongue = ["ooooooooo", "oppppppso", "opppdpppo", "opppdpppo", ".opppppo.", "..opppo..", "...ooo..."]
    art = pix.sprite(tongue, {"o": "#3a0a22", "p": "#ff5d8a", "s": "#ffb3c8", "d": "#c42a62"})
    pix.paste(img, art.crop((0, 0, 9, 4 + lick)) if lick < 3 else art, W - 18, base + 7)


def eyes(img, f):
    shut = {"big": f == 5, "mid": f == 2, "tiny": f == 7}
    look = [0, 0, 0, 1, 1, -1, -1, 0][f]
    for name, cx, cy, r, iris in (("big", 11, 8, 6, "#e8b800"), ("mid", W - 10, 11, 4, "#3fc46a"), ("tiny", W - 18, 7, 2, "#e8304e")):
        pix.disc(img, cx, cy, r + 1, SKIN["line"])
        if shut[name]:
            pix.disc(img, cx, cy, r, SKIN["flesh"])
            pix.rect(img, cx - r, cy, 2 * r + 1, 1, SKIN["line"])
            for x in range(cx - r + 1, cx + r, 2):
                pix.put(img, x, cy + 1, SKIN["line"])
            continue
        pix.disc(img, cx, cy, r, "#fff6e0")
        pix.disc(img, cx + look, cy + 1, max(1, r - 3), iris)
        if r > 3:
            pix.rect(img, cx + look, cy, 1, 3, "#1c0612")
            pix.put(img, cx + look - 1, cy, "#ffffff")
            pix.put(img, cx - r + 1, cy, "#e88a8a")
        else:
            pix.put(img, cx + look, cy + 1, "#1c0612")


BODY = [
    "h............h",
    "hh..........hh",
    ".hfffffffffph.",
    "..ffwwwwwwff..",
    ".ffwwwiiiwwff.",
    ".fwwwiikkiwwf.",
    ".fwwwiikkiwwf.",
    ".ffwwwiiiwwfd.",
    "..ffwwwwwwfd..",
    "..ffmtmtmtfd..",
    "...ffffffdd...",
]


def critter():
    pal = {"h": "#ffe0a0", "f": "#8c2f4e", "p": "#bd5468", "d": "#5c1a38", "w": "#fff6e0", "i": "#5ad06a", "k": "#1c0612", "m": "#1c0612", "t": "#fff6d8", "v": "#e8304e"}
    blink = BODY[:3] + ["..ffffffffff..", ".ffffffffffff.", ".fkffffffffkf.", ".ffkkkkkkkkff.", ".ffkfkfkfkffd."] + BODY[8:]
    squint = BODY[:3] + ["..ffffffffff..", ".ffwwwwwwwwff.", ".fwwiikkiiwwf.", ".ffwwwwwwwwff."] + BODY[7:]
    joy = BODY[:3] + ["..ffkffffkff..", ".ffkfkffkfkff.", ".ffffffffffff.", ".fmtmtmtmtmmf.", ".fmmmvvvvmmmd.", "..ftmtvvtmtd..", "..ffffffffdd.."] + BODY[10:]
    legs = {
        "stand": ["..ff.ff.ff.ff..", "..f..f..f...f..", ".ff.ff..ff..ff."],
        "a": ["..ff.ff.ff.ff..", ".f..f.....f..f.", "ff.ff....ff..ff"],
        "b": ["..ff.ff.ff.ff..", "...f.f...f.f...", "..ff.ff.ff.ff.."],
        "c": ["..ff.ff.ff.ff..", "..f...f.f...f..", "...ff.ff.ff.ff."],
    }
    return common.walker(
        (18, 18), {"a": BODY, "blink": blink, "squint": squint, "joy": joy}, legs, pal, "#14040e",
        [("a", "stand", 0, 0), ("a", "c", 0, 0), ("squint", "stand", 0, 0), ("blink", "stand", 0, 0)],
        [("a", "a", 0, 0), ("a", "stand", 0, -1), ("a", "b", 0, 0), ("a", "c", 0, -1)],
        [("joy", "stand", 0, -1), ("joy", "a", 0, -3)],
    )


def tick():
    box = pix.new(11, 11)
    pix.stamp(box, [
        "...........",
        "...ooooo...",
        ".oo.....oo.",
        "o.........o",
        "o.........o",
        ".oo.....oo.",
        "...ooooo...",
        "...........",
        "..o..o..o..",
        "...........",
        "...........",
    ], {"o": "#6a2444"}, 0, 0)
    g = {"o": "#2b0c1e", "w": "#fff6e0", "i": "#e8b800", "k": "#1c0612", "f": "#8c2f4e", "t": "#fff6d8", "r": "#e8304e"}
    frames = [box.copy()]
    for rows in (
        ["...ooooo...", ".oowwkwwoo.", ".oowwkwwoo.", "...ooooo..."],
        ["...ooooo...", ".oowiiiwoo.", "owwiikiiwwo", "owwiikiiwwo", ".oowiiiwoo.", "...ooooo..."],
        [".ooooooooo.", "offfffffffo", "ototototoro", "ok.k.k.k.ko", "okkkkkkkkko", "o.t.t.t.t.o", "offfffffffo", ".ooooooooo."],
        ["..ooooooo..", ".offfffffo.", "offfffffffo", "ototototoro", "otototototo", "offffffffro", ".offfffffro", "..ooooooorr", "..........r"],
    ):
        img = box.copy()
        art = pix.sprite(rows, g)
        pix.rect(img, 0, 0, 11, 11, pix.CLEAR)
        img.alpha_composite(art, (0, (11 - art.height) // 2))
        frames.append(img)
    return frames


def burst():
    g = {"o": "#1c0612", "t": "#fff6d8", "r": "#e8304e", "w": "#fff6e0", "i": "#5ad06a", "p": "#bd5468", "k": "#1c0612"}
    return common.sprites([["ooooo", "otttr", ".ottr", "..oto", "...o."], [".ooo.", "owwwo", "owiko", "owwwo", ".ooo."], ["..r..", ".rrr.", "rrrrr", ".rrr."], ["pp...", "..p..", "..pp.", "....p", "...p."]], g)


def drift():
    g = {"a": "#a98a6a", "b": "#b8708a", "c": "#8a78a8"}
    rune = [".aaa.", "a.a.a", ".aaa.", "..a..", "aaaaa"]
    eye = [".bbbbb.", "b..b..b", "b.bbb.b", ".bbbbb."]
    eye_shut = [".......", "bbbbbbb", ".b.b.b.", "......."]
    sigil = ["c...c", ".c.c.", "..c..", ".ccc.", "c.c.c"]
    return common.sprites([rune, eye, eye_shut, sigil], g)


def sky():
    img = pix.new(64, 64, "#190a1c")
    pix.scatter(img, 71, 18, "#3c1a44")
    for x, y, c in ((10, 14, "#6a5020"), (46, 36, "#5a2038"), (22, 52, "#24603a")):
        for dx in (0, 6):
            pix.stamp(img, [".c.", "ckc", ".c."], {"c": c, "k": "#190a1c"}, x + dx, y)
    return img


def horizon():
    img = pix.new(160, 56)
    pix.ridge(img, 40, 6, 3, "#2a0f2e", "#4a1e4e", 0.7)
    for x, height, bend in ((18, 34, 1), (40, 20, -1), (112, 30, -1), (136, 18, 1), (150, 26, 1)):
        arm = pix.new(160, 56)
        for i in range(height):
            t = i / height
            px = x + int(round(bend * 7 * t * t + common.wave(i, 18, 3)))
            w = max(2, int(7 * (1 - t)) + 1)
            pix.rect(arm, px - w // 2, 54 - i, w, 1, SKIN["flesh"])
            if i % 4 == 0 and w > 2:
                pix.put(arm, px - bend, 54 - i, "#e88a9a")
        tip = x + int(round(bend * 7 + common.wave(height, 18, 3)))
        pix.disc(arm, tip + bend * 2, 55 - height, 1, SKIN["flesh"])
        img.alpha_composite(pix.outline(arm, SKIN["line"]))
    pix.disc(img, 76, 22, 13, "#fff0c8")
    pix.disc(img, 76, 22, 7, "#e8b800")
    pix.rect(img, 75, 16, 3, 13, "#1c0612")
    pix.rect(img, 72, 18, 2, 2, "#ffffff")
    for x in range(62, 91):
        edge = int(((x - 76) / 14) ** 2 * 12)
        pix.rect(img, x, 8, 1, edge + 2, pix.CLEAR)
        pix.rect(img, x, 8 + edge, 1, 3, SKIN["flesh"])
        pix.rect(img, x, 36 - edge, 1, 3, SKIN["flesh"])
        pix.put(img, x, 8 + edge, SKIN["line"])
        pix.put(img, x, 39 - edge, SKIN["line"])
    for x in range(160):
        h = [2, 4, 7, 10, 7, 4, 2, 0, 1, 3, 5, 6, 5, 3, 1, 0][x % 16]
        pix.rect(img, x, 52 - h, 1, h, "#f0e0b4" if x % 16 < 8 else "#c4a878")
    pix.rect(img, 0, 52, 160, 4, "#3a0a22")
    pix.rect(img, 0, 52, 160, 1, SKIN["light"])
    return img


def timer():
    line = SKIN["line"]
    opening = [0, 1, 2, 3, 5, 6, 8, 9]
    frames = []
    for i in range(9):
        img = common.prop()
        gap = opening[i] if i < 8 else 8
        cy = 15 if i < 8 else 10
        half = 14
        eye = common.prop()
        for x in range(16 - half, 16 + half):
            t = 1 - ((x - 15.5) / half) ** 2
            lid = int(round(9 * t ** 0.7)) if i < 8 else int(round(8 * t ** 0.7))
            open_ = int(round(gap * t ** 0.7))
            pix.rect(eye, x, cy - lid, 1, 2 * lid + 1, SKIN["flesh"])
            pix.put(eye, x, cy - lid, SKIN["light"])
            for y in range(cy - open_, cy + open_ + 1):
                if i:
                    pix.put(eye, x, y, "#fff6e0" if i < 8 else "#ffe9b0")
            if i:
                pix.put(eye, x, cy - open_ - 1, line)
                pix.put(eye, x, cy + open_ + 1, line)
            else:
                pix.put(eye, x, cy + int(round(3 * t)) - 1, line)
                if x % 4 == 1:
                    pix.rect(eye, x, cy + int(round(3 * t)), 1, 3, line)
        if i:
            iris = pix.new(32, 32)
            pix.disc(iris, 15.5, cy, 6, "#e8b800" if i < 7 else "#e8304e")
            pix.disc(iris, 15.5, cy, 3, "#ffd23f" if i < 7 else "#ff7a3a")
            pix.rect(iris, 15, cy - (4 if i < 8 else 5), 2, 9 if i < 8 else 11, line)
            pix.rect(iris, 12, cy - 3, 2, 2, "#ffffff")
            for x in range(32):
                for y in range(32):
                    if iris.getpixel((x, y))[3] and eye.getpixel((x, y))[:3] in ((255, 246, 224), (255, 233, 176)):
                        eye.putpixel((x, y), iris.getpixel((x, y)))
        img.alpha_composite(common.edged(eye, line))
        if i < 3:
            for rows, x, y in ((["zzzz", "..z.", ".z..", "zzzz"], 25, 1), (["zzz", ".z.", "zzz"], 21, 4))[: 2 - i // 2]:
                pix.stamp(img, rows, {"z": "#4a2a78"}, x, y)
        if i >= 5 and i < 8:
            for x in (8, 23)[: i - 4]:
                pix.rect(img, x, cy + 11, 1, i - 4, "#e8304e")
        if i == 8:
            maw = common.prop()
            pix.rect(maw, 5, 21, 22, 9, "#3a0a22")
            for x in (5, 26):
                pix.put(maw, x, 21, pix.CLEAR)
                pix.put(maw, x, 29, pix.CLEAR)
            for x in range(6, 26):
                pix.rect(maw, x, 21, 1, [1, 2, 4, 2][(x - 6) % 4], "#fff6d8")
                pix.rect(maw, x, 30 - [2, 4, 2, 1][(x - 6) % 4], 1, [2, 4, 2, 1][(x - 6) % 4], "#fff0c8")
            pix.rect(maw, 13, 26, 6, 4, "#ff5d8a")
            pix.rect(maw, 15, 27, 2, 3, "#c42a62")
            img.alpha_composite(common.edged(maw, line))
            common.twinkle(img, [(2, 3), (29, 3), (2, 19), (29, 20)], "#a01848", "#e8b800")
        frames.append(img)
    return frames
