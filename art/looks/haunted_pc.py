import pix
from looks import common

THEME = common.theme(
    "Haunted PC",
    "vt323",
    ([20, 24, 20, 17], [20, 4, 4, 15], [7, 23, 7, 19], 8, 5),
    (1, True, 5),
    ("drift", 4),
    ("#f1efe2", "#141418", "#69665c", "#8a2be2", "#ffffff", "#008080", "#ffffff", "#c0c0c0", "#10102a"),
    ("Untitled - Cursed", "C:\\> what next_", "0 file(s) found. Or are they?", "Deleted", ["OK", "It knows.", "Illegal operation"], "Do not turn off", "Screensaver time"),
)

W, H = 56, 50
GREY = "#c0c0c0"
BLACK = "#0a0a0a"


def frame(f):
    img = pix.new(W, H)
    pix.rect(img, 0, 0, W, H, BLACK)
    pix.rect(img, 1, 1, W - 3, H - 3, "#ffffff")
    pix.rect(img, 2, 2, W - 4, H - 4, "#808080")
    pix.rect(img, 2, 2, W - 5, H - 5, GREY)
    pix.rect(img, 3, 3, W - 6, 17, "#1b1f7a")
    pix.rect(img, 3, 19, W - 6, 1, "#12145a")
    pix.rect(img, 3, 3, 17, 17, "#3a1270")
    for x, y, w in ((20, 5, 2), (20, 9, 4), (20, 15, 1)):
        pix.rect(img, x, y, w, 2, "#3a1270")
    pix.rect(img, 4, 21, W - 8, H - 33, "#808080")
    pix.rect(img, 5, 22, W - 9, H - 34, "#ffffff")
    pix.rect(img, 5, 22, W - 10, H - 35, BLACK)
    pix.rect(img, 6, 23, W - 11, H - 36, "#f1efe2")
    pix.rect(img, 4, H - 10, W - 8, 7, "#808080")
    pix.rect(img, 5, H - 9, W - 9, 6, "#ffffff")
    pix.rect(img, 5, H - 9, W - 10, 5, GREY)
    led = "#39ff6a" if f % 4 < 2 else "#ff2e4a"
    pix.rect(img, 7, H - 8, 3, 3, BLACK)
    pix.put(img, 8, H - 7, led)
    for i, fill in enumerate((1, 1, f % 2)):
        pix.rect(img, 12 + i * 3, H - 8, 2, 3, "#1b1f7a" if fill else "#8a8a8a")
    for k in (0, 3, 6):
        for i in range(k, 9):
            pix.put(img, W - 4 - i + k, H - 12 + i + 1, "#808080")
            pix.put(img, W - 4 - i + k + 1, H - 12 + i + 1, "#ffffff")
    eyes(img, f)
    crack = {"k": "#3a3a3a"}
    pix.stamp(img, ["k......", ".kk....", "...k...", "...kkk.", "..k...k", "......k"], crack, W - 9, H - 16)
    if f in (5, 6):
        glitch(img, f)
    return img


def eyes(img, f):
    pal = {"k": BLACK, "w": "#eaff9a", "y": "#b8d850", "r": "#ff1f3d"}
    look = [(2, 2), (2, 2), (3, 2), (3, 2), (1, 2), (1, 3), (2, 2), (2, 2)][f]
    for x in (4, 12):
        if f == 7:
            pix.stamp(img, ["kkkkkkk", "yyyyyyy", ".kkkkk."], pal, x, 11)
            continue
        pix.stamp(img, [".kkkkk.", "kwwwwwk", "kwwwwwk", "kwwwwwk", "kwwwwwk", "kyyyyyk", ".kkkkk."], pal, x, 8)
        pix.rect(img, x + look[0], 8 + look[1], 3, 3, "#ff1f3d")
        pix.put(img, x + look[0] + 1, 8 + look[1] + 1, BLACK)
    pix.stamp(img, ["kk.....", "..kkk.."], pal, 4, 5 if f != 3 else 4)
    pix.stamp(img, [".....kk", "..kkk.."], pal, 12, 5 if f != 3 else 4)


def glitch(img, f):
    shift = 2 if f == 5 else -2
    for y, h in ((2, 2), (16, 1), (H - 6, 2), (H - 14, 1)):
        row = img.crop((0, y, W, y + h))
        pix.rect(img, 0, y, W, h, pix.CLEAR)
        img.paste(row, (shift if y < 20 else -shift, y))
    for x, y, w, c in ((0, 6, 6, "#ff00d4"), (W - 9, 17, 9, "#00f0ff"), (1, H - 13, 4, "#00f0ff"), (W - 6, H - 5, 6, "#ff00d4"), (22 if f == 5 else 30, 0, 5, "#39ff6a")):
        if x < 20 or x >= W - 20:
            pix.rect(img, x + (f - 5), y, w, 1, c)


BODY = [
    "bbmmmmmmkmmbb..",
    "bbmmmmmmkmmbbb.",
    "bbmmmmmmkmmbbbb",
    "bbmmmmmmmmmbbbb",
    "bbbbbbbbbbbbbbb",
    "bwwbbbbbbbbwwbb",
    "bwrwbbbbbbwrwbb",
    "bbwwbbbbbbwwbbb",
    "bllllllllllllbb",
    "blkwkwkwkwkklbb",
    "blkkkkkkkkkklbb",
    "bllkwkkkwkkllbb",
    "bllllllllllllbb",
]


def critter():
    pal = {"b": "#5a35a8", "m": "#c8ccd8", "k": "#14091f", "w": "#eaff9a", "r": "#ff1f3d", "l": "#f1efe2", "p": "#9a6ae8"}
    blink = BODY[:5] + ["bbbbbbbbbbbbbbb", "bkkkbbbbbbkkkbb", "bbbbbbbbbbbbbbb"] + BODY[8:]
    zap = BODY[:5] + ["brrbbbbbbbbrrbb", "brrrbbbbbbrrrbb", "bbrrbbbbbbrrbbb", "bkkkkkkkkkkkkbb", "bkwkwkwkwkwkkbb", "bkkkkkkkkkkkkbb", "bkkwkwkwkwkkkbb", "bkkkkkkkkkkkkbb"]
    legs = {"stand": ["kk.....kk", "kkk....kkk"], "a": ["kk.......kk", "kk.......kkk"], "b": ["..kk...kk..", "..kkk..kkk."], "c": ["...kk.kk...", "...kkkkkk.."]}
    return common.walker(
        (19, 20), {"a": BODY, "blink": blink, "zap": zap}, legs, pal, "#14091f",
        [("a", "stand", 0, 0), ("a", "stand", 0, 0), ("blink", "stand", 0, 0)],
        [("a", "a", 0, 0), ("a", "stand", 0, -1), ("a", "b", 0, 0), ("a", "c", 0, -1)],
        [("zap", "stand", 0, -1), ("zap", "a", 0, -3)],
    )


def tick():
    box = pix.new(11, 11)
    pix.rect(box, 0, 0, 11, 11, "#808080")
    pix.rect(box, 1, 1, 10, 10, "#ffffff")
    pix.rect(box, 1, 1, 9, 9, "#0a0a0a")
    pix.rect(box, 2, 2, 8, 8, "#ffffff")
    frames = [box.copy()]
    for rows, pal in (
        (["wwwwwww", "wwwwwww", "kkkkkkk", "wwwwwww"], {"w": "#ffffff", "k": "#0a0a0a"}),
        (["m..cc..", "..mmmm.", "cc...mm", ".mmcc..", "..cc..m"], {"m": "#ff00d4", "c": "#00c8e0"}),
        ([".kkkkk.", "kwwwwwk", "kwrrrwk", "kwrkrwk", "kwrrrwk", ".kkkkk."], {"k": "#0a0a0a", "w": "#eaff9a", "r": "#ff1f3d"}),
        (["k.....k", "kk...kk", ".kk.kk.", "..kkk..", ".kk.kk.", "kk...kk", "k.....k"], {"k": "#6a10c8"}),
    ):
        img = box.copy()
        art = pix.sprite(rows, pal)
        img.alpha_composite(art, ((11 - art.width) // 2, (11 - art.height) // 2))
        frames.append(img)
    return frames


def burst():
    g = {"k": "#0a0a0a", "w": "#ffffff", "g": "#c0c0c0", "m": "#ff00d4", "c": "#00f0ff", "b": "#1b1f7a"}
    return common.sprites([["bbbbbb", "wwwwww", "wkwwkw", "wwkkww", "gggggg"], ["k....", "kk...", "kwk..", "kwwk.", "kkkk."], ["mm.", "mmm", ".cc"], ["cccc", "....", "mm.."]], g)


def drift():
    g = {"a": "#b9b4cc", "b": "#c9a8e8", "c": "#a8d8d0"}
    return common.sprites([["aaaaa.", "abbbaa", "aaaaaa", "a....a", "aaaaaa"], [".bbb.", "b.b.b", "bbbbb", "b.b.b"], ["c....", "cc...", "ccc..", "cccc.", "cc...", "..c.."], ["a0".replace("0", "a"), "aa"]], g)


def sky():
    img = pix.new(64, 64, "#008080")
    for x, y in ((6, 8), (38, 40)):
        pix.stamp(img, [".ooo.", "o.o.o", "ooooo", "o.o.o"], {"o": "#0a9090"}, x, y)
    for x, y in ((40, 10), (8, 42)):
        pix.stamp(img, ["ooooo..", "ooooooo", "o.....o", "o.....o", "ooooooo"], {"o": "#0a8a8a"}, x, y)
    return img


def horizon():
    img = pix.new(160, 56)

    def monitor(x, y, screen, face):
        m = pix.new(30, 30)
        pix.rect(m, 1, 1, 28, 21, "#c9c2a8")
        pix.rect(m, 1, 1, 28, 1, "#f1ecd8")
        pix.rect(m, 26, 1, 3, 21, "#948c74")
        pix.rect(m, 4, 4, 21, 15, screen)
        pix.rect(m, 11, 22, 8, 3, "#948c74")
        pix.rect(m, 6, 25, 18, 3, "#c9c2a8")
        for rows, pal, dx, dy in face:
            pix.stamp(m, rows, pal, dx, dy)
        pix.paste(img, pix.outline(m, "#0a1a1a"), x, y)

    monitor(12, 16, "#0c1c14", [(["g.g.g.gg", "........", "ggg.g...", "........", "gg......"], {"g": "#39ff6a"}, 6, 7)])
    monitor(66, 16, "#1c0c30", [(["rr.......rr", "rrrr...rrrr", ".rr.....rr.", "...........", "w.w.w.w.w.w", ".w.w.w.w.w."], {"r": "#ff1f3d", "w": "#eaff9a"}, 9, 7)])
    monitor(120, 16, "#0000aa", [(["wwwwwwww", "........", "wwwwww..", "........", "www.wwww"], {"w": "#ffffff"}, 6, 7)])
    pix.rect(img, 0, 43, 160, 13, "#c0c0c0")
    pix.rect(img, 0, 43, 160, 1, "#ffffff")
    pix.rect(img, 0, 44, 160, 1, "#808080")
    for x in range(0, 160, 40):
        pix.rect(img, x + 3, 47, 34, 7, "#808080")
        pix.rect(img, x + 3, 47, 33, 6, "#ffffff")
        pix.rect(img, x + 4, 48, 32, 5, "#c0c0c0")
        pix.rect(img, x + 6, 49, 3, 3, "#1b1f7a")
        pix.rect(img, x + 12, 50, 18, 1, "#404040")
    for x, y in ((44, 30), (108, 26)):
        pix.stamp(img, ["ww.......", "wwww.....", ".wwwwwww.", "..wkwkww.", "..wwwwwww", "...wwwwww", "..w.ww.w."], {"w": "#e8fff8", "k": "#0a1a1a"}, x, y)
    return img


def timer():
    line = "#0a0a0a"
    frames = []
    widths = [7, 7, 7, 6, 5, 4, 3, 2, 1, 1, 2, 3, 4, 5, 6, 7, 7, 7]
    for i in range(8):
        img = common.prop()
        glass = common.prop()
        for y in (2, 27):
            pix.rect(glass, 6, y, 20, 3, "#8a2be2")
            pix.rect(glass, 6, y, 20, 1, "#c48aff")
        for n, w in enumerate(widths):
            pix.rect(glass, 16 - w - 1, 6 + n + (n > 8), 2 * w + 2, 1, "#cdeef8")
        pix.rect(glass, 14, 15, 4, 1, "#cdeef8")
        upper = list(range(6, 15))
        fill = 7 - i
        for y in upper[len(upper) - fill - (fill > 0):]:
            w = widths[y - 6]
            pix.rect(glass, 16 - w, y, 2 * w, 1, "#f2a81c")
        for k in range(i + 1):
            y = 24 - k
            w = min(widths[y - 7], 2 + (i - k) * 2)
            pix.rect(glass, 16 - w, y, 2 * w, 1, "#f2a81c")
        if i < 7:
            pix.rect(glass, 15, 14, 2, 10 - i, "#f2a81c")
        img.alpha_composite(common.edged(glass, line))
        lids = i < 2
        for x in (10, 18):
            if lids:
                pix.stamp(img, ["kkkk"], {"k": line}, x, 10)
            else:
                pix.stamp(img, ["kkkk", "krrk", "krrk", ".kk."], {"k": line, "r": "#ff1f3d"}, x, 8)
        if i >= 4:
            pix.stamp(img, ["k.k.k.k.", ".k.k.k.k"], {"k": line}, 12, 20)
        if i in (3, 5, 7):
            pix.rect(img, 1, 8 + i, 5, 1, "#ff00d4")
            pix.rect(img, 26, 20 - i, 5, 1, "#00c8e0")
        frames.append(img)
    img = common.prop()
    wreck = common.prop()
    pix.rect(wreck, 6, 27, 20, 3, "#8a2be2")
    pix.rect(wreck, 6, 27, 20, 1, "#c48aff")
    pix.stamp(wreck, ["c.........c.", "cc..c....cc.", "ccc.cc..ccc.", "cccccccccccc", "cyyyyyyyyyyc"], {"c": "#cdeef8", "y": "#f2a81c"}, 10, 22)
    img.alpha_composite(common.edged(wreck, line))
    soul = common.prop()
    pix.stamp(soul, [
        "....wwwwww....",
        "..wwwwwwwwww..",
        ".wwwwwwwwwwww.",
        ".wwkkwwwwkkww.",
        "wwkwwkwwkwwkww",
        "wwwwwwwwwwwwww",
        "wwwpkkkkkkpwww",
        "wwwwwkttkwwwww",
        "wwwwwwkkwwwwww",
        "wwwwwwwwwwwwww",
        "ww.www..www.ww",
    ], {"w": "#ffffff", "k": "#14091f", "p": "#ff8fc0", "t": "#ff1f3d"}, 9, 5)
    img.alpha_composite(common.edged(soul, "#5a35a8"))
    for x, y, c in ((2, 3, "#ff00d4"), (27, 2, "#00c8e0"), (3, 17, "#00c8e0"), (27, 16, "#ff00d4"), (4, 10, "#2fbf50"), (26, 9, "#f2a81c")):
        pix.rect(img, x, y, 3, 2, c)
        pix.rect(img, x, y + 2, 3, 1, line)
    frames.append(img)
    return frames
