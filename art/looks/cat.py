import pix
from looks import common

THEME = common.theme(
    "Cat",
    "jersey",
    ([20, 36, 20, 24], [8, 16, 12, 13], [9, 37, 15, 13], 8, 5),
    (10, False, 5),
    ("drift", 3),
    ("#fff1e0", "#35222e", "#93707a", "#e8557e", "#ffe3ec", "#2a2238", "#f8ecff", "#43365a", "#f8ecff"),
    ("Name this nap spot", "Hooman, do what?", "Time for a nap.", "Knocked off", ["Purrfect!", "Meow!", "Yeet!"], "Hooman works", "Mandatory nap"),
)

W, H = 56, 68
FUR = {"line": "#120e19", "fur": "#37304a", "light": "#584c72", "dark": "#262035", "pink": "#ff8fab", "white": "#f4eef8"}
RIGHT = W - 7


def frame(f):
    img = pix.new(W, H)
    twitch = 1 if f == 5 else 0

    def ear(x, y, cx, tip):
        return tip <= y <= 16 and abs(x - cx) <= (y - tip) * 0.75 + 0.5

    def inside(x, y):
        head = pix.rounded(x, y, 1, 10, RIGHT, H - 6, 9)
        return head or ear(x, y, 9, 1) or ear(x, y, RIGHT - 8, 1 + twitch)

    shape = pix.Shape(W, H, inside)

    def paper(x, y):
        return pix.rounded(x, y, 6, 30, RIGHT - 5, H - 11, 4)

    def shade(x, y, d):
        if d == 0:
            return FUR["line"]
        if paper(x, y):
            return "#fff1e0"
        if paper(x - 1, y) or paper(x + 1, y) or paper(x, y - 1) or paper(x, y + 1):
            return FUR["line"]
        if d == 1 and (y < 30 or x < 5):
            return FUR["light"]
        if x > RIGHT - 3 or y > H - 8:
            return FUR["dark"]
        return FUR["fur"]

    shape.paint(img, shade)
    for cx, tip in ((9, 1), (RIGHT - 8, 1 + twitch)):
        for y in range(tip + 4, 13):
            for x in range(W):
                if abs(x - cx) <= (y - tip - 4) * 0.55:
                    pix.put(img, x, y, "#d95f86" if x > cx else FUR["pink"])
    for x in range(21, RIGHT - 20):
        u = (x - 20) % 16
        if u in (3, 4, 11, 12):
            pix.rect(img, x, 11, 1, 3 if u in (3, 12) else 2, FUR["light"])
    paw = {"o": FUR["line"], "w": FUR["white"], "s": "#c4b8d4", "p": FUR["pink"]}
    for x, lift in ((7, 1 if f == 2 else 0), (W - 19, 1 if f == 6 else 0)):
        pix.stamp(img, [
            ".ooooooooo.",
            "owwwwwwwwso",
            "owwwwwwwwso",
            "owwowwowwso",
            "owwowwowsso",
            ".oo.oo.ooo.",
        ], paw, x, 29 - lift)
    spine = []
    swing = [0, 1, 2, 3, 3, 2, 1, 0][f]
    for i in range(48):
        t = i / 47
        x = (1 - t) ** 2 * 44 + 2 * (1 - t) * t * 61 + t * t * (52 + swing * 0.7)
        y = (1 - t) ** 2 * (H - 8) + 2 * (1 - t) * t * (H - 2) + t * t * (H - 19)
        spine.append((int(round(x)), min(H - 4, int(round(y))), t))
    tail = pix.new(W, H)
    for x, y, t in spine:
        pix.disc(tail, x, y, 2, FUR["white"] if t > 0.82 else FUR["fur"])
    img.alpha_composite(pix.outline(tail, FUR["line"]))
    return img


HEAD = [
    "...........o...o.",
    "..........opo.opo",
    "..t.......oooooao",
    ".tt.......oooooao",
    ".t........owkowko",
    ".o........ookoooo",
    ".o........wwwpwww",
    ".oo.......owwmwwo",
    "..ooaooaoooowwwo.",
    "..oaooaooaoooooo.",
    "..oooooooooooooo.",
    "..dooooooooooood.",
]


def critter():
    pal = {"o": "#f29a3e", "a": "#c96a1e", "d": "#c96a1e", "t": "#f29a3e", "w": "#fff4e4", "k": "#1c1020", "p": "#ff6f94", "m": "#8a3a3a", "c": "#7fd0e8", "h": "#ffffff"}
    blink = HEAD[:4] + [".t........oooooao", ".o........okkokko"] + HEAD[6:]
    flick = HEAD[:2] + ["tt........oooooao", "..t.......oooooao"] + HEAD[4:]
    happy = HEAD[:4] + [".t........okookooo"[:17], ".o........kokokoko"[:17]] + HEAD[6:]
    legs = {"stand": [".oo.oo...oo.oo.", ".ww.ww...ww.ww."], "a": ["oo...oo.oo...oo", "ww...ww.ww...ww"], "b": ["..oooo.....oooo", "..wwww.....wwww"], "c": ["...oo.oo.oo.oo.", "...ww.ww.ww.ww."]}
    frames = common.walker(
        (23, 20), {"a": HEAD, "blink": blink, "flick": flick, "happy": happy}, legs, pal, "#3a1a10",
        [("a", "stand", -1, 0), ("flick", "stand", -1, 0), ("a", "stand", -1, 0), ("blink", "stand", -1, 0)],
        [("a", "a", -1, 0), ("a", "stand", -1, -1), ("a", "b", -1, 0), ("a", "c", -1, -1)],
        [("happy", "stand", -2, 0), ("happy", "stand", -2, 0), ("happy", "a", -2, -2)],
    )
    cup = pix.outline(pix.sprite([".......", ".hhhhh.", ".cccccc", ".chccc.", ".cccccc", ".ccccc.", "......."], pal), "#14303a")
    for i, (x, y, turn) in enumerate(((16, 12, 0), (17, 7, -35), (17, 1, -100))):
        frames["cheer"][i].alpha_composite(cup.rotate(turn), (x, y))
    return frames


def tick():
    box = pix.new(11, 11)
    pix.stamp(box, [
        "...........",
        ".o.......o.",
        ".oo.....oo.",
        ".o.ooooo.o.",
        ".o.......o.",
        "o.........o",
        "o.........o",
        "o.........o",
        ".o.......o.",
        "..ooooooo..",
        "...........",
    ], {"o": "#8a6272"}, 0, 0)
    pal = {"o": "#35222e", "f": "#f29a3e", "p": "#ff8fab", "w": "#ffffff"}
    face = [
        ".o.......o.",
        ".oo.....oo.",
        ".ofooooofo.",
        ".offfffffo.",
        "offfffffffo",
        "ofoofffoofo",
        "offffpffffo",
        ".ofwwowwfo.",
        "..ooooooo..",
    ]
    frames = [box.copy()]
    for rows in (["..p..", ".ppp.", "..p.."], [".p.p.p.", ".......", "..ppp..", ".ppppp.", ".ppppp."], [".pp.pp.", ".pp.pp.", "p.....p", "p.ppp.p", ".ppppp.", ".ppppp.", "..p.p.."]):
        img = box.copy()
        art = pix.sprite(rows, pal)
        img.alpha_composite(art, ((11 - art.width) // 2, (13 - art.height) // 2))
        frames.append(img)
    done = pix.new(11, 11)
    pix.stamp(done, face, pal, 0, 1)
    frames.append(done)
    return frames


def burst():
    g = {"p": "#ff6f94", "o": "#f29a3e", "c": "#7fd0e8", "w": "#ffffff"}
    return common.sprites([[".p.p.", "p.p.p", ".....", ".ppp.", ".ppp."], [".p.p.", "ppppp", "ppppp", ".ppp.", "..p.."], ["o...", "oo..", ".oo.", "..oo"], ["cc..", "cwc.", ".cc."]], g)


def drift():
    g = {"a": "#e8b4c4", "b": "#d8b0d8", "y": "#e8c088"}
    fish = ["...aaa..a", ".aa.aaaaa", "aaaaaaaa.", ".aaaaaaaa", "...aaa..a"]
    yarn = [".bbb.", "bb.bb", "b.b.b", "bb.bb", ".bbb.b"]
    paw = [".y.y.", "y.y.y", ".....", ".yyy.", ".yyy."]
    return common.sprites([fish, yarn, paw], g)


def sky():
    img = pix.new(64, 64, "#2a2238")
    pix.scatter(img, 51, 10, "#55466e")
    for x, y in ((10, 14), (20, 8), (42, 46), (52, 40)):
        pix.stamp(img, [".p.p.", "p...p", ".....", ".ppp.", ".ppp."], {"p": "#3a3050"}, x, y)
    return img


def horizon():
    img = pix.new(160, 56)
    pix.disc(img, 30, 16, 11, "#ffe9b8")
    pix.disc(img, 36, 12, 9, pix.CLEAR)
    for x, y, w, c in ((0, 36, 34, "#3f3356"), (34, 44, 26, "#362b4b"), (60, 32, 30, "#3f3356"), (90, 41, 36, "#362b4b"), (126, 36, 34, "#3f3356")):
        pix.rect(img, x, y, w, 56 - y, c)
        pix.rect(img, x, y, w, 2, "#6a5688")
        if x + w < 160:
            pix.rect(img, x + w - 1, y + 2, 1, 56 - y, "#2a2038")
        for i in range(x + 4, x + w - 5, 9):
            for j in range(y + 6, 54, 8):
                pix.rect(img, i, j, 3, 4, "#ffd27a" if (i + j) % 4 == 0 else "#241c34")
    pix.rect(img, 66, 24, 6, 8, "#362b4b")
    pix.rect(img, 65, 23, 8, 2, "#6a5688")
    cat = ["k...k.....", "kkkkk.....", "kykyk.....", "kkkkk.....", ".kkk......", ".kkkk.....", "kkkkkk....", "kkkkkkk...", "kkkkkkk.kk", "kkkkkkkkk."]
    pix.stamp(img, cat, {"k": "#14101e", "y": "#ffe14a"}, 76, 22)
    pix.stamp(img, ["a.....a", ".a...a.", "..aaa..", "...a...", "...a...", "...a..."], {"a": "#6a5688"}, 104, 35)
    return img


def timer():
    line = "#35222e"
    wool, shade, light = "#ff6f94", "#c9466e", "#ffb3c6"
    frames = []
    kitten = critter()
    for i in range(8):
        img = common.prop()
        r = [11, 10, 9, 8, 7, 5, 4, 2][i]
        cx, cy = 3 + r + i // 2, 28 - r
        loose = common.prop()
        for n in range(i * 13):
            x = 2 + (n * 5 % 56 if n * 5 % 56 < 28 else 56 - n * 5 % 56)
            pix.put(loose, x, 29 - (n // 11) % 3 + common.wave(n, 7, 1), shade if n % 4 == 0 else wool)
            pix.put(loose, x, 30 - (n // 11) % 3, wool)
        img.alpha_composite(loose)
        ball = common.prop()
        pix.disc(ball, cx, cy, r, wool)
        for x in range(32):
            for y in range(32):
                if ball.getpixel((x, y))[3]:
                    if (x + y + i) % 5 == 0:
                        pix.put(ball, x, y, shade)
                    if (x - y) % 6 == 0 and x < cx and y < cy:
                        pix.put(ball, x, y, light)
        img.alpha_composite(common.edged(ball, line))
        if i:
            img.alpha_composite(kitten["idle"][(3, 0, 1)[i % 3]].transpose(0), (10, 11))
        frames.append(img)
    img = common.prop()
    nest = common.prop()
    for n in range(60):
        x = 3 + (n * 7 % 52 if n * 7 % 52 < 26 else 52 - n * 7 % 52)
        pix.rect(nest, x, 26 + n % 4, 2, 2, wool if n % 3 else shade)
    img.alpha_composite(common.edged(nest, line))
    loaf = common.prop()
    pix.stamp(loaf, [
        "..o.....o..............",
        ".opo...opo.............",
        ".ooooooooo..aoaoa......",
        "oooooooooooooaoaooo....",
        "ooooooooooooooooooooo..",
        "okkooookkooooooooooooo.",
        "ooooooooooooooooooooooo",
        "oowwwpwwwoooooooooooooo",
        ".owwwwwwoooooooooooooo.",
        "..oooooooaaoaaoaaoaaoo.",
        "...wwwooooooooooooooo..",
    ], {"o": "#f29a3e", "a": "#c96a1e", "w": "#fff4e4", "k": "#1c1020", "p": "#ff6f94"}, 4, 15)
    img.alpha_composite(common.edged(loaf, "#3a1a10"))
    for rows, x, y in ((["zzzzz", "...z.", "..z..", ".z...", "zzzzz"], 24, 2), (["zzzz", "..z.", ".z..", "zzzz"], 18, 8), (["zzz", ".z.", "zzz"], 14, 13)):
        pix.stamp(img, rows, {"z": "#6a4aa8"}, x, y)
    frames.append(img)
    return frames
