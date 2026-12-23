import pix
from looks import common

THEME = common.theme(
    "Space Cow",
    "pixelify",
    ([20, 32, 20, 18], [9, 17, 9, 12], [9, 33, 9, 18], 8, 6),
    (1, True, 5),
    ("rise", 6),
    ("#efffd8", "#14261c", "#4c6a50", "#0f7f70", "#1a2038", "#0b1030", "#f0f4ff", "#1c2248", "#f0f4ff"),
    ("Name this mission", "What needs beaming up?", "Houston, we have no tasks.", "Abducted", ["Moo-ston, done", "Udderly stellar", "Holy cow", "Beamed!"], "Liftoff", "Graze in peace"),
)
THEME["unlock"] = 25

W, H = 56, 66
LINE = "#070a18"
COW = {"o": LINE, "w": "#ffffff", "k": "#20202c", "p": "#ff9ac0", "d": "#d9608c", "y": "#ffd23f", "s": "#c9cede"}


def frame(f):
    img = pix.new(W, H)
    floor = H - 17
    pix.rect(img, 3, 30, W - 6, floor - 28, "#59e0c0")
    pix.rect(img, 4, 30, W - 8, floor - 28, "#a8f5d0")
    pix.rect(img, 6, 30, W - 12, floor - 28, "#efffd8")
    for y in range(30, floor + 2):
        if (y - f) % 8 < 2:
            pix.rect(img, 3, y, 3, 1, "#ffffff")
            pix.rect(img, W - 6, y, 3, 1, "#ffffff")
        pix.put(img, 2, y, "#1a8a80")
        pix.put(img, W - 3, y, "#1a8a80")

    def saucer(x, y):
        return pix.rounded(x, y, 0, 12, W - 1, 29, 6)

    hull = pix.Shape(W, H, saucer)
    hull.paint(img, lambda x, y, d: LINE if d == 0 else "#ffffff" if y == 13 else "#c9cede" if y < 27 else "#7c84a4")
    pix.rect(img, 1, 27, W - 2, 1, "#4a5070")
    lamps = ["#ff4a6a", "#ffd23f", "#5ae06a", "#4ac8ff"]
    for i, x in enumerate(range(4, W - 4, 8)):
        c = lamps[(i + f // 2) % 4]
        pix.rect(img, x, 29, 4, 3, LINE)
        pix.rect(img, x + 1, 29, 2, 2, c)
    head = [
        ".h........h.",
        ".hh......hh.",
        "kkhwwwwwwhkk",
        "kkkwwwwwwwkk",
        ".wkkkwwwwww.",
        ".wkokwwwokw.",
        ".wkkwwwwwww.",
        ".wpppppppppw"[:12],
        ".ppdppppdpp.",
        "..pppppppp..",
    ]
    blink = head[:5] + [".wkkkwwwkkw."] + head[6:]
    pal = dict(COW, h="#ffe9a8")
    for x, at in ((4, 3), (W - 18, 6)):
        dome = pix.new(14, 15)
        pix.disc(dome, 6.5, 7, 6.5, pix.rgb("#8ae8ff", 120))
        dome.alpha_composite(pix.sprite(blink if f == at else head, pal), (1, 3))
        ring = pix.outline(dome, LINE)
        for px_, py in ((3, 3), (3, 4), (4, 2)):
            pix.put(ring, px_, py, "#ffffff")
        img.alpha_composite(ring, (x, 0 + (1 if (f + at) % 8 > 3 else 0)))
    pix.rect(img, 0, floor + 3, W, 14, LINE)
    for x in range(1, W - 1):
        top = floor + 2 + (0, 1, 0, 2, 1, 0, 2, 1)[x % 8]
        pix.rect(img, x, top, 1, floor + 9 - top, "#4fbf4a")
        pix.put(img, x, top, "#a8f07a")
        pix.rect(img, x, floor + 9, 1, 7, "#ffffff")
        if x % 16 in (3, 4, 5, 6, 7) or x % 16 == 12:
            pix.rect(img, x, floor + 11, 1, 4, "#20202c")
        if x % 16 in (4, 5, 6):
            pix.put(img, x, floor + 10, "#20202c")
    udder = [".pppppppp.", "pppppppppp", "pppppppppp", ".pppppppp.", ".pp.pp.pp.", ".dd.dd.dd."]
    pix.stamp(img, udder, COW, 6, floor + 11)
    tail = ((0, 0), (1, 0), (2, 0), (1, 0))[f % 4][0]
    pix.rect(img, W - 9 + tail, floor + 10, 2, 5, COW["k"])
    pix.rect(img, W - 10 + tail, floor + 14, 4, 3, COW["p"])
    return img


BODY = [
    "......h...h...",
    "......wwwwww..",
    ".....kwwwwwwk.",
    ".....wwwokwok.",
    ".t...wwpppppp.",
    "t.wwwwwpdppdp.",
    "t.wkkwwwpppp..",
    ".wwkkkwwwwkw..",
    ".wwwkwwwkkww..",
    ".wwwwwwwkkww..",
    "..wwwwpppww...",
]


def critter():
    pal = dict(COW, t="#20202c", h="#ffe9a8")
    legs = {"stand": ["..ww....ww..", "..kk....kk.."], "a": [".ww......ww.", "kk........kk"], "b": ["...ww..ww...", "....kk..kk.."]}
    blink = BODY[:3] + [".....wwwkkwkk."] + BODY[4:]
    moo = BODY[:5] + ["t.wwwwwpkkkkp.", "t.wkkwwwpkkp.."] + BODY[7:]
    frames = common.walker(
        (22, 20), {"a": BODY, "blink": blink, "moo": moo}, legs, pal, LINE,
        [("a", "stand", 0, 0), ("a", "stand", 0, -1), ("blink", "stand", 0, 0)],
        [("a", "a", 0, 0), ("a", "stand", 0, -1), ("a", "b", 0, -2), ("a", "stand", 0, -1)],
        [("moo", "a", 0, 0), ("moo", "b", 0, 0)],
    )
    for key in frames:
        for i, img in enumerate(frames[key]):
            glass = pix.new(22, 20)
            top = min(y for y in range(20) for x in range(22) if img.getpixel((x, y))[3])
            for x in range(8, 20):
                for y in range(max(0, top - 1), top + 9):
                    d = ((x - 13.5) / 6) ** 2 + ((y - top - 3.5) / 5) ** 2
                    if 0.7 < d <= 1.15:
                        pix.put(glass, x, y, pix.rgb("#6ad8ff", 210))
            pix.put(glass, 10, top + 1, "#ffffff")
            pix.put(glass, 10, top + 2, "#ffffff")
            img.alpha_composite(glass)
    frames["cheer"][1] = frames["cheer"][1].transpose(1)
    return frames


def tick():
    box = common.square(11, pix.CLEAR, "#168a72")
    pal = dict(COW, b="#7a4a28", g="#0f7f70")
    mark = [".w...w.", "wwkwwww", ".wokow.", ".wkwww.", "ppppppp", "pdpppdp", ".ppppp."]
    return common.ticks(box, mark, pal, "#0f7f70")


def burst():
    g = {"o": LINE, "w": "#ffffff", "y": "#ffd23f", "k": "#20202c", "c": "#59e0c0"}
    return common.sprites([[".ooo.", "owwko", "okwwo", "owkwo", ".ooo."], ["..y..", ".yyy.", "yywyy", ".yyy.", ".y.y."], [".ccc.", "c...c", "c.w.c", "c...c", ".ccc."]], g)


def drift():
    g = {"o": "#2a9a88", "c": "#59e0c0", "w": "#ffffff", "k": "#57706a"}
    return common.sprites([["..o..", ".ooo.", "ooooo", ".ooo.", ".o.o."], [".....", ".ccc.", "c.w.c", ".ccc.", "....."], ["k..k.", "kkkk.", ".kk..", ".....", "....."]], g)


def sky():
    img = pix.new(64, 64, "#0b1030")
    pix.scatter(img, 41, 26, "#323a70")
    pix.scatter(img, 42, 8, "#c4ccff")
    pix.scatter(img, 43, 2, "#ff9ac0", ((0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)))
    return img


def horizon():
    img = pix.new(192, 64)
    pix.disc(img, 150, 22, 10, "#d98a4a")
    pix.rect(img, 144, 18, 12, 2, "#b0603a")
    for x in range(132, 170):
        y = 22 + (x - 150) // 4
        if not 141 <= x <= 159 or y > 22:
            pix.put(img, x, y, "#ffd9a0")
    for y in range(20, 48):
        half = 4 + (y - 20) // 3
        pix.rect(img, 52 - half, y, 2 * half, 1, "#1c4a58" if y % 4 else "#2a6a70")
    pix.stamp(img, ["....cccc....", "..cccccccc..", "ssssssssssss", "sysssyssyssy", "..ssssssss.."], {"c": "#8ae8ff", "s": "#8a92b4", "y": "#ffd23f"}, 46, 15)
    little = ["k.........", ".wwwwwww.w", ".wkkwwwwww", ".wwwwkkwpp", ".w.w..w.w."]
    pix.stamp(img, little, {"w": "#e8ecff", "k": "#20202c", "p": "#ff9ac0"}, 47, 32)
    pix.ridge(img, 46, 3, 3, "#2a2f55", "#5a63a0", 0.6)
    for x, y, r in ((14, 54, 5), (96, 57, 7), (132, 52, 3), (178, 56, 4)):
        pix.disc(img, x, y, r, "#1a1e3c")
        pix.rect(img, x - r + 1, y - r, 2 * r - 2, 1, "#4a5288")
    for x in (76, 112, 170):
        pix.rect(img, x, 36, 1, 14, "#c9cede")
        pix.rect(img, x + 1, 36, 7, 5, "#e8ecff")
        pix.rect(img, x + 3, 37, 2, 2, "#20202c")
    return img


def cow(img, x, y, shades=False):
    c = pix.new(32, 32)
    pix.stamp(c, ["......h..h", "......wwww", "t....wwkwk", ".wwwwwwppp", ".wkkwwwpdp", ".wkkwwkww.", ".wwwwwkww.", ".k.k..k.k."], dict(COW, t="#20202c", h="#ffe9a8"), x, y)
    if shades:
        pix.rect(c, x + 6, y + 2, 5, 2, LINE)
    img.alpha_composite(common.edged(c, LINE))


def ufo(img, x, y, i):
    s = pix.new(32, 32)
    pix.disc(s, x + 10, y + 4, 5, "#8ae8ff")
    pix.rect(s, x + 2, y + 5, 17, 2, "#c9cede")
    pix.rect(s, x, y + 7, 21, 3, "#aab0cc")
    pix.rect(s, x + 4, y + 10, 13, 1, "#7c84a4")
    for k in range(4):
        pix.put(s, x + 3 + k * 5, y + 8, ("#ff4a6a", "#ffd23f", "#5ae06a", "#4ac8ff")[(k + i) % 4])
    img.alpha_composite(common.edged(s, LINE, "#8c9ae0"))


def grass(img):
    pix.rect(img, 1, 28, 30, 3, "#4fbf4a")
    for x in range(2, 30, 3):
        pix.put(img, x, 27, "#4fbf4a")
    pix.rect(img, 1, 31, 30, 1, "#2a6a30")


def timer():
    frames = []
    plan = [(None, 20), (0, 20), (1, 20), (2, 20), (3, 19), (4, 17), (5, 15), (6, 13), (7, 11), (8, None), (9, None)]
    for i, (ship, at) in enumerate(plan):
        img = common.prop()
        grass(img)
        if ship is None:
            common.twinkle(img, [(25, 5)], "#ffd23f")
            cow(img, 10, 20)
        else:
            sx, sy = (5, 0)
            if ship == 0:
                sx, sy = 11, 0
            if ship == 8:
                sx, sy = 5, 1
            if ship == 9:
                sx, sy = 11, 0
            if 1 <= ship <= 7:
                width = min(ship, 3)
                for y in range(11, 28):
                    half = (2 + (y - 11) // 3) * width // 3 + 1
                    for x in range(16 - half, 16 + half):
                        pix.put(img, x, y, pix.rgb("#8affd0" if (y - i * 2) % 5 else "#ffffff", 150))
            ufo(img, sx, sy, i)
            if at is not None:
                cow(img, 10, at + (0 if i != 1 else 0))
            if ship == 8:
                common.twinkle(img, [(5, 18), (27, 20), (16, 16)], "#8affd0")
                pix.stamp(img, ["ww", "ww"], {"w": "#ffffff"}, 15, 3)
            if ship == 9:
                for y in (4, 7, 10):
                    pix.rect(img, 1, y, 8, 1, "#c4ccff")
        frames.append(img)
    img = common.prop()
    face = common.prop()
    pix.stamp(face, [
        "..h..........h..",
        "..hh........hh..",
        "kkkhwwwwwwwwhkkk",
        ".kkkkwwwwwwwwkk.",
        "..kkkkwwwwwwww..",
        "..oooooooooooo..",
        "..oowoo..oowoo..",
        "..ooooo..ooooo..",
        "..wwwwwwwwwwww..",
        ".pppppppppppppp.",
        "ppddpppppppddppp",
        "pppppooooooppppp",
        ".pppppppppppppp.",
    ], dict(COW, h="#ffe9a8"), 8, 2)
    img.alpha_composite(common.edged(face, LINE, "#8c9ae0"))
    ufo(img, 5, 18, 2)
    common.twinkle(img, [(3, 4), (28, 6), (3, 14), (29, 14)], "#ffd23f")
    frames.append(img)
    return frames
