import pix
from looks import common

THEME = common.theme(
    "Mimic",
    "jersey",
    ([20, 38, 20, 23], [9, 12, 9, 12], [9, 38, 9, 22], 8, 7),
    (2, False, 6),
    ("twinkle", 6),
    ("#fbeec2", "#2c140c", "#76502a", "#a8223c", "#fff1c4", "#1c0d14", "#ffeac0", "#33141f", "#ffe3b8"),
    ("Name your treasure", "Feed me a task", "So hungry. So empty.", "Devoured", ["CHOMP", "Delicious", "*burp*", "More. MORE."], "Lurking", "Digesting"),
)
THEME["unlock"] = 50

W, H = 56, 69
LINE = "#150806"
GOLD = {"o": LINE, "y": "#ffd23f", "h": "#fff6c2", "d": "#b9781f"}
WOOD = ("#8a4a22", "#a9622e", "#6a3418")


def wood(img, x0, y0, w, h):
    for y in range(y0, y0 + h):
        for x in range(x0, x0 + w):
            c = WOOD[0]
            if (y - y0) % 6 == 0:
                c = WOOD[1]
            if (y - y0) % 6 == 5:
                c = WOOD[2]
            pix.put(img, x, y, c)


def teeth(img, y, drop, down):
    for x0 in range(4, W - 8, 8):
        tall = (5 if (x0 // 8) % 2 == 0 else 3) + drop
        for k in range(tall):
            half = max(0, 3 - (k * 4) // tall)
            row = y + k if down else y - k
            pix.rect(img, x0 + 3 - half - 1, row, 2 * half + 3, 1, LINE)
            pix.rect(img, x0 + 3 - half, row, 2 * half + 1, 1, "#fff8dc")
            pix.put(img, x0 + 3 + half, row, "#d3b98a")
        pix.put(img, x0 + 3, y + tall if down else y - tall, LINE)


def frame(f):
    img = pix.new(W, H)
    low = H - 21
    chomp = (0, 0, 1, 1, 2, 0, 0, 0)[f]
    pix.rect(img, 1, 27, W - 2, low - 20, LINE)
    wood(img, 2, 27, W - 4, low - 20)
    pix.rect(img, 6, 30, W - 12, low - 24, "#7a1630")
    pix.rect(img, 7, 31, W - 14, low - 26, "#fbeec2")
    for y in range(30, low + 6):
        if y % 8 in (1, 2):
            pix.rect(img, 1, y, 6, 1, GOLD["y" if y % 8 == 1 else "d"])
            pix.rect(img, W - 7, y, 6, 1, GOLD["y" if y % 8 == 1 else "d"])

    lid = pix.Shape(W, H, lambda x, y: pix.rounded(x, y, 0, 5, W - 1, 27, 6) or y in range(20, 28) and 0 <= x < W)
    lid.paint(img, lambda x, y, d: LINE if d == 0 else WOOD[1] if y < 10 else WOOD[2] if y > 23 else WOOD[0])
    pix.rect(img, 1, 11, W - 2, 14, "#4a2410")
    for x, y_ in ((1, 11), (1, 24)):
        pix.rect(img, x, y_, W - 2, 1, GOLD["y"])
        pix.rect(img, x, y_ + 1, W - 2, 1, GOLD["d"])
    for x in range(4, W - 2, 8):
        pix.put(img, x, 24, GOLD["h"])
    pix.rect(img, 0, 27, W, 3, LINE)
    pix.rect(img, 1, 27, W - 2, 2, "#d9425a")
    eye = ["oo..........", "owoooo......", "oyyyyyoooo..", "oyyyrrrryyo.", "oyyrrkkrryyo", "oyyrrkkrryyo", ".oyyrrrryyo.", "..oooooooo.."]
    if f == 6:
        eye = ["oo..........", "owoooo......", "o....ooooo..", "............", "oooooooooooo", ".o..o..o..o.", "............", "............"]
    pal = {"o": LINE, "w": "#ffffff", "y": "#ffe14a", "r": "#e8283f", "k": "#140405"}
    left = pix.sprite(eye, pal)
    img.alpha_composite(left, (4, 2))
    img.alpha_composite(left.transpose(0), (W - 16, 2))
    teeth(img, 29, chomp, True)
    pix.rect(img, 0, low + 6, W, 13, LINE)
    pix.rect(img, 1, low + 6, W - 2, 2, "#d9425a")
    wood(img, 1, low + 9, W - 2, 9)
    pix.rect(img, 1, low + 13, W - 2, 3, "#4a2410")
    pix.rect(img, 1, low + 13, W - 2, 1, GOLD["y"])
    teeth(img, low + 6, chomp // 2, False)
    lock = [".ooooooo.", "oyhhhhhdo", "oyyoooydo", "oyyoooydo", "oyyyoyydo", "oyyyoyydo", "odddddddo", ".ooooooo."]
    pix.stamp(img, lock, GOLD, 7, low + 10)
    wag = (0, 0, 1, 2, 2, 1, 0, 0)[f]
    tongue = common.prop()
    pix.rect(tongue, 3, 0, 8, 8, "#ff5f86")
    pix.rect(tongue, 3 + wag, 7, 8, 6, "#ff5f86")
    pix.rect(tongue, 4 + wag, 13, 6, 1, "#ff5f86")
    pix.rect(tongue, 6, 1, 1, 6, "#c8325a")
    pix.rect(tongue, 6 + wag, 7, 1, 4, "#c8325a")
    pix.rect(tongue, 4, 1, 1, 5, "#ffa0b8")
    img.alpha_composite(pix.outline(tongue, LINE).crop((0, 0, 16, 16)), (W - 18, low + 3))
    for x in (0, W - 6):
        pix.rect(img, x, H - 3, 6, 3, LINE)
        pix.rect(img, x + 1, H - 3, 4, 2, GOLD["d"])
    pix.rect(img, 6, H - 2, W - 24, 2, pix.CLEAR)
    return img


def critter():
    pal = dict(GOLD, b=WOOD[0], l=WOOD[1], t="#fff8dc", m="#4a0a18", r="#ff5f86", e="#ffe14a", k="#140405")
    shut = [
        "...llllllllll...",
        "..lbbbbbbbbbbl..",
        ".lbekbbbbbbkebl.",
        ".yyyyyyyyyyyyyy.",
        ".tmtmtmtmtmtmtm.",
        ".mtmtmtmtmtmtmt.",
        ".bbbbbyhhybbbbb.",
        ".bbbbbyooybbbbb.",
        ".yyyyyyyyyyyyyy.",
    ]
    gape = [
        "...llllllllll...",
        "..lbekbbbbkebl..",
        ".yyyyyyyyyyyyyy.",
        ".tmtmtmtmtmtmtm.",
        ".mmmmmmmmmmmmmm.",
        ".mmmmmrrrrmmmmm.",
        ".mtmtrrrrrrtmtm.",
        ".bbbbbrrrrbbbbb.",
        ".bbbbbyrrybbbbb.",
        ".yyyyyyyyyyyyyy.",
    ]
    legs = {"stand": ["..bb......bb..", ".bbb......bbb."], "a": [".bb........bb.", "bbb........bbb"], "b": ["....bb..bb....", "...bbb..bbb..."]}
    frames = common.walker(
        (20, 20), {"a": shut, "g": gape}, legs, pal, LINE,
        [("a", "stand", 0, 0), ("a", "stand", 0, 0), ("g", "stand", 0, 0)],
        [("a", "a", 0, -1), ("a", "stand", 0, -2), ("g", "b", 0, -1), ("a", "stand", 0, 0)],
        [("g", "a", 0, 0), ("g", "stand", 0, -3)],
    )
    for i, img in enumerate(frames["cheer"]):
        for x, y in ((2, 5 - i * 3), (17, 4 - i * 2), (9, 2 - i)):
            pix.stamp(img, [".y.", "yhy", ".y."], GOLD, x - 1, max(0, y))
    return frames


def tick():
    box = common.square(11, pix.CLEAR, "#b06a24")
    pal = dict(GOLD, b=WOOD[0], t="#fff8dc", m="#4a0a18")
    frames = [box.copy()]
    for rows in (
        ["ttttttttt", "mmmmmmmmm", ".........", ".........", ".........", "mmmmmmmmm", "ttttttttt"],
        ["mmmmmmmmm", "tmtmtmtmt", "mmmmmmmmm", "mmmmmmmmm", "mmmmmmmmm", "mtmtmtmtm", "mmmmmmmmm"],
        ["bbbbbbbbb", "bbbbbbbbb", "yyyyyyyyy", "tmtmtmtmt", "mtmtmtmtm", "bbbyhybbb", "bbbbbbbbb"],
        [".oooooo..", "oyyyyyyo.", "oyhhyyydo", "oyhyyyydo", "oyyyyyydo", ".oddddo..", "..oooo..."],
    ):
        img = box.copy()
        pix.stamp(img, rows, pal, 1, 2)
        frames.append(img)
    return frames


def burst():
    g = dict(GOLD, t="#fff8dc", r="#ff5f86")
    return common.sprites([[".ooo.", "oyhyo", "oyhyo", "oyyyo", ".ooo."], ["ooooo", "ottto", "ottto", ".oto.", "..o.."], ["..r..", ".rrr.", "rrhrr", ".rrr.", "..r.."]], g)


def drift():
    g = {"y": "#e0a82a", "h": "#ffe680", "r": "#d8566c"}
    return common.sprites([[".....", "..y..", ".yhy.", "..y..", "....."], ["..y..", "..y..", "yyhyy", "..y..", "..y.."], [".....", ".....", "..r..", ".....", "....."]], g)


def sky():
    img = pix.new(64, 64, "#1c0d14")
    pix.scatter(img, 51, 18, "#3a1c28")
    pix.scatter(img, 52, 5, "#ffd23f")
    for y in range(0, 64, 16):
        for x in range(64):
            pix.put(img, x, y, "#27121c")
        for x in range((y // 16 % 2) * 8, 64, 16):
            pix.rect(img, x, y, 1, 16, "#27121c")
    return img


def horizon():
    img = pix.new(192, 56)
    pix.ridge(img, 42, 6, 4, "#b9781f", "#ffd23f", 0.5)
    pix.ridge(img, 49, 3, 6, "#8a5a18", "#e0a82a", 2.0)
    for x, y in ((12, 46), (40, 50), (71, 44), (99, 52), (130, 47), (160, 45), (183, 51)):
        pix.stamp(img, [".ooo.", "oyhyo", "oyyyo", ".ooo."], GOLD, x, y)
    for x, r in ((28, 0), (148, 1)):
        chest = [".oooooooooo.", "obbbbbbbbbbo", "oyyyyyyyyyyo", "obekbbbbkebo" if r else "obbbbbbbbbbo", "oyyyyyyyyyyo", "otmtmtmtmtmo" if r else "obbbbyhybbbo", "obbbbyhybbbo", "oooooooooooo"]
        pix.stamp(img, chest, dict(GOLD, b=WOOD[0], t="#fff8dc", m="#4a0a18", e="#ffe14a", k="#140405"), x, 36)
    for x in (66, 112):
        pix.rect(img, x, 20, 2, 22, "#4a2410")
        pix.stamp(img, ["..r..", ".ryr.", "ryhyr", "rrrrr"], {"r": "#e8532a", "y": "#ffd23f", "h": "#fff6c2"}, x - 2, 15)
    pix.stamp(img, [".sssss.", "sssssss", "sksssks", "sssssss", ".stsst."], {"s": "#d8d0c0", "k": "#140405", "t": "#8a8070"}, 88, 40)
    return img


HERO = ["..rr...", ".ssss..", "sskksk.", "ssssss.", ".fkfk..", ".ffff..", "cbbbbf.", "cbbbb..", ".b..b..", ".k..k.."]
HPAL = {"r": "#e8414f", "s": "#aab3cf", "k": "#1a1c30", "f": "#f3c296", "c": "#c23440", "b": "#4a6ad0"}


def box(img, gape, eyes, bulge=0):
    c = pix.new(32, 32)
    base = 20
    pix.rect(c, 14 - bulge, base, 16 + bulge, 10, WOOD[0])
    pix.rect(c, 14 - bulge, base, 16 + bulge, 2, GOLD["y"])
    pix.rect(c, 14 - bulge, 28, 16 + bulge, 2, GOLD["d"])
    pix.rect(c, 20, 22, 4, 4, GOLD["h"])
    pix.rect(c, 21, 23, 2, 2, LINE)
    top = base - 8 - gape
    pix.rect(c, 14 - bulge, top + 1, 16 + bulge, 7, WOOD[0])
    pix.rect(c, 15 - bulge, top, 14 + bulge, 1, WOOD[1])
    pix.rect(c, 14 - bulge, top + 6, 16 + bulge, 2, GOLD["y"])
    if gape:
        pix.rect(c, 15 - bulge, base - gape, 14 + bulge, gape, "#4a0a18")
        for x in range(15 - bulge, 28, 4):
            pix.rect(c, x, base - gape, 3, 1, "#fff8dc")
            pix.put(c, x + 1, base - gape + 1, "#fff8dc")
            if gape > 3:
                pix.rect(c, x + 2, base - 1, 3, 1, "#fff8dc")
                pix.put(c, x + 3, base - 2, "#fff8dc")
    if eyes:
        for x in (16, 24):
            if eyes == 2:
                pix.rect(c, x, top + 3, 4, 1, LINE)
            else:
                pix.rect(c, x, top + 2, 4, 3, "#ffe14a")
                pix.rect(c, x + 1, top + 2, 2, 3, "#e8283f")
                pix.put(c, x + 1, top + 3, LINE)
    img.alpha_composite(common.edged(c, LINE, "#c9925a"))


def hero(img, x, y):
    c = pix.new(32, 32)
    pix.stamp(c, HERO, HPAL, x, y)
    img.alpha_composite(common.edged(c, LINE, "#f6f3e2"))


def timer():
    frames = []
    for i, x in enumerate((0, 2, 4, 6)):
        img = common.prop()
        box(img, 0, 1 if i == 3 else 0)
        hero(img, x, 20 - i % 2)
        if i < 3:
            common.twinkle(img, [(27 - i * 5, 8 + i)], "#ffd23f")
        frames.append(img)
    for gape, x in ((3, 7), (7, 9), (10, 13)):
        img = common.prop()
        box(img, gape, 1)
        if x == 13:
            pix.stamp(img, [".b..b.", ".b..b.", ".k..k."], HPAL, 18, 9)
            hero_top = pix.new(32, 32)
            pix.stamp(hero_top, ["cbbbbf", "cbbbb.", ".b..b.", ".k..k."], HPAL, 18, 10)
            img.alpha_composite(common.edged(hero_top, LINE))
        else:
            hero(img, x, 18)
        frames.append(img)
    for k, bulge in enumerate((2, 0, 2)):
        img = common.prop()
        box(img, k % 2, 2, bulge)
        pix.stamp(img, ["ooo...ooo"] if k == 0 else ["o.o.o.o.o"], {"o": "#ff9ac0"}, 3, 9 + k * 2)
        if k == 1:
            pix.stamp(img, ["kk", "kk"], HPAL, 8, 26)
        frames.append(img)
    img = common.prop()
    box(img, 4, 1)
    flying = common.prop()
    pix.stamp(flying, [".rr....", "..rr...", ".sssss.", "sssssss", "sskkkks", "ss...ss"], HPAL, 2, 5)
    img.alpha_composite(common.edged(flying, LINE, "#f6f3e2"))
    for x, y in ((12, 11), (10, 15), (13, 4)):
        pix.stamp(img, [".y.", "yhy", ".y."], GOLD, x, y)
    frames.append(img)
    img = common.prop()
    box(img, 2, 2, 1)
    pix.rect(img, 22, 20, 4, 7, "#ff5f86")
    pix.rect(img, 23, 27, 2, 1, "#ff5f86")
    common.twinkle(img, [(5, 8), (10, 18), (27, 3), (4, 26)], "#ffd23f")
    pix.stamp(img, ["ppppp", "...p.", "..p..", ".p...", "ppppp"], {"p": "#ff9ac0"}, 5, 11)
    frames.append(img)
    return frames
