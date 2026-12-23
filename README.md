<p align="center"><img src="art/icon.png" width="128" alt="A gremlin biting a sticky note"></p>
<h1 align="center">Gremlist</h1>
<p align="center">A to-do list that lives on your desktop as unhinged pixel-art sticky notes.</p>

![Eight sticky notes, each with its own look and creature](docs/images/notes.png)

Gremlist is a small Windows app written in Rust. Adding and ticking tasks is plain and quick. It starts out as an ordinary dark app, and can get as strange as you like.

- **Sticky notes** are separate windows. Put them anywhere, resize them, keep them on top. Press + for another.
- **The dashboard** shows every task from every note in one list, and what you finished each day.
- **The pomodoro** is its own little window that can stay on top. Light and Dark show a progress ring. Each pixel look has its own prop: a candle melts, a boss loses health, toast browns.
- **Dress up** the dashboard, the pomodoro and every note separately. There are twelve looks: two ordinary ones, Light and Dark, and ten pixel-art ones. Their creatures, tick boxes, floating bits, scenery and lettering can be mixed. Or press Surprise me.

![The dashboard, two notes and the pomodoro](docs/images/dashboard.png)

![The ordinary dark look](docs/images/dark.png)

Your notes stay on your PC, in one file. Gremlist never goes online.

## Use it

Run `gremlist.exe`. There is nothing to install. The [guide](docs/guide.md) covers everything it does.

## Build it

```
cargo build --release
```

## Documentation

- [Guide](docs/guide.md): every feature, shortcut and setting
- [Looks](docs/looks.md): how to make your own look
- [How it works](docs/how-it-works.md): for changing the code

MIT licence. The fonts have their own licences in `assets/fonts/licences`.
