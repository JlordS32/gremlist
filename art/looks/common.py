import math

import pix


def theme(name, font, frame, critter, drift, colors, words):
    slc, bar, body, frames, fps = frame
    sink, floats, cfps = critter
    motion, count = drift
    title, task, empty, done, cheers, focus, rest = words
    keys = ("paper", "ink", "faint", "accent", "bar_ink", "sky", "sky_ink", "panel", "panel_ink")
    return {
        "name": name,
        "font": font,
        "frame": {"frames": frames, "fps": fps, "slice": slc, "bar": bar, "body": body},
        "critter": {"frames": 0, "idle": [], "walk": [], "cheer": [], "fps": cfps, "sink": sink, "floats": floats},
        "tick": {"frames": 0},
        "burst": {"frames": 0},
        "timer": {"frames": 0},
        "drift": {"frames": 0, "motion": motion, "count": count},
        "colors": dict(zip(keys, colors)),
        "words": {"title": title, "task": task, "empty": empty, "done": done, "cheers": cheers, "focus": focus, "rest": rest},
    }


def ticks(box, mark, palette, spark, size=11):
    frames = [box.copy()]
    full = pix.sprite(mark, palette)
    x, y = (size - full.width) // 2, (size - full.height) // 2
    for i, part in enumerate((0.34, 0.67, 1.0)):
        img = box.copy()
        cut = full.crop((0, 0, max(1, int(full.width * part)), full.height))
        img.alpha_composite(cut, (x, y - (1 if i == 2 else 0)))
        if i == 2:
            for sx, sy in ((0, 0), (size - 1, 1), (1, size - 1), (size - 1, size - 2)):
                pix.put(img, sx, sy, spark)
        frames.append(img)
    done = box.copy()
    done.alpha_composite(full, (x, y))
    frames.append(done)
    return frames


def square(size, fill, line, light=None, round_=True):
    img = pix.new(size, size)
    pix.rect(img, 1, 1, size - 2, size - 2, line)
    pix.rect(img, 2, 2, size - 4, size - 4, fill)
    if light:
        pix.rect(img, 2, 2, size - 4, 1, light)
    if round_:
        for x, y in ((1, 1), (size - 2, 1), (1, size - 2), (size - 2, size - 2)):
            pix.put(img, x, y, pix.CLEAR)
    return img


def sprites(rows_list, palette, size=None):
    frames = [pix.sprite(r, palette) for r in rows_list]
    w, h = size or (max(f.width for f in frames), max(f.height for f in frames))
    out = []
    for f in frames:
        img = pix.new(w, h)
        img.alpha_composite(f, ((w - f.width) // 2, (h - f.height) // 2))
        out.append(img)
    return out


def walker(size, body, legs, pal, line, idle, walk, cheer):
    def one(spec):
        rows, leg, dx, dy = spec
        return pix.actor(size, body[rows], legs.get(leg), pal, line, dx, dy)

    return {key: [one(s) for s in specs] for key, specs in (("idle", idle), ("walk", walk), ("cheer", cheer))}


def prop():
    return pix.new(32, 32)


def edged(img, line, rim=None):
    out = pix.outline(img, line)
    return pix.outline(out, rim) if rim else out


def twinkle(img, points, c, core="#ffffff"):
    for x, y in points:
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            pix.put(img, x + dx, y + dy, c)
        pix.put(img, x, y, core)


def wave(x, period, amp, shift=0):
    return int(round((math.sin((x + shift) * 2 * math.pi / period) + 1) * amp / 2))
