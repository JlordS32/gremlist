# Guide

## Sticky notes

Each note is its own window. Drag it by the top bar, or by its creature if it has one. Resize it from the sides, the bottom or the bottom right corner.

| Do this | To |
| --- | --- |
| Press + or Ctrl+N | Open a new note |
| Type in the last row and press Enter | Add a task |
| Press Enter inside a task | Split it in two |
| Press Backspace in an empty task | Remove it |
| Paste several lines | Add one task for each line |
| Click a tick box | Finish a task, or bring it back |
| Drag a tick box up or down | Move the task, on sticky notes only |
| Point at a task | Show the pomodoro and delete buttons |
| Click the creature | Cheer it up |
| Press X | Put the note away. It stays in the dashboard |

Clicking into a note shows a small bar at the bottom. Select words and press a button, or press it first and then type.

| Button | Keys | What it does |
| --- | --- | --- |
| B | Ctrl+B | Bold |
| I | Ctrl+I | Italic |
| U | Ctrl+U | Underline |
| S | Ctrl+T | Strikethrough |
| Tick box | Ctrl+Shift+L | Turns the task into plain text, or the chosen lines of plain text into tasks |

The first four keys also work on tasks in the dashboard. An unfinished new task loses its styles only if Gremlist is stopped by force.

### Plain writing

Press Or just write in an empty note, or use the tick box button, to write without tick boxes. Enter starts a new line and pasted text stays as it is. A note can hold both text and tasks. Plain text stays on its note: it is not listed or counted in the dashboard.

The three dots open the note's menu: stay on top, dress up, pomodoro, all my tasks, clear finished, and delete.

A task you typed without pressing Enter is kept too, when you put the note away or quit.

Clearing finished tasks only hides them from the note. They stay in the dashboard under Done.

## Dashboard

Everything lists the open tasks from all notes. Click a note on the left to see only its tasks. The small note symbol beside each name puts that note on the desktop or takes it away.

A task typed while Everything is chosen goes to a note called Inbox, which is made the first time.

Done lists finished tasks by day, with the note they came from and how many pomodoros they took.

Progress counts finished tasks: today, this week from Monday, all time, and how many days in a row you finished something. Below are a bar for each of the last 14 days and how much of each note is finished. Point at a day to see its number. Choose a note on the left to count only that note. Deleting a finished task keeps it in the count for Everything.

Closing the dashboard leaves your notes and the pomodoro on the desktop. To bring the dashboard back, open Gremlist again or choose All my tasks in any note. Gremlist stops when nothing is left open, or when you press Quit. If a pomodoro is running it stays awake, and the pomodoro comes back when the round ends.

Start with Windows opens your notes, without the dashboard, when you sign in.

## Pomodoro

Press play. After 25 minutes of focus it plays a sound and offers a 5 minute break, and every fourth break lasts 15 minutes. The next part waits for you to press play. The pin keeps the window on top of everything, and it starts switched on. The three dots change the lengths and the sound.

To count pomodoros for a task, point at the task and press the clock.

If Gremlist is closed when a round ends, that round does not count.

## Dress up

Pick what to dress along the top: the dashboard, the pomodoro, new notes, or one note.

- **Looks** change everything at once. Light, Dark, Linen, Slate, Sage, Mono, Graphite and Navy are ordinary ones, with no creatures, floating bits, sparks or movement. Dark is what Gremlist starts with.
- **Mix and match** takes the creature, tick boxes, floating bits, scenery or lettering from another look.
- **Go further** has weirdness, colour, pixel size, text size, see-through and text colour. Weirdness set to Still stops all movement, and the ordinary looks start that way. Pixel size only shows when the look has something made of pixels. Unhinged adds creatures from other looks.
- **Wardrobe** keeps looks you like under a name.

Text is darkened or lightened when a colour change would make it hard to read. Two settings are up to you: your own text colour, and see-through, which lets the desktop show behind the writing.

## Undo

Deleting a task or a note, clearing finished tasks, and Use this everywhere can each be undone for 8 seconds with the bar at the bottom of the window. A deleted note's bar is in the dashboard.

## Where things are kept

Everything is in `%APPDATA%\Gremlist`.

| File | What it is |
| --- | --- |
| `gremlist.json` | Your notes, looks and settings |
| `gremlist.backup.json` | A copy made each time Gremlist starts, and once a day while it runs |
| `damaged-*.json` | A file that could not be read, kept so nothing is lost |
| `themes` | Your own looks. See [looks](looks.md) |

Set `GREMLIST_HOME` to use another folder.
