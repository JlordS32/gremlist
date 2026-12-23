import math

import pix
from looks import common

THEME = common.theme(
    "Slime",
    "patrick",
    ([20, 32, 20, 16], [6, 8, 6, 13], [8, 32, 8, 13], 8, 6),
    (5, False, 5),
    ("rise", 6),
    ("#e9f9c9", "#173019", "#56764a", "#2f9e2c", "#0e2a10", "#0e1d14", "#e4ffd0", "#1b3a20", "#e4ffd0"),
    ("Name this ooze", "What's festering?", "Squeaky clean. Gross.", "Dissolved", ["Splat!", "Gloop!", "Delicious"], "Ooze mode", "Go flop"),
)

W, H = 56, 58
GOO = {"line": "#123d17", "dark": "#2f9c2b", "mid": "#63d234", "light": "#a4f04e", "shine": "#eaffc4"}


def lobe(u, centre, half, length):
    d = abs((u - centre + 8) % 16 - 8)
    if d > half:
        return 0
    return length - (d * d) // 2 if d else length


def under(x, f):
    u = (x - 20) % 16
    long = [3, 4, 5, 6, 8, 9, 7, 4][f]
    short = [3, 3, 2, 2, 1, 1, 2, 3][f]
    drip = {2: 1, 3: long, 4: long + 1, 5: long + 1, 6: long, 7: 1, 11: short, 12: short + 1, 13: short}
    return 21 + drip.get(u, 0)


def top(x):
    return [4, 3, 2, 1, 1, 2, 3, 4, 5, 4, 3, 3, 3, 4, 5, 5][(x - 20) % 16]


def frame(f):
    img = pix.new(W, H)
    low = H - 7

    def body(x, y):
        return (2 <= x <= W - 3) and top(x) <= y <= low and (y > 7 or pix.rounded(x, y, 1, 0, W - 2, H, 9))

    def drips(x, y):
        u = (x - 20) % 16
        return 2 <= x <= W - 3 and low <= y <= low + max(lobe(u, 8, 2, 3 + [0, 0, 1, 2, 2, 3, 1, 0][f]), lobe(u, 1, 1, 2), 0)

    def bulge(x, y):
        return pix.rounded(x, y, 0, 13, 6, 27, 3) or pix.rounded(x, y, W - 7, 9, W - 1, 23, 3) or pix.rounded(x, y, 0, H - 14, 8, H - 4, 4) or pix.rounded(x, y, W - 10, H - 12, W - 1, H - 3, 4)

    shape = pix.Shape(W, H, lambda x, y: body(x, y) or drips(x, y) or bulge(x, y))

    def paper(x, y):
        return 5 <= x <= W - 6 and under(x, f) < y <= H - 11

    def shade(x, y, d):
        if d == 0:
            return GOO["line"]
        if paper(x, y):
            if not paper(x, y - 1) and y < 31:
                return "#cdeaa8"
            return "#e9f9c9"
        if paper(x - 1, y) or paper(x + 1, y) or paper(x, y + 1) or paper(x, y - 1) or paper(x, y - 2) and y <= under(x, f):
            return GOO["line"]
        if d == 1:
            return GOO["light"] if (y < 14 or x < 5) and x < W - 6 else GOO["dark"]
        if x > W - 5 or y > H - 9:
            return GOO["dark"]
        if y < 9:
            return GOO["light"]
        return GOO["mid"]

    shape.paint(img, shade)
    for x in range(W):
        if (x - 20) % 16 in (3, 4):
            pix.put(img, x, top(x) + 2, GOO["shine"])
        if (x - 20) % 16 == 3:
            pix.put(img, x, under(x + 1, f) - 2, GOO["shine"])
    for x, y in ((3, 16), (W - 5, 12), (3, H - 11)):
        pix.stamp(img, [".s", "s.", "s."], {"s": GOO["shine"]}, x, y)
    for x, y, phase in ((3, 23, 0), (W - 5, 18, 3), (W - 8, H - 8, 5)):
        step = (f + phase) % 8
        if step < 5:
            pix.stamp(img, [".ll.", "l..d", "l..d", ".dd."] if step > 1 else ["ls", "ld"], {"l": GOO["light"], "d": GOO["dark"], "s": GOO["shine"]}, x, y)
    if f >= 5:
        pix.stamp(img, ["o", "o"], {"o": GOO["mid"]}, 12, H - 9 + f)
    return img


BODY = [
    "......lll......",
    "....lllmmmm....",
    "...lsmmmmmmm...",
    "..lsmmmmmmmmm..",
    "..lmwwmmmwwmm..",
    ".lmwwkkmwwkkmd.",
    ".lmwwkkmwwkkmd.",
    ".mmmmmmmmmmmmd.",
    "mmmpmkkkkkmpmdd",
    "mmmmmmkttkmmmdd",
    "mmmmmmmkkmmmddd",
    ".ddddddddddddd.",
]


def critter():
    pal = {"l": "#d79bff", "s": "#ffffff", "m": "#a85ce8", "d": "#7532b4", "w": "#ffffff", "k": "#22093a", "p": "#ff7ac0", "t": "#ff6a9a"}
    blink = BODY[:4] + ["..lmmmmmmmmmm..", ".lmmkkkmmkkkmd.", ".lmmmmmmmmmmmd."] + BODY[7:]
    squash = [
        "....lllmmm.....",
        "..llsmmmmmmm...",
        ".lsmmmmmmmmmm..",
        ".lmwwkkmwwkkmd.",
        "lmmwwkkmwwkkmdd",
        "mmpmmkkkkkmmpdd",
        "mmmmmmkttkmmmdd",
        "ddddddddddddddd",
    ]
    stretch = [".....lll.......", "....lsmmm......", "...lsmmmmm.....", "...lmmmmmmm....", "..lmwwmmmwwm...", "..lwwkkmwwkkd..", "..mwwkkmwwkkd..", "..mmmmmmmmmmd..", "..mmpkkkkkpmd..", "..mmmmkttkmmd..", "..mmmmmkkmmdd..", "..mmmmmmmmddd..", "...ddddddddd..."]
    yum = BODY[:4] + ["..lmmmmmmmmmm..", ".lmmkmmmmmkmmd.", ".lmkmkmmmkmkmd.", ".mmmmmmmmmmmmd.", "mmpkkkkkkkkkpdd", "mmmkkkkkkkkkmdd", "mmmmkttttkmmddd", ".ddddkkkkdddd.."]
    return common.walker(
        (19, 18), {"a": BODY, "blink": blink, "squash": squash, "stretch": stretch, "yum": yum}, {}, pal, "#2a0c48",
        [("a", None, 0, 0), ("squash", None, 0, 0), ("a", None, 0, 0), ("blink", None, 0, 0)],
        [("squash", None, -1, 0), ("stretch", None, 0, -1), ("a", None, 1, -3), ("squash", None, 1, 0)],
        [("yum", None, 0, -1), ("yum", None, 0, -4)],
    )


def tick():
    box = pix.new(11, 11)
    pix.stamp(box, [
        "...ooooo...",
        ".oo.....oo.",
        ".o.......o.",
        "o.........o",
        "o.........o",
        "o.........o",
        "o.........o",
        ".o.......o.",
        ".oo.....oo.",
        "...ooooo...",
        "...........",
    ], {"o": "#3f7a34"}, 0, 0)
    pal = {"o": "#123d17", "l": "#a4f04e", "m": "#63d234", "d": "#2f9c2b", "s": "#ffffff"}
    frames = [box.copy()]
    for rows in (
        ["..o..", ".oso.", ".omo.", "..o.."],
        ["..ooooo..", ".olllmmo.", "ollmmmmmo", ".ommmmdo.", "..ooooo.."],
        ["oo.ooooo.oo", "olollllmolo", ".ooslmmmoo.", "oslmmmmmmdo", "olmmmmmmmdo", ".ommmmmmdo.", "..omdoomdo.", "...oo..oo.."],
        ["..ooooo..", ".olllmmo.", "oslllmmmo", "osmmmssmo", "osmmsmmdo", "osmsmmddo", ".ommmmdo.", "..odooddo", "..oo..oo."],
    ):
        img = box.copy()
        art = pix.sprite(rows, pal)
        img.alpha_composite(art, ((11 - art.width) // 2, (11 - art.height) // 2))
        frames.append(img)
    return frames


def burst():
    g = {"o": "#123d17", "l": "#a4f04e", "m": "#63d234", "s": "#ffffff", "p": "#a85ce8"}
    return common.sprites([[".ooo.", "oslmo", "olmmo", "ommmo", ".ooo."], ["..o..", ".oso.", "olmmo", "ommmo", ".ooo."], [".oo.", "opso", "oppo", ".oo."], ["oo...", "omo..", ".oo.o", "...om", "....o"]], g)


def drift():
    g = {"a": "#a9d884", "s": "#ffffff", "b": "#c6e8a4"}
    return common.sprites([[".aaa.", "as..a", "a...a", "a...a", ".aaa."], [".aa.", "as.a", "a..a", ".aa."], [".b.", "bbb", ".b."]], g)


def sky():
    img = pix.new(64, 64, "#0e1d14")
    for cx, cy, r in ((10, 12, 4), (44, 30, 6), (22, 50, 3), (56, 58, 2), (34, 6, 2)):
        for a in range(0, 360, 8):
            pix.wrap_put(img, cx + int(round(r * math.cos(math.radians(a)))), cy + int(round(r * math.sin(math.radians(a)))), "#1f3d27")
        pix.wrap_put(img, cx - r // 2, cy - r // 2, "#4a7a44")
    pix.scatter(img, 41, 14, "#1f3d27")
    return img


def horizon():
    img = pix.new(160, 56)
    pix.ridge(img, 34, 7, 3, "#1c4224", "#2f6a30", 1.0)
    for x, y, r in ((30, 46, 10), (44, 50, 7), (108, 45, 12), (126, 50, 7)):
        pix.disc(img, x, y, r, "#2f8a2c")
        pix.disc(img, x - 1, y - 1, r - 2, "#55b834")
        pix.disc(img, x - r // 2, y - r // 2, 1, "#d8ffa8")
    for x, y in ((27, 46), (105, 44)):
        pix.stamp(img, ["ww..ww", "wk..wk"], {"w": "#ffffff", "k": "#0e1d14"}, x, y)
    pix.ridge(img, 50, 2, 4, "#46b52c", "#a4f04e", 0.3)
    jar = ["..cccccc..", "..kkkkkk..", ".gwggggwg.", "gwggggggGg", "gwllllllGg", "gwlkllklGg", "gwllllllGg", "gwlllkllGg", "ggllllllGg", ".GGGGGGGG."]
    pix.stamp(img, jar, {"c": "#a87a4a", "k": "#4a3a30", "g": "#8fc8b8", "G": "#4f8a80", "w": "#e8fff8", "l": "#7ae03a"}, 68, 41)
    return img


def timer():
    line = "#123d17"
    goo = {"m": "#a85ce8", "l": "#d79bff", "d": "#7532b4"}
    frames = []
    for i in range(9):
        jar = common.prop()
        pix.rect(jar, 7, 8, 18, 22, "#bfe8d8")
        pix.rect(jar, 9, 6, 14, 3, "#bfe8d8")
        for x in (7, 24):
            for y in (8, 29):
                pix.put(jar, x, y, pix.CLEAR)
        pix.rect(jar, 9, 9, 14, 19, "#f6fff8")
        img = common.edged(jar, line)
        level = 27 - int(min(i, 7) * 2.6)
        for x in range(9, 23):
            top = level + common.wave(x, 8, 1, i * 3)
            if i == 0:
                top = 26 if 12 <= x <= 19 else 27
            pix.rect(img, x, top, 1, 28 - top, goo["m"])
            pix.put(img, x, top, goo["l"])
            pix.put(img, x, 27, goo["d"])
        pix.rect(img, 9, 10, 1, 8, "#ffffff")
        if 2 <= i < 8:
            y = min(23, level + 3)
            for x in (12, 18):
                pix.stamp(img, ["ww", "wk"] if i != 5 else ["..", "kk"], {"w": "#ffffff", "k": "#22093a"}, x, y)
        if 1 <= i < 8:
            drop = common.prop()
            pix.stamp(drop, [".m.", "mmm", "lmm", ".m."], goo, 15, 6 + (i % 3) * 2)
            img.alpha_composite(drop)
        if i < 8:
            lid = common.prop()
            pix.rect(lid, 8, 2, 16, 3, "#c98a4a")
            pix.rect(lid, 8, 2, 16, 1, "#f0c080")
            img.alpha_composite(common.edged(lid, line))
        else:
            blob = common.prop()
            pix.stamp(blob, [
                ".......llll.......",
                ".....llmmmmmm.....",
                "....lsmmmmmmmm....",
                "...lmmkmmmmkmmm...",
                "...mmkmkmmkmkmm...",
                "..mmpmmmmmmmmpmm..",
                ".mmmmmkkkkkkmmmmm.",
                "mmmmmmmkttkmmmmmmm",
                "mmddmmmmkkmmmddmmm",
                "mm..dd.dddd.dd..mm",
                "d................d",
            ], {"l": "#d79bff", "s": "#ffffff", "m": "#a85ce8", "d": "#7532b4", "k": "#22093a", "p": "#ff7ac0", "t": "#ff6a9a"}, 7, 4)
            for x, height in ((7, 9), (24, 6)):
                pix.rect(blob, x, 14, 2, height, goo["m"])
            img.alpha_composite(common.edged(blob, "#2a0c48"))
            lid = common.prop()
            pix.stamp(lid, [".....hhhh", "..hhhcccc", "hhccccc..", "cccc....."], {"c": "#c98a4a", "h": "#f0c080"}, 2, 2)
            img.alpha_composite(common.edged(lid, line))
            common.twinkle(img, [(27, 4), (3, 17), (29, 27)], "#63d234")
        frames.append(img)
    return frames
