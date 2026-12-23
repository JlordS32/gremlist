import pix
from looks import common

THEME = common.theme(
    "Quest",
    "jersey",
    ([16, 26, 16, 19], [6, 8, 6, 13], [7, 27, 7, 16], 6, 4),
    (5, False, 6),
    ("twinkle", 5),
    ("#1d2a5e", "#f6f3e2", "#9fabdf", "#ffd23f", "#ffe9a8", "#101634", "#f6f3e2", "#2b2350", "#ffe9a8"),
    ("Name your quest", "What is thy next deed?", "The realm is at peace.", "Slain", ["Quest complete!", "+100 XP", "Level up!"], "Into battle", "Rest at the inn"),
)

W, H = 48, 54
BOX_BOTTOM = H - 9


def frame(f):
    img = pix.new(W, H)

    def merlon(x, y):
        return 1 <= y < 6 and 1 <= x <= W - 2 and (x - 16) % 8 < 5 or (x < 7 or x > W - 8) and 0 <= y < 6 and 0 <= x < W

    def tail(x, y):
        return BOX_BOTTOM <= y < H and 6 <= x <= 6 + (H - 1 - y)

    shape = pix.Shape(W, H, lambda x, y: merlon(x, y) or (0 <= x < W and 5 <= y <= BOX_BOTTOM) or tail(x, y))

    def shade(x, y, d):
        if d == 0:
            return "#07070f"
        if y < 6:
            return "#c4c7d6" if y <= 1 or x == 1 else "#8b8fa8"
        if y <= BOX_BOTTOM:
            if y == 6:
                return "#5b5f7a"
            if y < 23:
                if y in (7, 22):
                    return "#ffd23f" if x % 8 else "#fff3b0"
                if y in (8, 21):
                    return "#a8781c"
                return "#6e2a2a" if (y - 9) % 4 < 3 else "#5a1f24"
            if y == 23:
                return "#07070f"
        edge = min(x, W - 1 - x, BOX_BOTTOM - y)
        if y > BOX_BOTTOM:
            return "#f6f3e2"
        if edge in (1, 2):
            return "#f6f3e2" if edge == 1 else "#b9bbd6"
        if edge == 3:
            return "#07070f"
        if y == 24:
            return "#f6f3e2"
        if y == 25:
            return "#07070f"
        return "#1d2a5e"

    shape.paint(img, shade)
    for x in range(8, 12):
        pix.put(img, x, BOX_BOTTOM - 1, "#f6f3e2")
        pix.put(img, x, BOX_BOTTOM - 2, "#f6f3e2")
    gold = {"o": "#07070f", "g": "#ffd23f", "h": "#fff6c2", "d": "#b9861f", "r": "#e8414f", "p": "#ffb0b8"}
    stud = [".ooo.", "ohggo", "ogrdo", "ogddo", ".ooo."]
    glint = [".ooo.", "ohggo", "ogpdo", "ogddo", ".ooo."]
    for i, (x, y) in enumerate(((0, 20), (W - 5, 20), (0, BOX_BOTTOM - 4), (W - 5, BOX_BOTTOM - 4))):
        pix.stamp(img, glint if f == i else stud, gold, x, y)
    for x in (1, W - 6):
        pix.stamp(img, ["kkkkk", "..k..", "..k.."], {"k": "#4a4e68"}, x, 2)
    return img


BODY = [
    ".....rrr........",
    "....rrrrr.......",
    "....r.ooooo.....",
    ".....ohhmmmo....",
    "....ohmmmmmmo...",
    "....ommkkkkkk..w",
    "....ommfffefe..w",
    "....ommfffffp..w",
    "..ccommmffffo..w",
    ".cccsssggggss..w",
    ".ccssyssssssffyy",
    ".ccssyyssssssff.",
    ".cccsssssssss.b.",
    "..ccbbbyybbbb...",
    "..cc.mmmmmmmm...",
]


def critter():
    pal = {"r": "#e8414f", "o": "#4a5070", "h": "#eef2ff", "m": "#aab3cf", "k": "#1a1c30", "f": "#f3c296", "e": "#1a1c30", "p": "#ef8f7a", "c": "#c23440", "s": "#8f9ac0", "g": "#5a648c", "y": "#ffd23f", "w": "#f4f8ff", "b": "#7a4a28"}
    blink = BODY[:6] + ["....ommfffffff.w"] + BODY[7:]
    win = [
        ".....rrr.......w",
        "....rrrrr......w",
        "....r.ooooo....w",
        ".....ohhmmmo...w",
        "....ohmmmmmmo..w",
        "....ommkkkkkk.yy",
        "....ommffkfkf.ff",
        "....ommfffffp.s.",
        "..ccommmfkkfoss.",
        ".cccsssggggsss..",
        ".ccssyssssss....",
        "fccssyysssss....",
        "fccsssssssss....",
        "..ccbbbyybbbb...",
        "..cc.mmmmmmmm...",
    ]
    legs = {
        "stand": ["..mm..mm..", "..bbb.bbb."],
        "a": [".mm....mm.", ".bbb...bbb"],
        "b": ["...mmmm...", "...bbbbb.."],
        "c": ["..mm.mm...", "..bbbbbb.."],
    }
    return common.walker(
        (20, 22), {"a": BODY, "blink": blink, "win": win}, legs, pal, "#0b0b18",
        [("a", "stand", 0, 0), ("a", "stand", 0, 0), ("blink", "stand", 0, 0)],
        [("a", "a", 0, 0), ("a", "c", 0, -1), ("a", "b", 0, 0), ("a", "c", 0, -1)],
        [("win", "stand", 0, 0), ("win", "a", 0, -3)],
    )


def tick():
    g = {"o": "#07070f", "b": "#8a5226", "l": "#b87838", "y": "#ffd23f", "h": "#fff6c2", "d": "#b9861f", "k": "#2a1408"}
    closed = ["...........", "..ooooooo..", ".olllllllo.", "olbbbbbbblo", "oyyyyyyyyyo", "obbbyhybbbo", "obbbydybbbo", "obbbbbbbbbo", "oyyyyyyyyyo", ".ooooooooo.", "..........."]
    crack = ["..ooooooo..", ".olllllllo.", "olbbbbbbblo", "oyyyyyyyyyo", "ohhhhhhhhho", "oyyyyhyyyyo", "obbbydybbbo", "obbbbbbbbbo", "oyyyyyyyyyo", ".ooooooooo.", "..........."]
    burst_open = ["y...ooo...y", "..ooblboo..", ".obbbbbbbo.", "h.ooooooo.h", ".oyhyhyhyo.", "oyhhyyyhhyo", "obbbyhybbbo", "obbbbbbbbbo", "oyyyyyyyyyo", ".ooooooooo.", "..........."]
    coins = ["..ooooooo..", ".obbbbbbbo.", ".ooooooooo.", "...oyo.....", "..oyhyoyo..", "oyyhyyhyhyo", "obbbyhybbbo", "obbbbbbbbbo", "oyyyyyyyyyo", ".ooooooooo.", "..........."]
    done = ["..ooooooo..", ".obbbbbbbo.", ".ooooooooo.", "...........", "..oyyoyyo..", "oyhyyhyyhyo", "obbbyhybbbo", "obbbbbbbbbo", "oyyyyyyyyyo", ".ooooooooo.", "..........."]
    return common.sprites([closed, crack, burst_open, coins, done], g)


def burst():
    g = {"o": "#8a5a10", "y": "#ffd23f", "h": "#fff6c2", "r": "#ff5d6c"}
    return common.sprites([[".ooo.", "oyhyo", "oyhyo", "oyyyo", ".ooo."], ["..o..", ".oho.", ".oho.", ".oyo.", "..o.."], [".r.r.", "rhrrr", "rrrrr", ".rrr.", "..r.."]], g)


def drift():
    g = {"a": "#6e7cc4", "b": "#fff6c2"}
    return common.sprites([[".....", "..a..", ".aaa.", "..a..", "....."], ["..a..", "..a..", "aabaa", "..a..", "..a.."], [".....", ".....", "..a..", ".....", "....."]], g)


def sky():
    img = pix.new(64, 64, "#101634")
    pix.scatter(img, 21, 18, "#39427e")
    pix.scatter(img, 22, 5, "#a9b4f0")
    pix.scatter(img, 23, 2, "#ffe9a8", ((0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)))
    return img


def horizon():
    img = pix.new(192, 64)
    pix.ridge(img, 34, 9, 3, "#232a58", "#4a5592", 0.4)
    stone, light, dark = "#3d4272", "#6a70a8", "#282c52"

    def tower(x, y, w, h):
        pix.rect(img, x, y, w, h, stone)
        pix.rect(img, x, y, 1, h, light)
        pix.rect(img, x + w - 2, y, 2, h, dark)
        for i in range(x, x + w, 4):
            pix.rect(img, i, y - 2, 2, 2, stone)
            pix.put(img, i, y - 2, light)
        pix.rect(img, x + w // 2 - 1, y + 5, 2, 4, "#ffd23f")

    pix.rect(img, 76, 38, 40, 26, stone)
    for i in range(76, 116, 4):
        pix.rect(img, i, 36, 2, 2, stone)
    tower(66, 26, 12, 38)
    tower(114, 26, 12, 38)
    tower(88, 20, 16, 30)
    for i in range(10):
        pix.rect(img, 96 - i, 8 + i, 2 * i, 1, "#a33a48")
        pix.put(img, 96 - i, 8 + i, "#d65a66")
    pix.rect(img, 96, 2, 1, 7, "#c4c7d6")
    pix.stamp(img, ["yyyyy", "yyyy.", "yyyyy"], {"y": "#ffd23f"}, 97, 2)
    pix.rect(img, 92, 46, 8, 12, "#140f24")
    pix.rect(img, 93, 45, 6, 1, "#140f24")
    pix.ridge(img, 56, 3, 2, "#1d3a3a", "#3f7a5a", 2.2)
    pine = ["...g...", "..ggd..", ".gggdd.", "..ggd..", ".gggdd.", "ggggddd", "...t..."]
    for x, y in ((8, 48), (18, 51), (44, 47), (142, 50), (168, 46), (178, 50)):
        pix.stamp(img, pine, {"g": "#2f6a52", "d": "#1e4a40", "t": "#3a2418"}, x, y)
    return img


DRAGON = [
    "..h..............h..",
    "..hh............hh..",
    "..hhh..dddddd..hhh..",
    "...hhddggggggddhh...",
    "....dggggggggggd....",
    "..ddggggggggggggdd..",
    ".dgdggggggggggggdgd.",
    ".dddggggggggggggddd.",
    "....gggggggggggg....",
    "....ggllllllllgg....",
    "....glklllllklgg....",
    "....gllllllllllg....",
    "....dgtdtddtdtgd....",
    ".....dddddddddd.....",
]


def timer():
    line = "#07070f"
    rim = "#8c9ae0"
    pal = {"h": "#ffe9a8", "d": "#a32a3a", "g": "#e8485a", "l": "#ff8a7a", "k": "#3a0a14", "t": "#ffffff"}
    frames = []
    for i in range(8):
        img = common.prop()
        head = common.prop()
        shake = (0, 0, 0, 0, 1, -1, 1, -1)[i]
        pix.stamp(head, DRAGON, pal, 6 + shake, 3)
        eye = ["yy..", "yky.", ".yyy"] if i < 3 else ["....", "kkkk", ".yy."] if i < 6 else ["k.k.", ".k..", "k.k."]
        eyes = {"y": "#ffe14a", "k": "#3a0a14"}
        pix.stamp(head, eye, eyes, 11 + shake - 1, 8)
        pix.stamp(head, [r[::-1] for r in eye], eyes, 18 + shake - 1, 8)
        if i >= 2:
            pix.stamp(head, ["w.w", ".w.", "w.w"], {"w": "#fff1d0"}, 19 + shake, 4)
        if i >= 4:
            pix.stamp(head, [".b.", "bbb", ".b."], {"b": "#8ad8ff"}, 6 + shake, 6)
        if i >= 5:
            pix.stamp(head, ["w.w", ".w.", "w.w"], {"w": "#fff1d0"}, 9 + shake, 13)
        if i >= 6:
            pix.stamp(head, ["pp", "pp", "pp"], {"p": "#ff9ac0"}, 17 + shake, 16)
        img.alpha_composite(common.edged(head, line, rim))
        bar = common.prop()
        pix.rect(bar, 3, 22, 26, 6, "#f6f3e2")
        pix.rect(bar, 4, 23, 24, 4, "#3a1420")
        left = 24 - i * 3
        colour, shine = ("#5ae06a", "#c4ffb0") if i < 3 else ("#ffd23f", "#fff3b0") if i < 6 else ("#ff4a5a", "#ffb0b8")
        pix.rect(bar, 4, 23, left, 4, colour)
        pix.rect(bar, 4, 23, left, 1, shine)
        img.alpha_composite(common.edged(bar, line))
        frames.append(img)
    img = common.prop()
    chest = common.prop()
    pix.rect(chest, 5, 4, 22, 7, "#8a5226")
    pix.rect(chest, 5, 4, 22, 2, "#b87838")
    pix.rect(chest, 5, 10, 22, 2, "#ffd23f")
    pix.rect(chest, 5, 19, 22, 10, "#8a5226")
    pix.rect(chest, 5, 19, 22, 2, "#ffd23f")
    pix.rect(chest, 5, 27, 22, 2, "#ffd23f")
    pix.rect(chest, 14, 20, 4, 5, "#fff3b0")
    pix.rect(chest, 15, 22, 2, 2, "#3a1420")
    pix.stamp(chest, [
        ".......yy...........",
        "..yy..yhhy..rr..yy..",
        ".yhhyyyhhyyrhrryhhy.",
        "yhyyyhhyyyyrrrryyyyy",
        "yyyhyyyyhhyyrryhhyyy",
        "yyyyyyhyyyyyyyyyyyyy",
    ], {"y": "#ffd23f", "h": "#fff6c2", "r": "#e8414f"}, 6, 13)
    img.alpha_composite(common.edged(chest, line, rim))
    common.twinkle(img, [(3, 14), (28, 15), (16, 1), (2, 2), (29, 3)], "#ffd23f")
    frames.append(img)
    return frames
