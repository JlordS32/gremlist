import pix
from looks import common

THEME = common.theme(
    "Fish Tank",
    "patrick",
    ([20, 25, 20, 23], [6, 4, 6, 13], [7, 26, 7, 22], 8, 5),
    (4, False, 5),
    ("swim", 4),
    ("#0d4766", "#effdff", "#8cc4d6", "#ff9f43", "#d6fbff", "#06263c", "#e4fbff", "#0d4766", "#effdff"),
    ("Name your tank", "What's swimming about?", "Just water.", "Gone fishing", ["Blub!", "Splish!", "Fin-ished"], "Deep dive", "Come up for air"),
)

W, H = 56, 58


def frame(f):
    img = pix.new(W, H)
    pix.rect(img, 1, 19, W - 2, H - 22, pix.rgb("#0d4766", 240))
    for x in range(W):
        top = 21 + common.wave(x, 16, 2, f * 2)
        pix.rect(img, x, 19, 1, top - 19, pix.rgb("#b8f0ff", 80))
        pix.put(img, x, top, "#c9f6ff")
        pix.put(img, x, top + 1, "#3f9cc0")
    for x in (0, W - 3):
        pix.rect(img, x, 17, 3, H - 20, pix.rgb("#9fe4f8", 150))
    pix.rect(img, 0, 17, 1, H - 20, "#0b2430")
    pix.rect(img, W - 1, 17, 1, H - 20, "#0b2430")
    pix.rect(img, 1, 17, 1, H - 20, "#e8fdff")
    pix.rect(img, 4, 37, 1, 7, pix.rgb("#e8fdff", 170))
    hood = pix.Shape(W, 19, lambda x, y: pix.rounded(x, y, 0, 0, W - 1, 30, 5))

    def shade(x, y, d):
        if d == 0:
            return "#041014"
        if y == 1:
            return "#5a8a94"
        if y in (16, 17):
            return "#7ff6ff" if (x % 4) else "#eaffff"
        if y == 18:
            return "#041014"
        if y == 15:
            return "#0b2026"
        return "#17424c"

    hood.paint(img, shade)
    colours = ("#ff6f61", "#ffd166", "#7ad7c0", "#c9a0ff", "#f4f1e8", "#f08a3c")
    base = H - 11
    for x in range(1, W - 1):
        u = (x - 20) % 16
        top = base + [1, 0, 0, 1, 2, 2, 1, 1, 0, 0, 1, 2, 2, 1, 1, 2][u]
        pix.rect(img, x, top, 1, H - 3 - top, "#b98a5a")
    for u, y, c in ((0, base + 2, 0), (3, base + 5, 1), (6, base + 3, 2), (9, base + 1, 3), (11, base + 5, 4), (13, base + 3, 5), (7, base + 6, 0), (1, base + 6, 2)):
        for x in range(1, W - 3):
            if (x - 20) % 16 == u:
                pix.rect(img, x, y, 2, 2, colours[c])
                pix.put(img, x + 1, y + 1, "#7a5636")
    pix.rect(img, 0, H - 3, W, 3, "#17424c")
    pix.rect(img, 0, H - 3, W, 1, "#5a8a94")
    pix.rect(img, 0, H - 1, W, 1, "#041014")
    sway = [0, 0, 1, 1, 0, 0, -1, -1][f]
    for x, height, c, d in ((4, 15, "#4fd07a", "#24884e"), (9, 10, "#8be05a", "#3f9a3a"), (W - 7, 13, "#4fd07a", "#24884e")):
        for i in range(height):
            px = x + (common.wave(i, 8, 2) - 1) + (sway if i > height // 2 else 0)
            pix.rect(img, px, H - 7 - i, 2, 1, c)
            pix.put(img, px + 2, H - 7 - i, d)
    pix.stamp(img, ["..ooo..", ".opppo.", "opwpwpo", "opkpkpo", "opppppo", ".ooooo."], {"o": "#3a1a3a", "p": "#ff8ac0", "w": "#ffffff", "k": "#241030"}, W - 17, H - 12)
    for x, start in ((5, 0), (W - 8, 4), (8, 5)):
        y = H - 15 - ((f + start) % 8)
        pix.stamp(img, [".o.", "o.o", ".o."] if (f + start) % 8 > 3 else ["oo", "oo"], {"o": "#bdf2ff"}, x, y)
    return img


BODY = [
    "r.r.....r.r....",
    "rr.r...r.rr....",
    ".rrpppppprr....",
    "r.pphhhhppp.r..",
    "rrphhpppppprr..",
    "..ppkwppppkwp..",
    ".rppkkppppkkpr.",
    "rrpbppmmmmpbprr",
    "...ppppmmppp...",
    "t...pppppppp...",
    "tt..pllllllp...",
    "tttpplllllpp...",
    ".tttpplllpp....",
]


def critter():
    pal = {"r": "#ff5d8a", "p": "#ffb3c8", "h": "#ffd9e4", "l": "#ffe4ec", "k": "#2a1030", "w": "#ffffff", "b": "#ff7aa0", "m": "#b0305a", "t": "#f590b0"}
    blink = BODY[:5] + ["..ppppppppppp..", ".rppkkppppkkpr."] + BODY[7:]
    frill = ["r......r.......", "r.r...r.r.r....", "rr.ppppppr.r..."] + BODY[3:]
    yay = BODY[:5] + ["..ppkkppppkkp..", ".rpkppkppkppkr.", "rrpbpmmmmmmbprr", "...ppmmttmmp...", "t...ppmmmmpp...", "ttp.pllllllp.p.", "tttpplllllppp..", ".tttpplllpp...."]
    legs = {"stand": ["pp...pp", "pp...pp"], "a": ["pp.....pp", "p.......p"], "b": [".pp...pp.", "..pp.pp.."], "c": ["..pp.pp..", "..pp.pp.."]}
    return common.walker(
        (18, 18), {"a": BODY, "blink": blink, "frill": frill, "yay": yay}, legs, pal, "#5a1838",
        [("a", "stand", 0, 0), ("frill", "stand", 0, 0), ("a", "stand", 0, 0), ("blink", "stand", 0, 0)],
        [("a", "a", 0, 0), ("frill", "stand", 0, -1), ("a", "b", 0, 0), ("a", "c", 0, -1)],
        [("yay", "stand", 0, -1), ("yay", "a", 0, -3)],
    )


def tick():
    box = pix.new(11, 11)
    pix.stamp(box, [
        "...ooooo...",
        "..o.....o..",
        ".o.w.....o.",
        "o.w.......o",
        "o.........o",
        "o.........o",
        "o.........o",
        "o.........o",
        ".o.......o.",
        "..o.....o..",
        "...ooooo...",
    ], {"o": "#8fe4ff", "w": "#ffffff"}, 0, 0)
    pal = {"o": "#ff8a2a", "w": "#ffffff", "k": "#20101a", "d": "#d85a10", "b": "#c9f6ff"}
    frames = [box.copy()]
    for rows in (
        ["o..", "oo.", "o.."],
        ["o..oo..", "ooooko.", "o..oo.."],
        ["b.....b", "...ooo.", "oo.owko", "ooooooo", "oo.dddo", "...ddd.", "b.....b"],
        ["...ooo.", "o.oowoo", "oooowko", "ooooooo", "o.ddooo", "...ddd."],
    ):
        img = box.copy()
        art = pix.sprite(rows, pal)
        img.alpha_composite(art, ((11 - art.width) // 2, (11 - art.height) // 2))
        frames.append(img)
    return frames


def burst():
    g = {"b": "#c9f6ff", "w": "#ffffff", "o": "#ff8a2a", "d": "#ffd166"}
    return common.sprites([[".bbb.", "bw..b", "b...b", "b...b", ".bbb."], [".bb.", "bw.b", "b..b", ".bb."], ["o..o.", "oooow", "o..o."], ["..d..", ".ddd.", "ddddd", ".d.d."]], g)


def drift():
    g = {"o": "#e8883a", "w": "#ffe4c4", "k": "#10283a", "y": "#d8c24a", "p": "#b880d8", "l": "#f0dc80"}
    a = ["....ooo....", "o..owooooo.", "oooowooowko", "o..owooooo.", "....ooo...."]
    b = ["...ppp...", "p.ppppppp", "pppppppkp", "p.ppppppp", "...ppp..."]
    c = ["..yy..", "y.yyky", "yyyyyy", "y.lll.", "......"]
    return common.sprites([a, b, c], g)


def sky():
    img = pix.new(64, 64, "#06263c")
    for x, y in ((8, 10), (40, 24), (20, 44), (54, 52), (30, 4)):
        for dx, dy in ((0, 1), (1, 0), (2, 1), (1, 2)):
            pix.wrap_put(img, x + dx, y + dy, "#1d5270")
    pix.scatter(img, 61, 16, "#123e58")
    return img


def horizon():
    img = pix.new(160, 56)
    pix.ridge(img, 42, 5, 3, "#0b3550", "#14506e", 0.5)
    pix.ridge(img, 49, 2, 4, "#a8804e", "#e0bc80", 1.0)
    for x in range(3, 160, 7):
        pix.rect(img, x, 52 + (x * 3) % 3, 2, 1, ("#ff6f61", "#7ad7c0", "#c9a0ff", "#ffd166")[x % 4])
    coral = ["c.....c", "c.c...c", "c.c.c.c", "ccc.ccc", "..ccc..", "...c...", "...c...", "..ccc.."]
    for x, y, c in ((14, 43, "#ff6f8a"), (100, 41, "#ff9f43"), (146, 44, "#c9a0ff")):
        pix.stamp(img, coral, {"c": c}, x, y)
    for x, height in ((30, 22), (36, 14), (124, 26), (131, 16)):
        for i in range(height):
            px = x + common.wave(i, 10, 3)
            pix.rect(img, px, 49 - i, 2, 1, "#2f9a68")
            pix.put(img, px, 49 - i, "#56cc84")
    chest = ["..ooooooooo..", ".obbbbbbbbbo.", "oyyyyyyyyyyyo", "oyhyhyhyhyhyo", "oooooooooooo.", "obbbbyhybbbbo", "obbbbydybbbbo", "oyyyyyyyyyyyo", "ooooooooooooo"]
    pix.stamp(img, chest, {"o": "#14080a", "b": "#8a5226", "y": "#ffd23f", "h": "#fff6c2", "d": "#b9861f"}, 58, 42)
    return img


def timer():
    line = "#041014"
    frames = []
    fish = [(10, 23, "#ff8a2a", 0), (17, 22, "#c9a0ff", 1), (8, 18, "#ffd166", 0), (18, 17, "#ff6f8a", 1), (13, 20, "#7ae08a", 0), (13, 14, "#ff8a2a", 1), (13, 25, "#ffd166", 1)]
    for i in range(9):
        img = common.prop()
        glass = common.prop()
        pix.disc(glass, 15.5, 18, 12.5, "#c9f6ff")
        pix.rect(glass, 9, 4, 14, 4, "#c9f6ff")
        pix.rect(glass, 10, 30, 12, 2, pix.CLEAR)
        img.alpha_composite(common.edged(glass, line))
        for x in range(32):
            for y in range(9, 30):
                if (x - 15.5) ** 2 + (y - 18) ** 2 <= 11.3 ** 2:
                    pix.put(img, x, y, "#2a8ab8" if y > 10 else "#9fe4f8")
        pix.rect(img, 10, 5, 12, 3, "#1d5270")
        pix.rect(img, 8, 3, 16, 2, "#eaffff")
        for x in range(9, 23):
            pix.put(img, x, 28 + (x % 3 == 0), ("#ffd166", "#ff6f61", "#e0bc80")[x % 3])
        pix.rect(img, 6, 13, 1, 6, "#eaffff")
        if i < 8:
            for n, (x, y, colour, flip) in enumerate(fish[:i]):
                body = pix.sprite(["..ooo.", "o.ooko", "oooooo", "o.ooo."], {"o": colour, "k": line})
                if flip:
                    body = body.transpose(0)
                img.alpha_composite(body, (x + (n + i) % 2, y))
            for x, y in [(14 + i % 3, 16 - i % 4)] if i < 6 else []:
                pix.stamp(img, [".o.", "o.o", ".o."], {"o": "#eaffff"}, x, y)
        else:
            for x, y, colour in ((9, 24, "#c9a0ff"), (18, 24, "#ff6f8a")):
                pix.stamp(img, ["..ooo.", "o.ooko", "oooooo", "o.ooo."], {"o": colour, "k": line}, x, y)
            king = common.prop()
            pix.stamp(king, [
                "......y..y..y...",
                "......yy.y.yy...",
                "......yyyyyyy...",
                "d....oooooooo...",
                "dd..ooooooooooo.",
                "ddoooooooooowko.",
                ".ddoooooooookko.",
                "ddooooooooooooo.",
                "dd..oowwwooopp..",
                "d....oooooooo...",
            ], {"o": "#ff9f2a", "d": "#e0641a", "w": "#ffe4c4", "k": line, "y": "#ffe14a", "p": "#ff6f8a"}, 8, 6)
            img.alpha_composite(common.edged(king, line))
            for x, y in ((4, 6), (3, 10), (27, 7), (29, 12), (25, 3), (6, 2)):
                pix.stamp(img, ["ww", "ww"], {"w": "#c9f6ff"}, x, y)
            common.twinkle(img, [(16, 2), (27, 19), (4, 20)], "#ffe14a")
        frames.append(img)
    return frames
