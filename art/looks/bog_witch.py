import pix
from looks import common

THEME = common.theme(
    "Bog Witch",
    "jersey",
    ([20, 35, 20, 20], [8, 16, 8, 12], [9, 33, 9, 18], 8, 7),
    (2, False, 6),
    ("rise", 7),
    ("#e9f0c8", "#1c2a14", "#55663a", "#7b2fa8", "#d8ff8a", "#12201c", "#e6ffc4", "#2a1c38", "#eadcff"),
    ("Name this brew", "What goes in the pot?", "The pot is empty. Ribbit.", "Boiled", ["Hex yeah", "Toad-ally", "Double bubble", "Eye of done"], "Brewing", "Lick a toad"),
)
THEME["unlock"] = 10

W, H = 56, 71
LINE = "#0d1208"
GOO = {"h": "#e4ff7a", "g": "#8fdc2f", "d": "#4f8f1c"}


def frame(f):
    img = pix.new(W, H)
    base = H - 19
    pix.rect(img, 2, 12, W - 4, H - 22, "#2d2838")
    pix.rect(img, 3, 13, 2, H - 26, "#514a66")
    pix.rect(img, 6, 29, W - 12, base - 26, LINE)
    pix.rect(img, 7, 30, W - 14, base - 28, "#e9f0c8")
    pix.rect(img, 0, 13, W, 16, LINE)
    pix.rect(img, 1, 14, W - 2, 14, "#3d3650")
    pix.rect(img, 1, 14, W - 2, 1, "#766d92")
    pix.rect(img, 1, 27, W - 2, 1, "#211c2c")
    for x in (3, W - 6):
        pix.rect(img, x, 20, 3, 3, "#766d92")
        pix.put(img, x, 20, "#b7aed2")
    for x in range(W):
        lift = (2, 3, 3, 2, 1, 0, 0, 1)[(x + f) % 8]
        for y in range(9 + lift, 14):
            pix.put(img, x, y, GOO["h"] if y == 9 + lift else GOO["g"] if y < 13 else GOO["d"])
        pix.put(img, x, 8 + lift, LINE)
    for x, at, r in ((5, 0, 3), (13, 3, 2), (W - 7, 5, 3), (W - 16, 2, 2)):
        age = (f + at) % 8
        if age < 6:
            y = 9 - age // 2
            pix.disc(img, x, y, min(r, 1 + age // 2), LINE)
            pix.disc(img, x, y, min(r, 1 + age // 2) - 1, GOO["g"])
            pix.put(img, x - 1, y - 1, GOO["h"])
        else:
            for dx, dy in ((-3, -1), (0, -3), (3, -1)):
                pix.put(img, x + dx, 7 + dy, GOO["h"])
    eye = ["..oooo..", ".oyyyyo.", "oywyyyyo", "oyyykkyo", "oyyykkyo", ".oyyyyo.", "..oooo.."]
    if f == 5:
        eye = ["........", "........", "........", "oooooooo", ".o.oo.o.", "........", "........"]
    pal = {"o": LINE, "y": "#ffd23f", "w": "#ffffff", "k": "#140a0a"}
    pix.stamp(img, eye, pal, 9, 0)
    pix.stamp(img, eye, pal, W - 17, 0)
    for x, length in ((8, 2 + f // 3), (W - 12, 4 - f // 3)):
        pix.rect(img, x - 1, 29, 4, length, LINE)
        pix.rect(img, x, 28, 2, length, GOO["g"])
        pix.put(img, x, 28 + length - 1, GOO["h"])
    for y in range(30, base):
        k = y % 16
        if k in (2, 3):
            pix.rect(img, 1, y, 3, 1, GOO["d"])
        if k in (10, 11):
            pix.rect(img, W - 4, y, 3, 1, GOO["d"])
    pix.rect(img, 1, base + 2, W - 2, 11, LINE)
    pix.rect(img, 2, base + 2, W - 4, 9, "#3d3650")
    pix.rect(img, 2, base + 2, W - 4, 1, "#766d92")
    for i in range(W // 8):
        x = i * 8 + 1
        tall = (6, 8, 5, 7)[(f + i * 2) % 4]
        for k in range(tall):
            half = (0, 0, 1, 1, 2, 2, 3, 3)[k + 8 - tall]
            sway = ((f + i) % 3 - 1) if k < 2 else 0
            pix.rect(img, x + 3 - half + sway, H - 1 - tall + k, 2 * half + 1, 1, "#ff6a1f")
        pix.rect(img, x + 2, H - 4, 3, 3, "#ffd23f")
    pix.rect(img, 0, H - 2, W, 2, "#5a3018")
    for x, y in ((0, 0), (1, 0)):
        pix.rect(img, x, H - 11, 1, 1, pix.CLEAR)
    pix.rect(img, 0, H - 9, 1, 7, pix.CLEAR)
    return img


HAT = [
    "..........oo....",
    "........oovvo...",
    ".......ovvvoo...",
    "......ovvvvo....",
    "......ovvvvvo...",
    ".....ovvvvvvvo..",
    ".....obbyybbbo..",
    "..ooovvvvvvvvoo.",
    ".ovvvvvvvvvvvvvo",
]
HEAD = [
    "....ggggggggg...",
    "...gwwgggwwgg...",
    "...gwkgggwkgg...",
    "...ggggdggggg...",
    "...gmmmmmmmmg...",
    "....ggggdggg....",
    "...ppvvvvvvpp...",
    "..gppvvyyvvppg..",
    "..g.vvvvvvvv.g..",
    "...vvvvvvvvvv...",
]


def critter():
    pal = {"o": LINE, "v": "#7b2fa8", "b": "#4a1a68", "y": "#ffd23f", "g": "#7ccf3a", "d": "#3f7f22", "w": "#ffffff", "k": "#140a0a", "m": "#8a2a3a", "p": "#a455d0"}
    idle = HAT + HEAD
    blink = HAT + HEAD[:1] + ["...ggggggggggg..", "...gddgggddgg..."] + HEAD[3:]
    cast = HAT + HEAD[:4] + ["...gmmmkkmmmg...", "....ggmkkmgg...."] + HEAD[6:]
    legs = {"stand": ["..gg....gg..", ".ggg....ggg."], "a": [".gg......gg.", "ggg......ggg"], "b": ["...gg..gg...", "..ggg..ggg.."]}
    frames = common.walker(
        (22, 25), {"a": idle, "blink": blink, "cast": cast}, legs, pal, LINE,
        [("a", "stand", 0, 0), ("a", "stand", 0, 0), ("blink", "stand", 0, 0)],
        [("a", "a", 0, 0), ("a", "stand", 0, -2), ("a", "b", 0, -3), ("a", "stand", 0, -1)],
        [("cast", "stand", 0, 0), ("cast", "a", 0, -3)],
    )
    for i, img in enumerate(frames["cheer"]):
        common.twinkle(img, [(2, 6 + i * 5), (19, 12 - i * 6)], "#8fdc2f", "#ffffff")
    return frames


def tick():
    box = pix.new(11, 11)
    pix.stamp(box, ["..ooooooo..", ".o.......o.", "ooooooooooo", ".o.......o.", "o.........o", "o.........o", "o.........o", ".o.......o.", "..ooooooo..", "..o.....o..", "..........."], {"o": "#5f8226"}, 0, 0)
    pal = {"o": LINE, "g": "#8fdc2f", "h": "#e4ff7a", "c": "#3d3650", "w": "#ffffff", "k": "#140a0a"}
    frames = [box.copy()]
    for rows in (
        [".........", ".........", ".........", ".........", ".ggggggg.", ".ggghggg.", "..ggggg.."],
        [".........", ".........", "..h...h..", "ggghgghgg", "ggggggggg", ".ggghggg.", "..ggggg.."],
        ["...ooo...", "h.ogggo.h", ".owkgwko.", "ogggggggo", "ohgggggho", ".ggghggg.", "..ggggg.."],
        [".........", "..oo.oo..", ".owko.wko", ".ogggggo.", "ogooooogo", ".oghhhgo.", "..ooooo.."],
    ):
        img = box.copy()
        pix.stamp(img, rows, pal, 1, 2)
        frames.append(img)
    return frames


def burst():
    g = {"o": LINE, "g": "#8fdc2f", "h": "#e4ff7a", "w": "#ffffff", "v": "#a455d0"}
    return common.sprites([[".ooo.", "ohwgo", "ogggo", "ogggo", ".ooo."], ["..v..", ".vvv.", "vvwvv", ".vvv.", "..v.."], ["oo.oo", "owowo", "ogggo", "ogggo", ".ooo."]], g)


def drift():
    g = {"o": "#5f9a2a", "w": "#c8f06a", "v": "#9a5ac0"}
    return common.sprites([[".ooo.", "ow..o", "o...o", "o...o", ".ooo."], [".....", "..o..", ".owo.", "..o..", "....."], [".v.v.", "vvvvv", ".vvv.", "..v..", "....."]], g)


def sky():
    img = pix.new(64, 64, "#12201c")
    pix.scatter(img, 31, 20, "#27403a")
    pix.scatter(img, 32, 5, "#8fdc2f")
    pix.scatter(img, 33, 3, "#4f7a58", ((0, 0), (1, 0), (0, 1), (1, 1)))
    return img


def horizon():
    img = pix.new(160, 56)
    pix.disc(img, 30, 16, 11, "#e4ff7a")
    pix.disc(img, 35, 13, 10, "#12201c")
    pix.ridge(img, 36, 5, 2, "#1c3029", "#35564a", 1.3)
    hut = ["........oo........", ".......oooo.......", "......oooooo......", "....oooooooooo....", "..oooooooooooooo..", "....oooooooooo....", "....ooyyooooyo....", "....ooyyooooyo....", "....oooooooooo....", ".....o......o.....", "....oo.....oo.....", "...oo.o...o.oo...."]
    pix.stamp(img, hut, {"o": "#070d0a", "y": "#ffd23f"}, 100, 26)
    pix.rect(img, 0, 44, 160, 12, "#1f4a30")
    for x in range(160):
        if x % 16 < 9:
            pix.put(img, x, 46 + (x // 16) % 3 * 3, "#5f9a4a")
    for x in (8, 46, 72, 138):
        pix.rect(img, x, 36, 1, 12, "#0a140e")
        pix.rect(img, x - 1, 37, 3, 5, "#6a4020")
    for x, y in ((24, 49), (62, 52), (90, 48), (150, 51)):
        pix.stamp(img, ["..ggg..", "ggggggg", ".ggggg."], {"g": "#3f7f3a"}, x, y)
    pix.stamp(img, ["y.y", "..."], {"y": "#ffd23f"}, 63, 50)
    return img


def timer():
    frames = []
    brews = ["#3f7fa8", "#3f7fa8", "#3a9a80", "#4fae4a", "#4fae4a", "#8fdc2f", "#c8e62f", "#ffb01f", "#ff6a4a", "#e8418f", "#b455e0"]
    things = [
        [".ooo.", "owwwo", "owkwo", "owwwo", ".ooo."],
        [".ooo.", "orwro", "ooooo", ".oso.", ".ooo."],
        ["ooo..", "obbo.", "obbo.", "obbbo", "ooooo"],
        ["o.o.o", "ogggo", ".ogo.", ".ogo.", "..o.."],
    ]
    pal = {"o": LINE, "w": "#ffffff", "k": "#140a0a", "r": "#e8414f", "s": "#fff1d0", "b": "#8a5226", "g": "#c9a8ff"}
    for i in range(11):
        img = common.prop()
        pot = common.prop()
        brew = brews[i]
        pix.disc(pot, 16, 20, 9, "#3d3650")
        pix.rect(pot, 6, 13, 21, 3, "#514a66")
        pix.rect(pot, 9, 18, 2, 6, "#766d92")
        pix.rect(pot, 8, 28, 3, 2, "#514a66")
        pix.rect(pot, 22, 28, 3, 2, "#514a66")
        pix.rect(pot, 8, 12, 17, 2, brew)
        if i >= 6:
            pix.rect(pot, 7, 16, 2, i - 4, brew)
            pix.rect(pot, 23, 16, 2, i - 5, brew)
        if i >= 8:
            pix.stamp(pot, ["ww..ww", "wk..wk"], {"w": "#ffffff", "k": "#140a0a"}, 13, 19)
            pix.rect(pot, 13, 24, 7, 1 + (i - 8), "#140a0a")
        for k in range(min(i, 7)):
            x = (10, 21, 15, 7, 25, 12, 19)[k]
            y = 10 - ((i * 3 + k * 5) % (3 + min(i, 9)))
            pix.disc(pot, x, y, 1 + (k + i) % 2 * (i > 4), brew)
        img.alpha_composite(common.edged(pot, LINE, "#8c7ab8"))
        if i in (1, 3, 5, 7):
            pix.stamp(img, things[i // 2], pal, 13, 3)
        if i in (2, 4, 6):
            for dx, dy in ((-6, 2), (6, 1), (-3, -2), (4, -3), (0, -5)):
                pix.put(img, 16 + dx, 10 + dy, "#ffffff")
        flame = common.prop()
        for k, x in enumerate((13, 16, 19)):
            tall = 2 + (i + k) % 3 + (i > 7)
            pix.rect(flame, x - 1, 31 - tall, 2, tall, "#ff6a1f")
            pix.put(flame, x, 30, "#ffd23f")
        img.alpha_composite(flame)
        if i == 10:
            common.twinkle(img, [(3, 5), (28, 4), (4, 23), (28, 22), (16, 2)], "#ff9ac0")
        frames.append(img)
    img = common.prop()
    pix.disc(img, 6, 24, 5, "#c9a8ff")
    pix.disc(img, 27, 23, 4, "#c9a8ff")
    pix.disc(img, 11, 27, 3, "#e4dcff")
    pix.disc(img, 22, 27, 4, "#e4dcff")
    frog = common.prop()
    pix.stamp(frog, HAT, {"o": LINE, "v": "#7b2fa8", "b": "#4a1a68", "y": "#ffd23f"}, 8, 1)
    pix.stamp(frog, [
        ".gggg....gggg.",
        "gwwwwg..gwwwwg",
        "gwwkkggggkkwwg",
        "gwwkkggggkkwwg",
        "ggggggggggggg.",
        "gppgmmmmmmgppg",
        "ggggggggggggg.",
        ".ggllllllllgg.",
        "gg.llllllll.gg",
        "ggggg....ggggg",
    ], {"g": "#7ccf3a", "w": "#ffffff", "k": "#140a0a", "m": "#8a2a3a", "p": "#ff9ac0", "l": "#d8f58a"}, 9, 10)
    img.alpha_composite(common.edged(frog, LINE, "#d8ff8a"))
    common.twinkle(img, [(3, 6), (29, 8), (27, 3)], "#ffd23f")
    frames.append(img)
    return frames
