import pix
from looks import common

THEME = common.theme(
    "Gremlin",
    "atkinson",
    ([12, 18, 12, 12], [3, 3, 3, 13], [5, 20, 5, 7], 1, 1),
    (2, False, 5),
    ("drift", 0),
    ("#262b27", "#eef4ea", "#9aa89a", "#6fd06a", "#102414", "#161b18", "#e4eee0", "#242b26", "#e4eee0"),
    ("New list", "What needs doing?", "All clear.", "Done", ["Nice one", "Done and done", "Ticked"], "Focus", "Snack break"),
)

W, H = 40, 46


def frame(_):
    img = pix.new(W, H)
    shape = pix.Shape(W, H, lambda x, y: pix.rounded(x, y, 0, 0, W - 1, H - 1, 2) and x + y <= W + H - 8)

    def shade(x, y, d):
        if d == 0:
            return "#0b0e0c"
        if y < 17:
            if y == 1:
                return "#b2ebaa"
            if x == 1:
                return "#86d684"
            if y >= 15 or x == W - 2:
                return "#44975a"
            return "#63c26e"
        if y == 17:
            return "#0f1a12"
        if x == 1:
            return "#323a34"
        if x == W - 2 or y == H - 2:
            return "#1d221e"
        return "#262b27"

    shape.paint(img, shade)
    pix.stamp(img, ["ffffo", "fffo.", "ffo..", "fo...", "o...."], {"f": "#48534b", "o": "#0b0e0c"}, W - 7, H - 7)
    return img


BODY = [
    "d............d",
    "gd...hhhh...dg",
    "gpd.hggggg.dpg",
    "gppdggggggdppg",
    ".gpdgggggggpg.",
    "..dgwwggwwgd..",
    "...gwkggwkg...",
    "...ggggggggp..",
    "...dgmwmwmgd..",
    "....dggggggd..",
    "...ggdccccdgg.",
    "...g.dccccd.g.",
]


def critter():
    pal = {"g": "#72cf68", "d": "#3f9a4c", "h": "#b4ee8e", "w": "#ffffff", "k": "#132018", "p": "#f58ea0", "m": "#3a1420", "c": "#4d6b8a", "f": "#2f7a3e"}
    body = {
        "a": BODY,
        "blink": BODY[:5] + ["..dgggggggggd.", "...gddggddg..."] + BODY[7:],
        "up": [r if i > 4 else r for i, r in enumerate(BODY)][:10] + ["g..ggdccccdgg.", ".gg..dccccd..."],
        "cheer": [
            "d............d",
            "gd...hhhh...dg",
            "gpd.hggggg.dpg",
            "gppdggggggdppg",
            ".gpdgggggggpg.",
            "g.dgddggddgd.g",
            "g..ggggggggg.g",
            "gg.ggggggggpgg",
            ".g.dmwmmwmgdg.",
            "..gdgmmmmggdg.",
            "...ggdccccdg..",
            ".....dccccd...",
        ],
    }
    legs = {"stand": ["ff..ff"], "a": ["ff...ff"], "b": [".ffff."], "c": ["..ff.."]}
    return common.walker(
        (18, 18), body, legs, pal, "#0e1a10",
        [("a", "stand", 0, 0), ("blink", "stand", 0, 0)],
        [("a", "a", 0, 0), ("a", "b", 0, -1), ("a", "stand", 0, 0), ("a", "c", 0, -1)],
        [("cheer", "stand", 0, 0), ("cheer", "a", 0, -3)],
    )


def tick():
    box = common.square(11, "#1b201c", "#8fa08f")
    return common.ticks(box, [".......gg", "......ggg", "g....ggg.", "gg..ggg..", ".ggggg...", "..ggg....", "...g....."], {"g": "#7fe27a"}, "#eaffd8")


def burst():
    g = {"a": "#b4ee8e", "b": "#63c26e"}
    return common.sprites([["..a..", "..a..", "aabaa", "..a..", "..a.."], [".....", ".b.b.", "..a..", ".b.b.", "....."], ["b...b", ".....", ".....", ".....", "b...b"]], g)


def drift():
    return common.sprites([[".a..", "aaa.", ".a..", "...."], ["....", ".a..", "....", "...."]], {"a": "#3c4a3f"})


def sky():
    img = pix.new(48, 48, "#161b18")
    for x in range(0, 48, 8):
        for y in range(0, 48, 8):
            pix.put(img, x + 2, y + 2, "#2a332c")
    return img


def horizon():
    img = pix.new(128, 40)
    pix.ridge(img, 22, 5, 2, "#1f2a22", "#2e3f32")
    pix.ridge(img, 31, 3, 3, "#28392b", "#44664a", 1.7)
    for x, y in ((12, 27), (43, 29), (70, 28), (103, 30), (120, 28)):
        pix.stamp(img, ["g...g", ".g.g.", ".ggg."], {"g": "#5d9a5f"}, x, y)
    for x, y in ((25, 33), (86, 34)):
        pix.stamp(img, [".y.", "yoy", ".y.", ".g."], {"y": "#e8e2a0", "o": "#e59a4a", "g": "#5d9a5f"}, x, y)
    return img


BITES = [[], [(27, 9, 5)], [(28, 17, 6)], [(26, 26, 6)], [(21, 8, 6)], [(21, 17, 7)], [(19, 27, 7)], [(12, 10, 7), (12, 20, 8)]]


def timer():
    line = "#0e1a10"
    goblin = critter()
    face = goblin["idle"][0]
    frames = []
    for i in range(8):
        fruit = common.prop()
        pix.disc(fruit, 14, 18, 11, "#b92a2a")
        pix.disc(fruit, 13, 17, 10, "#ee4b3e")
        pix.disc(fruit, 9, 13, 2, "#ff9a86")
        pix.stamp(fruit, ["...gg....", "....g....", "gg..g..gg", ".ggggggg.", "..gggggg.", ".gg.g..g."], {"g": "#5fc25a"}, 10, 3)
        eaten = [bite for step in BITES[: i + 1] for bite in step]
        for x, y, r in eaten:
            for px in range(32):
                for py in range(32):
                    d = (px - x) ** 2 + (py - y) ** 2
                    if d <= r * r:
                        pix.put(fruit, px, py, pix.CLEAR)
                    elif d <= (r + 1.6) ** 2 and fruit.getpixel((px, py))[0] > 150:
                        pix.put(fruit, px, py, "#ffd0a0")
        img = common.edged(fruit, line, "#7d8c7d")
        if i:
            x = [0, 16, 17, 15, 14, 12, 10, 8][i]
            img.alpha_composite(goblin["cheer"][0] if i % 2 else face, (x, 13))
            for cx, cy in [(29, 10), (26, 6), (30, 15)][: 1 + i % 3]:
                pix.put(img, cx, cy, "#ff7a6a")
        frames.append(img)
    img = common.prop()
    big = goblin["cheer"][0]
    plate = common.prop()
    pix.rect(plate, 3, 28, 26, 2, "#e4eee0")
    pix.rect(plate, 7, 30, 18, 1, "#9aa89a")
    img.alpha_composite(common.edged(plate, line))
    img.alpha_composite(big, (7, 11))
    for x, y in ((5, 27), (8, 26), (24, 27), (27, 26)):
        pix.rect(img, x, y, 2, 1, "#ee4b3e")
    hat = common.prop()
    pix.stamp(hat, ["...g...", "g..g..g", ".ggggg.", "g.ggg.g"], {"g": "#5fc25a"}, 13, 8)
    img.alpha_composite(common.edged(hat, line))
    common.twinkle(img, [(4, 8), (27, 5), (28, 22)], "#ffd166")
    common.twinkle(img, [(5, 24), (16, 3)], "#ff7a6a")
    frames.append(img)
    return frames
