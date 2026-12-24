# Guide

## Installing, updating and removing

`Gremlist-Setup.exe` puts Gremlist in your own user folder, `%LOCALAPPDATA%\Programs\Gremlist`, and in the Start menu. It needs no administrator rights. The last page offers a desktop shortcut.

To update, run the newer setup. It closes Gremlist, replaces it and leaves your notes and settings alone. If you used the plain `gremlist.exe` before, the setup finds the same notes, and Start with Windows moves to the installed copy. You can then delete the old file.

To remove it, use Installed apps in Windows Settings. Your notes stay in `%APPDATA%\Gremlist` until you delete that folder.

`Gremlist-Setup.exe /S` installs without any windows.

When a new version is out, All tasks says so, with a button for its download page. Skip this version hides that until the next one. Gremlist asks GitHub once a day, and sends nothing about you or your tasks. Settings can turn it off.

## Bringing in Windows Sticky Notes

Open Settings and find Windows Sticky Notes. **Copy as tasks** makes one note for each sticky note and one task for each line. Lines you struck through arrive finished. **Copy as plain text** keeps the lines as writing, without tick boxes.

- Bold, italic, underline and strikethrough come along. Pictures and colours do not.
- Notes that were open show up on the desktop. The others are in the dashboard.
- Your Sticky Notes are only read, never changed.
- Pressing it again copies only what is not here yet. The bar at the bottom undoes the whole copy for 20 seconds.
- It reads the Sticky Notes app that comes with Windows 10 and 11. It cannot read notes that exist only online, or the older `.snt` files.

## Sticky notes

Each note is its own window. Drag it by the top bar, or by its creature if it has one. Resize it from the sides, the bottom or the bottom right corner.

| Do this | To |
| --- | --- |
| Press + or Ctrl+N | Open a new note. Type its title, then press Enter for the first task |
| Type in the last row and press Enter | Add a task |
| Press Enter inside a task | Split it in two. In the dashboard and Today, Enter only saves |
| Press Esc in a menu or a task's details | Go back |
| Press Backspace in an empty task | Remove it |
| Paste several lines | Add one task for each line |
| Click the empty part of a note | Write at the end |
| Click a tick box | Finish a task, or bring it back |
| Drag a tick box up or down | Reorder the tasks, on sticky notes only |
| Drag a tick box onto another sticky note | Move the task there |
| Drag a tick box onto a note's name in the dashboard | Move the task there |
| Click the three dots beside a task | Set a date, reminder, repeat, priority or steps, or pick another note for it |
| Point at a task | Also show the delete and timer buttons |
| Click the creature | Cheer it up |
| Press X | Hide the note. It stays in the dashboard |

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

Press Or just write in an empty note, or use the tick box button, to write without tick boxes. Enter starts a new line and pasted text stays as it is. A note can hold both text and tasks. The dashboard shows plain text on the note's own page and in search. It is not counted as a task.

The three dots at the top open the note's menu. The first part is about this note: stay on top, change look, hide finished tasks, and delete. The second part opens the dashboard, Today or the pomodoro timer. The Today note has the same menu.

A task you typed without pressing Enter is kept too, when you hide the note or quit.

Hidden finished tasks stay in the dashboard under Finished.

## Dates, repeats and what matters

End a new task with words like these and Gremlist takes them out of the text and remembers them. What it understood shows under the line while you type. Press the X beside it to keep your words exactly as typed.

| Type | It means |
| --- | --- |
| `today`, `tomorrow`, `tonight` | Tonight is 8 pm |
| `friday`, `next friday`, `24 dec`, `2027-01-05` | That day. `next friday` is the one in next week |
| `3pm`, `at 3`, `15:30`, `noon` | The next time the clock says so. `at 3` is the afternoon |
| `friday 3pm`, `3pm friday` | Both, in either order |
| `in 2 hours`, `in 45m`, `in 3 days`, `next week` | From now. Next week is Monday |
| `every day`, `every weekday`, `every monday 9am`, `every month` | It comes back |
| `!` or `!!` | Important or urgent |

This also works when you change the words of a task you already have. Only the end of the task is read, so "friday drinks with Sam" stays as it is. Lone "sat" and "sun" are left alone too: write "on sun" or "saturday".

Click the three dots beside a task, or the small line under it, to open its **details**: date, repeat, priority, steps, the note it is on, time spent, and delete. For a task with a later date, Work on it today puts it on the Today page and keeps its date. Ticking the task does not need its steps to be ticked.

### Reminders

When a task is due, its note opens, stays on top, shakes and plays a sound, and its creature turns red. A day without a time rings at 9 am. It does not take over your keyboard. The bar in the note has four answers: Done, 10 min to be told again, 1 day to move it to tomorrow, and the cross to stop the fuss and leave the task as it is.

A reminder missed while Gremlist was off rings when it starts.

### Repeating tasks

Finishing one makes the next. It hides until its day, and until then you find it in All tasks, sorted by date. The finished copy leaves the note the next day. Bringing it back removes the copy that was made.

### Neglected notes

A note with something waiting in it goes feral when nobody touches it: moss after 3 days, a spider's web after 5, teeth and eyes after 8. Finishing, adding or changing a task calms it. Moving a date does not. Tasks with a date in the future do not count until that day. The ordinary looks only fade. Settings can turn it off.

## Quick add

Press Ctrl+Alt+N in any program. Type the task, press Enter, and carry on. It goes to Inbox. Tab picks another note, Shift+Enter adds it and stays open, Esc closes. The shortcut can be changed in Settings.

## Today

The Today note shows the tasks you picked for today and everything due or late. It is a page in the dashboard and also a note you can put on the desktop, from that page or from a note's menu.

- **Choose from my tasks** lists your tasks with a tick box each. Tick what you want to do today, then press Done choosing.
- **Move unfinished to tomorrow** moves what you picked and did not finish. Those tasks stand under Tomorrow until then.
- The next day, unfinished ones ask: Today, Tomorrow or Let go.
- A task typed here goes to Inbox and into today, unless you type another date.
- The bottom line counts what you finished today and how many days in a row.

Once you have used it, it opens by itself each morning. Settings can turn that off.

## Dashboard

The dashboard is one window that shows the tasks from all your notes. The menu on the left picks what you see, one page at a time.

| Menu | What it shows |
| --- | --- |
| New note | Opens a new sticky note on the desktop |
| Search (Ctrl+F) | Tasks, steps, plain text and note names that hold the word, with finished tasks at the end. Search for `!` to see what matters |
| All tasks | Open tasks from every note, sorted by note or by date |
| Today | The same list as the Today note |
| Your notes | One note's tasks. Point at a name to show the note on the desktop or hide it |
| Progress | How much you finished |
| Looks | How the windows look |
| Settings | Shortcut, reminders, phone, and Quit |
| Pomodoro timer | Opens the timer on the desktop |

Type in the box at the top of a page to add a task. In All tasks and Today it goes to a note called Inbox, which is made the first time. On a note's page it goes to that note.

**To do** and **Finished** switch between open and finished tasks. Finished ones are listed by day, with the note they came from and how many pomodoros they took.

A note's page also has buttons to show or hide it on the desktop, change its look, or delete it. Click its name at the top to rename it.

Sorted by date, tasks are grouped as Late, Today, Tomorrow, the next 7 days, Later and No date.

### Progress

Overview counts finished tasks: today, this week from Monday, all time, and how many days in a row you finished something. Below are a bar for each of the last 14 days and how much of each note is finished. Point at a day to see its number. Deleting a finished task keeps it in the count.

Week by week looks at one week, from Monday: tasks finished against the week before, time in focus, days with something finished, where it went, and the tasks that took most time. This week also lists what is late or has waited for a week. Click one to change it. Earlier goes back in time.

### Closing it

Closing the dashboard leaves your notes and the timer on the desktop. To bring it back, open Gremlist again or choose Dashboard in any note's menu. With every window closed, Gremlist waits by the Windows clock so reminders and the shortcut still work. Click its icon there for the dashboard, or right-click for the menu. Quit, in Settings and in that menu, stops it, and nothing can remind you after that.

## Settings

Start with Windows opens your notes without the dashboard when you sign in. The other settings are whether Gremlist keeps running when every window is closed, the quick add shortcut, the reminder sound, opening Today each morning, neglected notes, copying Windows Sticky Notes, news of new versions, and tasks on your phone. Quit is here too.

## On your phone

Open Settings, tick "Show my tasks on my phone" and scan the code with the phone's camera. The page shows today's tasks and every note in its own look. You can tick tasks and add new ones, with dates in plain words as on the PC. Changes show on both within a few seconds. To keep it handy, choose "Add to Home screen" in the phone's browser.

- The phone must be on the same Wi-Fi, and the PC must be on with Gremlist running.
- The first time, Windows may ask whether Gremlist may use the network. Allow private networks. If the page does not open, check that Windows calls your Wi-Fi a private network.
- Anyone on your Wi-Fi who has the code can see and change your tasks. "Make a new code" locks out every phone that used the old one.
- The page is not encrypted beyond your Wi-Fi's own password, so leave it off on a public or shared network.
- If the page stops working after the router restarts, the PC may have a new address. Scan the code again.
- The page cannot delete tasks, change dates or change looks.

## Pomodoro

Press play. After 25 minutes of focus it plays a sound and offers a 5 minute break, and every fourth break lasts 15 minutes. The next part waits for you to press play. The pin keeps the window on top of everything, and it starts switched on. The three dots change the lengths and the sound. A new length counts from when the round began, so ten minutes in, changing 25 to 40 leaves 30.

To count pomodoros for a task, point at the task and press play, or choose Start the timer in its details. The pomodoro starts at once.

The focus time of that task adds up and shows under it, also for rounds you did not finish. Pausing stops the count.

If Gremlist is closed when a round ends, that round does not count.

## Looks

First choose what to change: the dashboard, the pomodoro timer, the Today note, every new note, or one note. Use on everything gives them all the same look.

The page has these:

- **Looks** change everything at once. Light, Dark, Linen, Slate, Sage, Mono, Graphite and Navy are ordinary ones, with no creatures, floating bits, sparks or movement. Dark is what Gremlist starts with.
- **Prizes** are four looks you win by finishing tasks: Bog Witch at 10, Space Cow at 25, Mimic at 50 and Elder Duck at 100. Each brings its creature, scenery and pomodoro prop. Won looks stay won.
- **Your saved looks** keeps looks you like under a name.

**Fine-tune it** opens its own page, with the example always in view:

- **Size, movement and colour** has text size, movement, colours, see-through, text colour and pixel size. Movement set to Still stops all movement, and the ordinary looks start that way. Pixel size only shows when the look has something made of pixels. Unhinged adds creatures from other looks.
- **Mix parts from other looks** takes the creature, tick boxes, things floating by, scenery or lettering from another look.

Reset fine-tuning shows once you changed something, and takes the look back to how it came.

Text is darkened or lightened when a colour change would make it hard to read. Two settings are up to you: your own text colour, and see-through, which lets the desktop show behind the writing.

## Undo

Deleting or moving a task, deleting a note, copying Sticky Notes, hiding finished tasks, Move unfinished to tomorrow, and Use on everything can each be undone for 20 seconds with the bar at the bottom of the window, or with Ctrl+Z when you are not typing. A deleted note's bar is in the dashboard.

## Where things are kept

Everything is in `%APPDATA%\Gremlist`.

| File | What it is |
| --- | --- |
| `gremlist.json` | Your notes, looks and settings |
| `gremlist.backup.json` | A copy made each time Gremlist starts, and once a day while it runs |
| `damaged-*.json` | A file that could not be read, kept so nothing is lost |
| `themes` | Your own looks. See [looks](looks.md) |

Set `GREMLIST_HOME` to use another folder.

`gremlist.exe --add` opens quick add and `gremlist.exe --today` opens Today, for your own shortcuts and scripts. `gremlist.exe --quit` closes the running copy and waits until it has saved.
