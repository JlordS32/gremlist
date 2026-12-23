import pix
from looks import common

THEME = common.theme(
    "Toast",
    "patrick",
    ([20, 27, 20, 17], [6, 8, 6, 13], [8, 29, 8, 11], 6, 4),
    (7, False, 5),
    ("rise", 3),
    ("#fce9b6", "#45260d", "#8d6732", "#c23a2b", "#5a3206", "#3b2417", "#ffeec4", "#5c3a22", "#ffeec4"),
    ("Name this slice", "What's on your plate?", "Crumbs only.", "Eaten", ["Yum!", "Toasted!", "Butter believe it"], "Now toasting", "Butter break"),
)

W, H = 56, 56


def frame(f):
    img = pix.new(W, H)

    def inside(x, y):
        dome = (x - 14) ** 2 + (y - 16) ** 2 <= 14 ** 2 + 8 or (x - (W - 15)) ** 2 + (y - 16) ** 2 <= 14 ** 2 + 8
        crown = 14 <= x <= W - 15 and 3 <= y <= 24
        return dome or crown or pix.rounded(x, y, 3, 16, W - 4, H - 2, 4)

    shape = pix.Shape(W, H, inside)

    def shade(x, y, d):
        if d == 0:
            return "#54280a"
        if d == 1:
            return "#e8a84a" if y < 14 or x < 8 else "#a8601c"
        if d in (2, 3):
            return "#c97f2a" if x < W - 8 and y < H - 6 else "#b26a1e"
        if d == 4:
            return "#eebd66"
        return "#fce9b6"

    shape.paint(img, shade)
    for x, y in ((6, 33), (7, 44), (W - 8, 38), (12, H - 7), (W - 17, H - 8), (13, 7), (W - 12, 9)):
        pix.put(img, x, y, "#e9c577")
        pix.put(img, x + 1, y, "#e9c577")
    drip = [0, 0, 1, 2, 2, 1, 0, 0, 0, 1, 3, 4, 4, 3, 1, 0]
    butter = {}
    for x in range(5, W - 5):
        bottom = 22 + drip[(x - 20) % 16]
        if x in (5, W - 6):
            bottom = 20
        for y in range(7 + (x in (5, W - 6)), bottom + 1):
            butter[(x, y)] = bottom
    for (x, y), bottom in butter.items():
        edge = any((x + dx, y + dy) not in butter for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)))
        c = "#ffdc4a"
        if y <= 9:
            c = "#fff09a"
        if y >= bottom - 1:
            c = "#f2b824"
        if edge:
            c = "#b9781a"
        pix.put(img, x, y, c)
    for x in range(10, W - 10):
        if (x - 20) % 16 in (2, 3, 4):
            pix.put(img, x, 9, "#fffbe0")
    shine = f % 6
    for x, y in ((8 + shine, 11), (7 + shine, 12)):
        pix.put(img, x, y, "#fffbe0")
    jam = {"o": "#6e0f22", "r": "#d4233f", "d": "#a3152f", "s": "#ff9aa8", "k": "#ffd27a"}
    sag = 1 if f in (3, 4, 5) else 0
    pix.stamp(img, [
        ".......ooooo....",
        "....ooorrrrroo..",
        "..oorrssrrrrrro.",
        ".orrrsrrrkrrrrro",
        "orrrrrrrrrrrrrdo",
        "orrkrrrrrrrkrddo",
        ".orrrrrrrrrrddo.",
        "..oodrrrrrdddo..",
        "....ooddddooo...",
        "......oooo......",
    ], jam, W - 17, H - 12)
    pix.stamp(img, ["ordo", "orro", ".oo."] if sag else ["orro", ".oo."], jam, W - 8, H - 4 - sag)
    return img


BODY = [
    "...yyyyyyyyyy...",
    "..yhhhhhhhhhyd..",
    "..yhhyyyyyyyyd..",
    "..yhyyyyyyyyyd..",
    "..yyyyyyyyyyyd..",
    "..yyykyyyykyyd..",
    "..yyykyyyykyyd..",
    "..yppyymmyyppd..",
    ".yyyyyyyyyyyydd.",
    "yyyyyyyyyyyyyddd",
    ".dddddddddddddd.",
]


def critter():
    pal = {"y": "#ffdc4a", "h": "#fff6b8", "d": "#e0a11c", "k": "#4a2408", "p": "#ff8a6a", "m": "#7a2a1a", "a": "#b9781a", "w": "#ffffff", "t": "#ff6a78"}
    blink = BODY[:5] + ["..yyyyyyyyyyyd..", "..yykkyyyykkyd.."] + BODY[7:]
    melt = BODY[:8] + ["yyyyyyyyyyyyydd.", "yyyyyyyyyyyyyddd", "dddddddddddddddd"]
    yay = BODY[:4] + ["a.yyyyyyyyyyyd.a", "a.yykyyyyykyyd.a", "a.ykykyyykykyd.a", "aappymmmmmyppdaa", ".yyyymtttmyyydd.", "yyyyyymmmyyyyddd", ".dddddddddddddd."]
    legs = {"stand": ["a....a", "aa...aa"], "a": ["a......a", "aa.....aa"], "b": [".aa.aa.", ".aa.aa."], "c": ["..a..a..", "..aa.aa."]}
    return common.walker(
        (18, 18), {"a": BODY, "blink": blink, "melt": melt, "yay": yay}, legs, pal, "#5a2c08",
        [("a", "stand", 0, 0), ("melt", "stand", 0, 0), ("a", "stand", 0, 0), ("blink", "stand", 0, 0)],
        [("a", "a", 0, 0), ("a", "stand", 0, -1), ("a", "b", 0, 0), ("a", "c", 0, -1)],
        [("yay", "stand", 0, -1), ("yay", "a", 0, -4)],
    )


def tick():
    box = pix.new(11, 11)
    pix.stamp(box, [
        "...........",
        "..ooo.ooo..",
        ".occcocccO.",
        "occcccccccO",
        "occcccccccO",
        ".occcccccO.",
        ".occcccccO.",
        ".occcccccO.",
        ".occcccccO.",
        ".occcccccO.",
        "..OOOOOOO..",
    ], {"o": "#8a4a12", "O": "#8a4a12", "c": "#fff6d8"}, 0, 0)
    g = {"o": "#8a4a12", "c": "#fff6d8", "y": "#ffdc4a", "h": "#fff6b8", "r": "#d4233f", "d": "#8a1228", "s": "#ff9aa8", "t": "#e9b05a"}
    frames = [box.copy()]
    for rows in (
        [".....", ".dd..", ".drd.", "..d.."],
        ["..ddd..", ".drsrd.", "ddrrrdd", ".drrrd.", "..ddd.."],
        [".dd.dd.", "drsdrrd", "drrrrrd", "drrrrrd", ".drrrd.", "..drd..", "...d..."],
        [".dd.dd.", "drsdrrd", "dsrrrrd", "drrrrrd", ".drrrd.", "..drd..", "...d..."],
    ):
        img = box.copy()
        art = pix.sprite(rows, g)
        img.alpha_composite(art, ((11 - art.width) // 2, (13 - art.height) // 2))
        frames.append(img)
    for x, y in ((0, 2), (10, 1), (0, 9), (10, 8)):
        pix.put(frames[3], x, y, "#f2a01c")
    return frames


def burst():
    g = {"o": "#8a4a12", "c": "#eebd66", "l": "#fce9b6", "r": "#d4233f", "y": "#ffdc4a", "s": "#ff9aa8"}
    return common.sprites([[".oo.", "olco", "occo", ".oo."], ["oo.", "olo", ".oo"], ["..r..", ".rsr.", "rrrrr", ".rrr."], [".y.", "yyy", "yyy", ".y."]], g)


def drift():
    g = {"a": "#e6c67c", "b": "#f0d694"}
    steam = [".a..", "..a.", "..a.", ".a..", "a...", "a...", ".a..", "..a."]
    steam_b = ["..b.", ".b..", "b...", "b...", ".b..", "..b.", "..b.", ".b.."]
    heart = [".a.a.", "aaaaa", ".aaa.", "..a.."]
    return common.sprites([steam, steam_b, heart], g)


def sky():
    img = pix.new(48, 48, "#3b2417")
    for x in range(48):
        for y in range(48):
            if (x // 12 + y // 12) % 2:
                pix.put(img, x, y, "#432a1b")
    for x in (6, 30):
        for y in (6, 30):
            pix.stamp(img, [".b.", "bbb", ".b."], {"b": "#56382a"}, x - 1, y - 1)
    return img


def horizon():
    img = pix.new(160, 56)
    pix.rect(img, 0, 44, 160, 2, "#c98a4a")
    pix.rect(img, 0, 46, 160, 10, "#8a5428")
    for x in range(0, 160, 32):
        pix.rect(img, x + 6, 49, 14, 1, "#73431e")
        pix.rect(img, x + 18, 53, 10, 1, "#73431e")
    for x in range(160):
        if x % 8 < 4:
            pix.rect(img, x, 46, 1, 3, "#d4233f")
        else:
            pix.rect(img, x, 46, 1, 3, "#fff0d0")
    mug = pix.new(20, 20)
    pix.rect(mug, 2, 4, 13, 14, "#4fa6c9")
    pix.rect(mug, 2, 4, 2, 14, "#8fd0e8")
    pix.rect(mug, 12, 4, 3, 14, "#2f7a9c")
    pix.rect(mug, 2, 4, 13, 2, "#5a2c0c")
    for x, y in ((15, 7), (16, 7), (17, 8), (17, 9), (17, 10), (17, 11), (16, 12), (15, 12)):
        pix.put(mug, x, y, "#4fa6c9")
    pix.stamp(mug, ["w...w", ".....", "w.w.w"], {"w": "#ffffff"}, 5, 9)
    pix.paste(img, pix.outline(mug, "#1a0e08"), 14, 27)
    for x, y in ((19, 18), (20, 19), (20, 20), (19, 21), (19, 22), (24, 20), (23, 21), (23, 22), (24, 23), (24, 24)):
        pix.put(img, x, y, "#a8826a")
    jar = pix.new(18, 22)
    pix.rect(jar, 2, 6, 14, 14, "#c41f3a")
    pix.rect(jar, 2, 6, 2, 14, "#ff7a8c")
    pix.rect(jar, 13, 6, 3, 14, "#8a1228")
    pix.rect(jar, 3, 2, 12, 4, "#e8c060")
    for x in range(3, 15, 2):
        pix.rect(jar, x, 2, 1, 4, "#d4233f")
    pix.rect(jar, 5, 10, 8, 6, "#fff0d0")
    pix.stamp(jar, [".r.r.", "rrrrr", ".rrr.", "..r.."], {"r": "#d4233f"}, 6, 11)
    pix.paste(img, pix.outline(jar, "#1a0e08"), 82, 25)
    plate = [
        "..........yyyyyy..........",
        "........wwyoooywww........",
        "......wwwwyoooywwwww......",
        ".....wwwwwwyyywwwwwww.....",
        "pppppppppppppppppppppppppp",
        ".qqqqqqqqqqqqqqqqqqqqqqqq.",
        "....qqqqqqqqqqqqqqqqqq....",
    ]
    pix.stamp(img, plate, {"w": "#ffffff", "y": "#f2a01c", "o": "#ffd23f", "p": "#c8dce8", "q": "#8aa8bc"}, 46, 39)
    loaf = pix.new(28, 22)
    for i in range(3):
        x = 2 + i * 8
        pix.rect(loaf, x, 6, 9, 14, "#a8601c")
        pix.disc(loaf, x + 4, 6, 4, "#a8601c")
        pix.rect(loaf, x + 2, 7, 5, 11, "#fce9b6")
        pix.disc(loaf, x + 4, 7, 2, "#fce9b6")
    pix.paste(img, pix.outline(loaf, "#1a0e08"), 116, 25)
    return img


SLICE = [
    "..oooooooooo..",
    ".occcccccccco.",
    "occcccccccccco",
    "occcccccccccco",
    ".occcccccccco.",
    ".occcccccccco.",
    ".occcccccccco.",
    ".occcccccccco.",
    ".occcccccccco.",
    ".occcccccccco.",
    ".oooooooooooo.",
]


def timer():
    line = "#3a1c06"
    crumbs = ["#fffdf2", "#fff3cf", "#fce29a", "#f6cc6a", "#e9ae48", "#d99034", "#c27426", "#a85c1c"]
    crusts = ["#e0b870", "#d8a85c", "#cc9446", "#bc7e32", "#aa6a26", "#98581e", "#854816", "#723a10"]
    frames = []
    for i in range(9):
        k = min(i, 7)
        img = common.prop()
        bread = common.prop()
        y = 6 if i < 8 else 0
        pix.stamp(bread, SLICE, {"o": crusts[k] if i < 8 else "#8a4a12", "c": crumbs[k] if i < 8 else "#eea73c"}, 8, y)
        if i == 8:
            pix.stamp(bread, [".k....k.", "k.k..k.k", "........", "p.kkkk.p", "...ktk..", "....k..."], {"k": "#4a2408", "p": "#ff7a5a", "t": "#ff6a78"}, 11, y + 2)
        img.alpha_composite(common.edged(bread, line))
        box = common.prop()
        pix.rect(box, 3, 14, 25, 15, "#c4ccd8")
        for x in (3, 27):
            pix.put(box, x, 14, pix.CLEAR)
            pix.put(box, x, 28, pix.CLEAR)
        pix.rect(box, 5, 15, 21, 1, "#ffffff")
        pix.rect(box, 5, 16, 2, 10, "#eef2f8")
        pix.rect(box, 23, 16, 4, 12, "#8d97ac")
        pix.rect(box, 6, 14, 19, 1, "#4a4458")
        pix.rect(box, 5, 29, 4, 2, "#5c3a22")
        pix.rect(box, 22, 29, 4, 2, "#5c3a22")
        lever = 16 + k if i < 8 else 15
        pix.rect(box, 24, 16, 2, 11, "#4a4458")
        pix.rect(box, 27, lever, 4, 3, "#d4233f")
        for n in range(7):
            pix.rect(box, 7 + n * 2, 24, 1, 2, "#ff7a1a" if i < 8 and n <= k - 1 else "#8d97ac")
        img.alpha_composite(common.edged(box, line))
        if 0 < i < 8:
            pix.rect(img, 8, 13, 14, 1, "#ff9a2a" if i % 2 else "#ff5a2a")
            for x in (4, 26)[: 1 + (i > 3)]:
                pix.stamp(img, [".s", "s.", "s.", ".s", ".s", "s."], {"s": "#b98a50"}, x, 4 + i % 2)
        if i == 8:
            common.twinkle(img, [(3, 4), (28, 3), (2, 11), (29, 10)], "#f2a01c", "#c23a2b")
        frames.append(img)
    return frames
