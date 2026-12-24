<p align="center"><img src="art/icon.png" width="128" alt="A gremlin biting a sticky note"></p>
<h1 align="center">Gremlist</h1>
<p align="center">Desktop sticky notes, a to-do list and a pomodoro timer for Windows 10 and 11, in ordinary or unhinged pixel-art looks.</p>
<p align="center"><a href="https://github.com/JlordS32/gremlist/releases/latest/download/Gremlist-Setup.exe"><b>Download for Windows</b></a></p>

![Eight sticky notes, each with its own look and creature](docs/images/notes.png)

Gremlist is a free, open source sticky notes and to-do app for Windows, written in Rust. It can stand in for Windows Sticky Notes, and copies your old notes over. There is no account. Adding and ticking tasks is plain and quick. It starts out as an ordinary dark app, and can get as strange as you like.

- **Sticky notes** are separate windows. Put them anywhere, resize them, keep them on top. Press + for another. Write tasks or plain text, with bold, italic, underline and strikethrough.
- **Plain words become dates.** Type "send invoice friday 3pm" or "bins every monday". When it is due the note pops up and shakes, and its creature is not happy.
- **Quick add** from any program with Ctrl+Alt+N. Type, press Enter, carry on.
- **The Today note** holds the few things you picked for today and asks about what was left over.
- **Neglected notes go feral.** Ignore one for days and it grows moss, a web, and then teeth.
- **The dashboard** shows every task from every note in one list. One menu takes you to today's tasks, a single note, your progress, looks and settings. Search and sorting by date are built in.
- **The pomodoro** is its own little window that can stay on top. The eight ordinary looks show a progress ring. Each pixel look has its own prop: a candle melts, a boss loses health, toast browns.
- **On your phone.** Turn it on in Settings, scan the code, and see, tick and add tasks over your home Wi-Fi. No account and nothing to install.
- **Change the look** of the dashboard, the pomodoro and every note separately. There are twenty-two looks: eight ordinary ones (Light, Dark, Linen, Slate, Sage, Mono, Graphite and Navy), ten pixel-art ones, and four more you win by finishing tasks. Their creatures, tick boxes, things floating by, scenery and lettering can be mixed. Or press Surprise me.

![The dashboard, two notes and the pomodoro](docs/images/dashboard.png)

![The ordinary dark look](docs/images/dark.png)

![The Today note, a reminder and a feral note](docs/images/today.png)

![Three of the looks you win by finishing tasks: a duck, a space cow and a mimic](docs/images/unlocks.png)

![Six more ordinary looks](docs/images/neutral.png)

![The Progress page, two notes and the timer](docs/images/progress.png)

![The phone page: today's tasks, and every note in its own look](docs/images/phone.png)

Your notes stay on your PC, in one file, and never go to the internet. Once a day Gremlist asks GitHub whether a new version is out, and Settings can turn that off. The phone page is off until you turn it on, and works only on your own network.

## Use it

[Download `Gremlist-Setup.exe`](https://github.com/JlordS32/gremlist/releases/latest/download/Gremlist-Setup.exe), run it and press Install. It needs no administrator rights. To update, run the newer one. If you would rather not install anything, unpack the zip from the [releases page](https://github.com/JlordS32/gremlist/releases/latest) and run `gremlist.exe`.

Gremlist is not signed, so Windows may say it does not know the program. Choose More info, then Run anyway.

Coming from Windows Sticky Notes? Settings can copy your notes over. The [guide](docs/guide.md) covers everything it does.

## Build it

```
cargo build --release
```

## Documentation

- [Guide](docs/guide.md): every feature, shortcut and setting
- [Looks](docs/looks.md): how to make your own look
- [How it works](docs/how-it-works.md): for changing the code

MIT licence. The fonts have their own licences in `assets/fonts/licences`.
