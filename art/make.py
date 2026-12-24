import importlib
import json
import pathlib

import feral
import installer
import pix
from icons import app_icon, icons

ROOT = pathlib.Path(__file__).resolve().parent
LOOKS = ["plain", "ghost", "quest", "arcade", "slime", "toast", "cat", "haunted-pc", "fishtank", "cursed", "bog-witch", "space-cow", "mimic", "elder-duck"]


def build(look):
    mod = importlib.import_module("looks." + look.replace("-", "_"))
    out = ROOT / "themes" / look
    out.mkdir(parents=True, exist_ok=True)
    theme = json.loads(json.dumps(mod.THEME))
    frames = [mod.frame(i) for i in range(theme["frame"]["frames"])]
    pix.strip(frames).save(out / "frame.png")
    critter = mod.critter()
    pix.strip(critter["idle"] + critter["walk"] + critter["cheer"]).save(out / "critter.png")
    at = 0
    for key in ("idle", "walk", "cheer"):
        theme["critter"][key] = [at, len(critter[key])]
        at += len(critter[key])
    theme["critter"]["frames"] = at
    for key in ("tick", "burst", "drift", "timer"):
        parts = getattr(mod, key)()
        theme[key]["frames"] = len(parts)
        pix.strip(parts).save(out / (key + ".png"))
    mod.sky().save(out / "sky.png")
    mod.horizon().save(out / "horizon.png")
    (out / "theme.json").write_text(json.dumps(theme, indent=2) + "\n")


def main():
    pix.strip(icons()).save(ROOT / "icons.png")
    app_icon().save(ROOT / "icon.png")
    installer.build(ROOT)
    feral.build(ROOT)
    for look in LOOKS:
        if (ROOT / "looks" / (look.replace("-", "_") + ".py")).exists():
            build(look)


if __name__ == "__main__":
    main()
