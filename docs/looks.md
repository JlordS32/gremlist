# Looks

A look is a folder with one `theme.json` and a few small PNG files. The built-in looks live in `art/themes/<id>/`. Gremlist also reads the same kind of folder from the `themes` folder next to its saved notes, so anyone can add a look without touching the code. Start Gremlist again to load it. If a look is broken it is skipped, and `themes/problems.txt` says why.

A smooth look (see below) needs no pictures at all. All other art is pixel art drawn at 1x with hard edges. The app enlarges it 2 to 5 times with no smoothing. PNGs are 32-bit with alpha. Half-transparent pixels are allowed, because the windows are see-through.

A strip is one PNG holding equal-width frames side by side.

## Files

| File | What it is |
| --- | --- |
| `frame.png` | The sticky note itself, as a nine-slice strip. Can be animated. |
| `critter.png` | The creature that lives on the note. A strip of `idle`, `walk` and `cheer` frames. It faces right. |
| `tick.png` | The tick box. A strip: first frame is empty, last frame is done, the ones between play when a task is ticked. |
| `burst.png` | A strip of small bits that fly out when a task is ticked. |
| `drift.png` | A strip of small things that float about behind the text. |
| `timer.png` | The pomodoro prop. A strip of 32 x 32 frames that tells the story of one round: the first frame is the start of the round, the last is the end. |
| `sky.png` | The dashboard background. Repeats in both directions, so it must be seamless. |
| `horizon.png` | A strip of scenery along the bottom of the dashboard. Repeats sideways, so it must be seamless. Transparent above the scenery. |

`art/icons.png` is shared by every look: white 9 x 9 icons in this order: plus, menu (three dots), close, bin, change look (paint brush), dashboard (four squares), back arrow, dice, pin, note, clock, play, pause, skip, minus, sun, gear, search, chart, restart (circular arrow). The app tints them.

## Smooth looks

`"smooth": true` in `theme.json` makes a look an ordinary app: rounded corners, line icons and flat colour, drawn by Gremlist itself. Eight are built in (Light, Dark, Linen, Slate, Sage, Mono, Graphite and Navy), and each is only a `theme.json`.

A smooth look needs `name`, `font`, `colors` and `words`. `cheers` may be left out. Every PNG is optional, and what is left out is drawn or skipped:

| Missing file | What happens |
| --- | --- |
| `frame.png` | A rounded note with a border and a coloured strip for the buttons |
| `tick.png` | A rounded square with a drawn check mark |
| `timer.png` | A progress ring with the time in the middle |
| `sky.png` | One flat colour |
| `horizon.png` | No scenery, and no creatures walking along the dashboard |
| `critter.png` | No creature, and no empty space above the note |
| `drift.png` | Nothing floats |
| `burst.png` | No sparks |

A PNG that is supplied works as in any other look and needs its section in `theme.json`.

Two extra colours are read by smooth looks: `strip` for the bar at the top of a note (`accent` if left out) and `line` for thin borders.

## Looks you win

`"unlock": 25` in `theme.json` keeps a look locked until that many tasks have been finished. Until then the Looks page shows its shape in one colour with how many are left to go. Leave it out and the look is open from the start. Four built-in looks use it: `bog-witch` (10), `space-cow` (25), `mimic` (50) and `elder-duck` (100).

## Feral art

`art/feral/` holds what grows on a neglected note, shared by every pixel look: `moss.png` along the top, `web.png` in the corner, then `teeth.png` along the bottom and `eyes.png` above them. `art/feral.py` draws them. Smooth looks fade instead.

## The nine-slice

`slice` is `[left, top, right, bottom]` in pixels. Corners are drawn once. The edges and the centre are repeated, never stretched. The app shrinks the drawn note to a whole number of repeats, so nothing is cut off. Keep the repeating middle between 4 and 16 pixels wide and tall.

Silhouettes can be odd: ears, drips, wavy hems and torn paper all belong in the corners and edges. Whatever is transparent shows the desktop.

`bar` is `[left, y, right, height]`: how far in from the left, how far down, how far in from the right, and how tall the strip is that holds the buttons. Buttons need a height of at least 11.

`body` is `[left, top, right, bottom]`: how far in from each side the writing starts.

## theme.json

```json
{
  "name": "Ghost",
  "font": "jersey",
  "frame": { "frames": 4, "fps": 5, "slice": [12, 20, 12, 14], "bar": [8, 5, 8, 12], "body": [9, 20, 9, 13] },
  "critter": { "frames": 8, "idle": [0, 2], "walk": [2, 4], "cheer": [6, 2], "fps": 5, "sink": 1, "floats": true },
  "tick": { "frames": 5 },
  "burst": { "frames": 3 },
  "timer": { "frames": 9 },
  "drift": { "frames": 2, "motion": "rise", "count": 6 },
  "colors": {
    "paper": "#e8ecff", "ink": "#23203a", "faint": "#7d7aa0", "accent": "#7a4dff", "bar_ink": "#23203a",
    "sky": "#14122b", "sky_ink": "#e8ecff", "panel": "#221f42", "panel_ink": "#e8ecff"
  },
  "words": {
    "title": "Name this haunting",
    "task": "What still haunts you?",
    "empty": "Nothing here. Suspicious.",
    "done": "At peace",
    "cheers": ["Boo-tiful", "Exorcised", "Rest in peace"],
    "focus": "Haunting hour",
    "rest": "Back to the crypt"
  }
}
```

- `font` is one of `pixelify`, `jersey`, `vt323`, `silkscreen`, `pressstart`, `creepster`, `patrick`, `atkinson`.
- `focus` and `rest` are the pomodoro's words for working and for a break, 18 letters at most.
- `sink` is how many pixels the critter's feet overlap the top edge of the note.
- `floats` makes the critter bob up and down.
- `idle`, `walk` and `cheer` are `[first frame, how many]`.
- `motion` is `rise`, `fall`, `drift` (sideways), `twinkle` (stays put, blinks) or `swim` (sideways, bobbing). `count` is how many are on screen at once.
- `paper` must match the colour the writing sits on in `frame.png`. `ink` on `paper` needs a contrast of 4.5 or more, `faint` on `paper` 3 or more, and so do `sky_ink` on `sky` and `panel_ink` on `panel` at 4.5.
