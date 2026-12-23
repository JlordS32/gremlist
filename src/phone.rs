use std::{
    hash::{BuildHasher, RandomState},
    io::{Read, Write},
    net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use eframe::egui::{Color32, Context, ViewportId};
use serde::{Deserialize, Serialize};

use crate::{
    rows,
    skin::{FONTS, Palette},
    theme::Part,
    when,
    world::{World, now},
};

const PORTS: std::ops::Range<u16> = 4747..4757;
const BIGGEST_HEAD: usize = 16 * 1024;
const BIGGEST_BODY: usize = 16 * 1024;
const PATIENCE: Duration = Duration::from_secs(5);
const MOST_VISITS: usize = 24;
const PAGE: &str = include_str!("phone.html");
const POLICY: &str = "default-src 'none'; img-src 'self' data:; font-src 'self'; connect-src 'self'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";

#[derive(Default)]
pub struct Doing {
    pub address: Option<String>,
    pub no_network: bool,
}

#[derive(Default)]
pub struct Phone {
    open: Option<Open>,
    looked: Option<Instant>,
    failed: bool,
}

struct Open {
    port: u16,
    stop: Arc<AtomicBool>,
}

impl Phone {
    pub fn follow(&mut self, world: &mut World, shared: &Arc<Mutex<World>>, ctx: &Context) {
        if !world.data.settings.phone {
            if let Some(open) = self.open.take() {
                open.close();
            }
            (self.looked, self.failed) = (None, false);
            world.phone = Doing::default();
            return;
        }
        let fresh_key = world.data.settings.phone_key.is_empty();
        if fresh_key {
            world.data.settings.phone_key = new_key();
        }
        if self.open.is_none() && !self.failed {
            self.open = Open::start(shared.clone(), ctx.clone());
            self.failed = self.open.is_none();
        }
        let recent = |at: Instant| at.elapsed() < Duration::from_secs(5);
        if !fresh_key && self.looked.is_some_and(recent) {
            return;
        }
        self.looked = Some(Instant::now());
        let home = home_address();
        world.phone = Doing {
            no_network: home.is_none(),
            address: home.zip(self.open.as_ref()).map(|(ip, open)| {
                let key = &world.data.settings.phone_key;
                format!("http://{ip}:{}/{key}/", open.port)
            }),
        };
    }
}

impl Open {
    fn start(world: Arc<Mutex<World>>, ctx: Context) -> Option<Self> {
        let door = PORTS.into_iter().find_map(|port| {
            TcpListener::bind(SocketAddr::from((Ipv4Addr::UNSPECIFIED, port))).ok()
        })?;
        let port = door.local_addr().ok()?.port();
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = stop.clone();
        thread::Builder::new()
            .spawn(move || {
                let visits = Arc::new(AtomicUsize::new(0));
                for visit in door.incoming() {
                    if stopped.load(Ordering::Relaxed) {
                        return;
                    }
                    let Ok(visit) = visit else {
                        thread::sleep(Duration::from_millis(100));
                        continue;
                    };
                    let near = visit.peer_addr().is_ok_and(|peer| is_near(peer.ip()));
                    if !near || visits.load(Ordering::Relaxed) >= MOST_VISITS {
                        continue;
                    }
                    visits.fetch_add(1, Ordering::Relaxed);
                    let (world, ctx, counted) = (world.clone(), ctx.clone(), visits.clone());
                    let started = thread::Builder::new().spawn(move || {
                        serve(visit, &world, &ctx);
                        counted.fetch_sub(1, Ordering::Relaxed);
                    });
                    if started.is_err() {
                        visits.fetch_sub(1, Ordering::Relaxed);
                    }
                }
            })
            .ok()?;
        Some(Self { port, stop })
    }

    fn close(self) {
        self.stop.store(true, Ordering::Relaxed);
        let me = SocketAddr::from((Ipv4Addr::LOCALHOST, self.port));
        let _ = TcpStream::connect_timeout(&me, Duration::from_millis(200));
    }
}

fn new_key() -> String {
    let part = || RandomState::new().hash_one(now());
    format!("{:016x}{:016x}", part(), part())
}

fn home_address() -> Option<Ipv4Addr> {
    let probe = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    probe.connect((Ipv4Addr::new(10, 254, 254, 254), 1)).ok()?;
    match probe.local_addr().ok()?.ip() {
        IpAddr::V4(ip) if !ip.is_unspecified() && !ip.is_loopback() => Some(ip),
        _ => None,
    }
}

fn is_near(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => ip.is_private() || ip.is_loopback() || ip.is_link_local(),
        IpAddr::V6(_) => false,
    }
}

struct Ask {
    post: bool,
    path: String,
    body: Vec<u8>,
}

struct Reply {
    status: &'static str,
    kind: &'static str,
    keep: bool,
    body: Vec<u8>,
}

impl Reply {
    fn no(status: &'static str) -> Self {
        Self {
            status,
            kind: "text/plain; charset=utf-8",
            keep: false,
            body: status.into(),
        }
    }

    fn good(kind: &'static str, keep: bool, body: Vec<u8>) -> Self {
        Self {
            status: "200 OK",
            kind,
            keep,
            body,
        }
    }
}

fn serve(mut visit: TcpStream, world: &Mutex<World>, ctx: &Context) {
    let _ = visit.set_read_timeout(Some(PATIENCE));
    let _ = visit.set_write_timeout(Some(PATIENCE));
    let reply = match read_ask(&mut visit) {
        Ok(ask) => answer(&ask, world, ctx),
        Err(status) => Reply::no(status),
    };
    let keep = if reply.keep {
        "private, max-age=86400"
    } else {
        "no-store"
    };
    let head = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: {keep}\r\nContent-Security-Policy: {POLICY}\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nConnection: close\r\n\r\n",
        reply.status,
        reply.kind,
        reply.body.len(),
    );
    let _ = visit.write_all(head.as_bytes());
    let _ = visit.write_all(&reply.body);
    let _ = visit.flush();
}

fn read_ask(visit: &mut impl Read) -> Result<Ask, &'static str> {
    const BAD: &str = "400 Bad Request";
    let begin = Instant::now();
    let mut got = Vec::new();
    let mut piece = [0; 2048];
    let mut more = |got: &mut Vec<u8>| -> Result<(), &'static str> {
        if begin.elapsed() > PATIENCE {
            return Err("408 Request Timeout");
        }
        match visit.read(&mut piece) {
            Ok(0) | Err(_) => Err(BAD),
            Ok(count) => {
                got.extend_from_slice(&piece[..count]);
                Ok(())
            }
        }
    };
    let end = loop {
        if let Some(at) = got.windows(4).position(|four| four == b"\r\n\r\n") {
            break at;
        }
        if got.len() > BIGGEST_HEAD {
            return Err("431 Request Header Fields Too Large");
        }
        more(&mut got)?;
    };
    let head = String::from_utf8_lossy(&got[..end]).into_owned();
    let mut lines = head.split("\r\n");
    let mut first = lines.next().unwrap_or_default().split(' ');
    let post = match first.next() {
        Some("GET") => false,
        Some("POST") => true,
        _ => return Err("405 Method Not Allowed"),
    };
    let path = first.next().ok_or(BAD)?;
    let path = path.split('?').next().unwrap_or_default().to_owned();
    let length = lines
        .filter_map(|line| line.split_once(':'))
        .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
        .map_or(Ok(0), |(_, value)| value.trim().parse::<usize>())
        .map_err(|_| BAD)?;
    if length > BIGGEST_BODY {
        return Err("413 Content Too Large");
    }
    let mut body = got.split_off(end + 4);
    while body.len() < length {
        more(&mut body)?;
    }
    body.truncate(length);
    Ok(Ask { post, path, body })
}

#[derive(Deserialize)]
struct Tick {
    id: u64,
    done: bool,
}

#[derive(Deserialize)]
struct Add {
    note: Option<u64>,
    text: String,
    #[serde(default)]
    today: bool,
}

fn same(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.bytes()
            .zip(b.bytes())
            .fold(0, |all, (x, y)| all | (x ^ y))
            == 0
}

fn answer(ask: &Ask, world: &Mutex<World>, ctx: &Context) -> Reply {
    let mut world = world
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let settings = &world.data.settings;
    let (key, rest) = ask
        .path
        .strip_prefix('/')
        .unwrap_or_default()
        .split_once('/')
        .unwrap_or_default();
    if !settings.phone || settings.phone_key.is_empty() || !same(key, &settings.phone_key) {
        return Reply::no("404 Not Found");
    }
    let json = "application/json";
    match (ask.post, rest) {
        (false, "") => Reply::good("text/html; charset=utf-8", false, PAGE.into()),
        (false, "all") => Reply::good(json, false, everything(&world)),
        (true, "tick") => {
            let Ok(tick) = serde_json::from_slice::<Tick>(&ask.body) else {
                return Reply::no("400 Bad Request");
            };
            let Some(task) = world.data.task(tick.id).filter(|t| !t.plain) else {
                return Reply::no("404 Not Found");
            };
            if task.open() && tick.done {
                world.data.finish(tick.id, now());
            } else if !task.open() && !tick.done {
                world.data.unfinish(tick.id);
            }
            wake(&world, ctx);
            Reply::good(json, false, everything(&world))
        }
        (true, "add") => {
            let Ok(add) = serde_json::from_slice::<Add>(&ask.body) else {
                return Reply::no("400 Bad Request");
            };
            let (_, plan) = when::read(&add.text, when::local(now()));
            world.add_from_phone(add.note, &add.text, add.today && plan.due.is_none());
            wake(&world, ctx);
            Reply::good(json, false, everything(&world))
        }
        (false, rest) => thing(&world, rest).unwrap_or(Reply::no("404 Not Found")),
        _ => Reply::no("404 Not Found"),
    }
}

fn wake(world: &World, ctx: &Context) {
    ctx.request_repaint_of(ViewportId::ROOT);
    for win in world.windows() {
        ctx.request_repaint_of(win.viewport());
    }
}

fn thing(world: &World, name: &str) -> Option<Reply> {
    if let Some(font) = name.strip_prefix("font/") {
        let (.., bytes) = FONTS.iter().find(|(id, ..)| *id == font)?;
        return Some(Reply::good("font/ttf", true, bytes.to_vec()));
    }
    let id = name.strip_prefix("art/")?.strip_suffix(".png")?;
    let theme = world.skins.themes.iter().find(|t| t.id == id)?;
    let mut png = std::io::Cursor::new(Vec::new());
    theme
        .art
        .get(&Part::Critter)?
        .write_to(&mut png, image::ImageFormat::Png)
        .ok()?;
    Some(Reply::good("image/png", true, png.into_inner()))
}

#[derive(Serialize)]
struct Everything {
    day: String,
    done_today: usize,
    board: Board,
    notes: Vec<Sheet>,
}

#[derive(Serialize)]
struct Board {
    paper: String,
    ink: String,
    faint: String,
    accent: String,
    panel: String,
    panel_ink: String,
}

#[derive(Serialize)]
struct Sheet {
    id: u64,
    name: String,
    pixel: bool,
    theme: String,
    hue: i32,
    font: String,
    paper: String,
    ink: String,
    faint: String,
    accent: String,
    strip: String,
    ask: String,
    critter: Option<Critter>,
    tasks: Vec<Row>,
}

#[derive(Serialize)]
struct Critter {
    frames: u32,
    idle: [u32; 2],
    cheer: [u32; 2],
    fps: f32,
}

#[derive(Serialize)]
struct Row {
    id: u64,
    text: String,
    done: bool,
    plain: bool,
    when: String,
    late: bool,
    urgent: u8,
    today: bool,
}

fn hex(color: Color32) -> String {
    let [r, g, b, _] = color.to_array();
    format!("#{r:02x}{g:02x}{b:02x}")
}

fn everything(world: &World) -> Vec<u8> {
    let stamp = now();
    let today = when::day_of(stamp);
    let date = when::date(today);
    let palette = world.skins.palette(&world.data.board_look);
    let all = Everything {
        day: date.format("%A %-d %B").to_string(),
        done_today: world
            .data
            .done_days()
            .iter()
            .filter(|d| **d == date)
            .count(),
        board: board(&palette),
        notes: world
            .data
            .notes
            .iter()
            .map(|note| {
                let look = &note.look;
                let theme = world.skins.theme(&look.theme);
                let guest = world
                    .skins
                    .theme(look.critter.as_ref().unwrap_or(&theme.id));
                let palette = world.skins.palette(look);
                let spec = &guest.spec.critter;
                let there = guest.art.contains_key(&Part::Critter);
                Sheet {
                    id: note.id,
                    name: note.name(),
                    pixel: !theme.spec.smooth,
                    theme: guest.id.clone(),
                    hue: look.hue,
                    font: look.font.clone().unwrap_or_else(|| theme.spec.font.clone()),
                    paper: hex(palette.paper),
                    ink: hex(palette.ink),
                    faint: hex(palette.faint),
                    accent: hex(palette.accent),
                    strip: hex(palette.bar),
                    ask: theme.spec.words.task.clone(),
                    critter: there.then(|| Critter {
                        frames: spec.frames,
                        idle: spec.idle,
                        cheer: spec.cheer,
                        fps: spec.fps,
                    }),
                    tasks: note
                        .tasks
                        .iter()
                        .filter(|t| !t.tidied && !t.sleeping(today) && !t.text.trim().is_empty())
                        .map(|t| Row {
                            id: t.id,
                            text: t.text.clone(),
                            done: !t.open(),
                            plain: t.plain,
                            when: rows::facts(t, stamp),
                            late: t.open() && t.due.is_some_and(|due| due.is_late(stamp)),
                            urgent: if t.open() { t.urgent } else { 0 },
                            today: t.for_today(today),
                        })
                        .collect(),
                }
            })
            .collect(),
    };
    serde_json::to_vec(&all).unwrap_or_default()
}

fn board(palette: &Palette) -> Board {
    Board {
        paper: hex(palette.sky),
        ink: hex(palette.sky_ink),
        faint: hex(palette.sky.lerp_to_gamma(palette.sky_ink, 0.7)),
        accent: hex(palette.accent),
        panel: hex(palette.panel),
        panel_ink: hex(palette.panel_ink),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Result<Ask, &'static str> {
        read_ask(&mut text.as_bytes())
    }

    #[test]
    fn a_request_is_read_whole() {
        let ask = read("POST /k/tick?x=1 HTTP/1.1\r\ncontent-length: 2\r\n\r\n{}extra").unwrap();
        assert!(ask.post);
        assert_eq!(ask.path, "/k/tick");
        assert_eq!(ask.body, b"{}");
    }

    #[test]
    fn odd_requests_are_refused() {
        assert!(read("GET /k/").is_err());
        assert!(read("DELETE /k/ HTTP/1.1\r\n\r\n").is_err());
        assert!(read("POST /k/ HTTP/1.1\r\nContent-Length: 99999999\r\n\r\n").is_err());
        assert!(read("POST /k/ HTTP/1.1\r\nContent-Length: -1\r\n\r\n").is_err());
        assert!(read(&"x".repeat(BIGGEST_HEAD * 2)).is_err());
    }

    #[test]
    fn only_home_addresses_may_visit() {
        for (ip, near) in [
            ("192.168.1.9", true),
            ("10.0.0.4", true),
            ("8.8.8.8", false),
        ] {
            assert_eq!(is_near(ip.parse().unwrap()), near);
        }
    }

    #[test]
    fn keys_are_long_and_differ() {
        let (a, b) = (new_key(), new_key());
        assert_eq!(a.len(), 32);
        assert_ne!(a, b);
        assert!(same(&a, &a) && !same(&a, &b) && !same(&a, ""));
    }
}
