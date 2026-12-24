import pathlib

from PIL import Image

import pix
from icons import app_icon

W, H = 82, 157
LINE = "#0e1a10"
SKY = "#1b1d3a"
SKIN = {"g": "#6fd06a", "d": "#3f9a4c", "h": "#b4ee8e"}
NOTES = {
    "yellow": ("#ffe066", "#f5c945", "#fff0a8"),
    "pink": ("#f2889f", "#cf607f", "#ffb3c2"),
    "blue": ("#68b8e8", "#468cc4", "#a4daf8"),
    "green": ("#86cf72", "#5ba355", "#b4ee8e"),
    "violet": ("#a98be0", "#8064bc", "#cbb5f4"),
}
STACK = [("pink", 1), ("blue", -2), ("yellow", 2), ("violet", -1), ("green", 1)]


def layer():
    return pix.new(W, H)


def scale2x(img):
    out = pix.new(img.width * 2, img.height * 2)

    def at(x, y):
        return img.getpixel((min(max(x, 0), img.width - 1), min(max(y, 0), img.height - 1)))

    for y in range(img.height):
        for x in range(img.width):
            p, a, b, c, d = at(x, y), at(x, y - 1), at(x + 1, y), at(x - 1, y), at(x, y + 1)
            out.putpixel((x * 2, y * 2), a if c == a and c != d and a != b else p)
            out.putpixel((x * 2 + 1, y * 2), b if a == b and a != c and b != d else p)
            out.putpixel((x * 2, y * 2 + 1), c if d == c and d != b and c != a else p)
            out.putpixel((x * 2 + 1, y * 2 + 1), d if b == d and b != a and d != c else p)
    return out


def outlined(img):
    return pix.outline(pix.outline(img, LINE), LINE)


def sky(img):
    for x, y in ((12, 13), (66, 29), (8, 43), (72, 62), (6, 88), (75, 108)):
        pix.stamp(img, [".s.", "sss", ".s."], {"s": "#f6e7b0"}, x, y)
    for x, y in ((35, 8), (74, 9), (5, 27), (44, 26), (57, 45), (9, 63), (4, 112), (77, 86), (27, 20), (64, 15)):
        pix.put(img, x, y, "#7c83c4")
    moon = layer()
    pix.disc(moon, 57, 17, 7, "#f6e7b0")
    pix.disc(moon, 54, 14, 6, pix.CLEAR)
    img.alpha_composite(moon)


def stack(img):
    top = 123
    for i, (name, shift) in enumerate(STACK):
        face, side, light = NOTES[name]
        y = top + i * 7
        x = 9 + shift
        slab = layer()
        pix.rect(slab, x, y, 64, 7, face)
        pix.rect(slab, x, y, 64, 1, light)
        pix.rect(slab, x, y + 5, 64, 2, side)
        pix.rect(slab, x + 59, y + 1, 5, 4, side)
        img.alpha_composite(pix.outline(slab, LINE))


def feet(img):
    foot = layer()
    for x in (20, 49):
        pix.rect(foot, x + 3, 112, 7, 8, SKIN["d"])
        pix.stamp(foot, [
            "..hhhhhhhhh..",
            ".hgggggggggg.",
            "ggggggggggggg",
            "gggdgggdggggg",
            ".dd.ddd.dddd.",
        ], SKIN, x, 118)
    img.alpha_composite(outlined(foot))


def head(img):
    icon = app_icon().resize((32, 32), Image.NEAREST).crop((0, 0, 32, 14))
    big = scale2x(icon)
    for x, y in ((24, 18), (38, 18)):
        pix.rect(big, x, y, 2, 2, "#ffffff")
    pix.paste(img, big, 9, 34)


def note(img):
    face, side, light = NOTES["yellow"]
    sheet = layer()
    pix.rect(sheet, 17, 66, 48, 48, face)
    pix.rect(sheet, 17, 108, 48, 6, side)
    for i in range(9):
        pix.rect(sheet, 64 - i, 105 + i, i + 1, 1, pix.CLEAR)
    for i in range(1, 9):
        pix.rect(sheet, 56, 104 + i, 9 - i, 1, "#c79a2c")
    img.alpha_composite(outlined(sheet))
    for y, width, done in ((83, 27, True), (93, 21, True), (103, 17, False)):
        pix.rect(img, 23, y, 7, 7, "#8a6a1c")
        pix.rect(img, 24, y + 1, 5, 5, light)
        pix.rect(img, 34, y + 3, width, 2, "#b98a22" if done else "#8a6a1c")
        if done:
            pix.stamp(img, [
                "......tt",
                ".....ttt",
                "tt..ttt.",
                "ttttt...",
                ".ttt....",
            ], {"t": "#2f8a3c"}, 23, y)


def bite(img):
    mouth = layer()
    pix.stamp(mouth, [
        "mmmmmmmmmmmmmmmmmmmmmmmm",
        "mwwwmmwwmmmmmmmmwwmmwwwm",
        "mmwmmmwwmmmmmmmmwwmmmwmm",
        ".mmmmmmmmppppppmmmmmmmm.",
        "..mmmmmmppppppppmmmmmm..",
    ], {"m": "#3a1420", "w": "#ffffff", "p": "#d9607c"}, 29, 62)
    img.alpha_composite(pix.outline(mouth, LINE))
    teeth = layer()
    for x in (31, 36, 43, 48):
        pix.stamp(teeth, ["wwww", "wwww", ".ww.", ".ww."], {"w": "#ffffff"}, x, 67)
    img.alpha_composite(pix.outline(teeth, LINE))


def hands(img):
    hand = layer()
    rows = [
        "...hhhhhhh...",
        ".hhggggggggg.",
        "hgggggggggggd",
        "gggggggggggdd",
        "ggdgggdgggdgd",
        "gg.ggg.ggg.gd",
        "dd.ddd.ddd.dd",
    ]
    for x in (10, 59):
        pix.stamp(hand, rows, SKIN, x, 70)
    img.alpha_composite(outlined(hand))


def side():
    img = pix.new(W, H, SKY)
    sky(img)
    stack(img)
    feet(img)
    head(img)
    note(img)
    bite(img)
    hands(img)
    return img.resize((W * 4, H * 4), Image.NEAREST).convert("RGB")


def ico(source, path):
    art = Image.open(source).convert("RGBA")
    base = art.resize((32, 32), Image.NEAREST)
    frames = []
    for size in (16, 24, 32, 48, 64, 128, 256):
        if size % 32 == 0:
            frames.append(base.resize((size, size), Image.NEAREST))
        else:
            frames.append(art.resize((size, size), Image.BOX))
    frames[-1].save(path, format="ICO", sizes=[f.size for f in frames], append_images=frames[:-1])


def build(root):
    out = pathlib.Path(root) / "installer"
    out.mkdir(parents=True, exist_ok=True)
    side().save(out / "side.bmp")
    ico(pathlib.Path(root) / "icon.png", out / "icon.ico")


if __name__ == "__main__":
    build(pathlib.Path(__file__).resolve().parent)
