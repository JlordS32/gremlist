# How it works

Gremlist is one Rust program built on [egui](https://github.com/emilk/egui). Repository rule: no comments in the code. Names say what the code does and these pages hold the explanations.

## Windows

egui ties a program's life to one main window. Ours is a hidden 1 x 1 window far off screen (`app.rs`). The dashboard, the pomodoro and every note are separate "deferred viewports", so each one redraws by itself and any of them can be closed. The hidden window wakes twice a second to save, run the pomodoro and open or close windows. On Windows it then waits in the tray, unless Settings says otherwise. Elsewhere the program ends when no window is left.

Windows that open because of a reminder, or in the morning, are created inactive so they never take the keyboard.

All windows share one `World` behind a lock. They all run on the same thread, so the lock is never contended.

On Windows, `platform.rs::remove_frames` takes over the message that sets the size of the frame, so the whole window is paper. Without that, Windows adds a thin line on top and a square shadow around notes that are not square.

Vertical sync is off on purpose. With it on, every open note would wait for the screen in turn. Redraws are paced by timers in `alive.rs::keep_moving` instead: about 9 a second when lively, none when a look is set to Still or has nothing that moves.

## Files

| File | Job |
| --- | --- |
| `model.rs` | Notes, tasks, looks and pomodoro rules. No drawing |
| `store.rs` | Saving, the backup, and letting only one copy run |
| `world.rs` | Shared state and everything a click can do |
| `theme.rs` | Reads and checks looks, built in or home made |
| `skin.rs` | Turns a look into textures, colours and fonts |
| `alive.rs` | Creatures, floating bits, sparks |
| `smooth.rs` | Vector drawing for smooth looks: note, tick box, icons, progress ring |
| `widgets.rs` | Buttons, icons, dragging and resizing |
| `rows.rs` | Task rows, plain text, the add row and the undo bar |
| `marks.rs` | Which letters are bold, italic, underlined or struck, and how that follows an edit |
| `styling.rs` | Draws styled text, the bar at the bottom of a note, and its keys |
| `stats.rs` | The Progress page |
| `when.rs` | Dates, repeats, and reading them from typed words |
| `details.rs` | The details of one task, and the line showing what was understood |
| `today.rs`, `quick.rs`, `review.rs`, `settings.rs` | The Today note, quick add, the week by week part of Progress, the Settings page |
| `feral.rs` | Moss, web, teeth and fading on neglected notes |
| `tray.rs` | Windows only: the tray icon and the shortcut |
| `phone.rs`, `phone.html` | The small web server for the phone, and the page it serves |
| `note.rs`, `board.rs`, `timer.rs`, `dressup.rs` | One for each screen |
| `sticky.rs` | Reads the notes of Windows Sticky Notes |
| `newer.rs` | Asks once a day whether a new version is out |
| `platform.rs` | Windows only: starting with Windows, screen size, the sounds, asking GitHub |
| `installer/gremlist.nsi`, `scripts/installer.sh` | The installer, and building it on Linux |
| `build.rs` | Packs `art/themes` into the program and makes the icon |

## Text

A row is a `Task`. One marked `plain` is a block of text that may hold several lines. `marks` lists runs of letters and their style as `[count, style]`, where style adds up 1 for bold, 2 for italic, 4 for underline and 8 for strikethrough. After each edit the old and new text are compared around the cursor, so styles stay on their letters.

Atkinson has a real bold font. The other fonts have none, so their bold letters are drawn twice, one point apart.

## Dates and reminders

`when.rs` takes the longest run of words at the end of a task that reads completely as dates, times, repeats and marks, and always leaves at least one word. A due date is a day number and an optional minute of the day, in local time, so it does not move when the time zone changes.

A task has `rung` once it has gone off, `ringing` until someone answers, and `snooze` for a later try. Setting a date that has already passed marks it as rung, so nothing goes off while you type.

Finishing a repeating task adds a copy with the next date, marked `asleep`, and remembers its id in `next`. `new_day` in `world.rs` runs once a day: it tidies finished repeats and opens Today.

`touched` on a note is the last time its tasks changed. `World::mark_touched` compares each note with the saved copy, so no screen has to remember to set it.

`best` is the most tasks ever finished and decides which looks are open. A look asks for a number with `unlock` in its `theme.json`.

## The tray and the shortcut

Both need a window that gets messages, so `tray.rs` runs a hidden one on its own thread. It sends one word, such as `add`, to the main thread and wakes it. `World::answer` acts on it, and so does a second copy of Gremlist started with `--add` or `--today`, which leaves the word in the `show` file.

## The phone page

Off by default. When it is on, `phone.rs` listens on the first free port from 4747 to 4756 with its own thread, and one short-lived thread per request, 24 at most. It uses only the standard library. `phone.html` is packed into the program and loads nothing from anywhere else.

- The address holds a random 128-bit key, kept in the settings. Without it every path answers 404. The code to scan is that address.
- Visitors from outside private address ranges are dropped before anything is read. IPv6 is not served.
- Requests are limited to 16 KB and 5 seconds.
- Paths under the key: the page itself, `all` (everything as JSON), `tick` and `add` (POST, both answer like `all`), `art/<look>.png` and `font/<name>`.
- The page asks for `all` every 4 seconds while it is visible. Task text is always set as text, never as markup, and the page's security policy forbids outside requests.
- The PC's own address is found by asking the system which network card it would use. No packet is sent.

## Moving a task

`World::carrying` holds the task being dragged, the window it left and the note it is over. Inside the dashboard the sidebar sets that note. Outside the window, `World::note_under` turns the pointer into real screen pixels and looks for the window there. When windows overlap it takes the one that stays on top, then the one used last. The window keeps getting the pointer while the button is down, so the drop is handled where the drag began.

## Windows Sticky Notes

The notes are in `%LOCALAPPDATA%\Packages\Microsoft.MicrosoftStickyNotes_*\LocalState\plum.sqlite`, an SQLite file. `sticky.rs` copies it and its `-wal` log into a folder beside our own notes, reads the copy and deletes it, so the original is never opened. SQLite is built in through `rusqlite`.

Microsoft does not document the format. What we rely on: the table `Note` with `Text`, `Id`, `IsOpen`, `DeletedAt` and `UpdatedAt`, and text where each paragraph starts with `\id=` and a UUID, and styles are switched with `\b`, `\i`, `\ul` and `\strike`, and off with a `0` or `\ulnone`. Only those signs are taken out. Anything else stays in the text.

`brought` in the saved data remembers which sticky note became which note, so a second copy skips those that are still here.

## New versions

`newer.rs` asks `api.github.com` for the latest release of the repository on its own thread, at the start and then every 24 hours, and compares the number with its own. Windows does the request through WinHTTP. No answer, or an odd one, says nothing. While there is no release GitHub answers 404, and the notice stays quiet.

## Saving

`World` keeps the last saved copy and compares once a second. A save writes a new file and then swaps it in, so a crash cannot leave half a file. Half-typed tasks are saved as drafts and become tasks at the next start.

A file that is damaged is copied aside and the backup is used, with a warning on the dashboard. A file that exists but cannot be opened stops the start with a message, because loading the backup then would overwrite good notes.

A second copy of Gremlist cannot get the lock on `running.lock`. It leaves a file called `show` and exits, and the first copy opens its dashboard.

## Art

Everything under `art/themes`, and the icons, is made by `python3 art/make.py`, which needs Pillow. Change the scripts, not the pictures. The format is in [looks](looks.md).

Notes are drawn at a whole number of screen pixels for each art pixel, and shrink to a whole number of repeats of the frame, so pixels are always square and nothing is cut.

A look marked `smooth` may have no pictures. `skin.rs` then leaves that part of the `Dress` empty, and each screen draws the vector version from `smooth.rs` or skips it. The check is per part, so parts from pixel and smooth looks mix freely.

A saved look with no theme or movement written down reads as Gremlin (its id is `plain`) and Lively, the defaults before Dark, so old files never change.

## Tests

`cargo test` covers reading dates, repeats, reminders, neglect, the pomodoro rules, splitting and pasting tasks, saving and recovering, every built-in look, mixing smooth and pixel looks, and text contrast across colour settings.

## Checking it on real Windows

The Release workflow runs for every version tag, and by hand from the Actions page. It runs the tests on a GitHub Windows machine, then `scripts/screenshots.ps1` starts Gremlist there with the made-up notes in `scripts/sample.json`, takes pictures, lists its windows and measures its processor use. The pictures are in the run's `screenshots` file. That machine has no graphics card, so the script puts [Mesa](https://github.com/pal1000/mesa-dist-win) beside the program. People using Gremlist never need that.

## Releases

Raise the version in `Cargo.toml`, rewrite [release-notes.md](release-notes.md), and push a tag such as `v0.1.0`. `.github/workflows/release.yml` tests, builds and attaches the installer and the zip.

### The installer

`installer/gremlist.nsi` is an [NSIS](https://nsis.sourceforge.io) script. On Linux, `scripts/installer.sh <exe> <output>` builds it and takes the version from `Cargo.toml`.

- It installs for one user, so it never asks for administrator rights.
- Before it copies anything it runs the new `gremlist.exe --quit`. That leaves `quit` in the `show` file and waits up to 15 seconds for the lock, so the running copy saves first, from wherever it was started. If that fails the installer stops and changes nothing.
- If Start with Windows was on, it is pointed at the installed copy.
- The uninstaller removes only the files the installer made, and never the notes.
- The pictures come from `art/installer.py`.
