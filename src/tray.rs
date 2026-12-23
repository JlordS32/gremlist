use std::{
    cell::RefCell,
    ptr::{null, null_mut},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicIsize, Ordering},
        mpsc::{Receiver, Sender, channel},
    },
    thread,
};

use eframe::egui::{Context, ViewportId};
use windows_sys::{
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM},
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Input::KeyboardAndMouse::{MOD_NOREPEAT, RegisterHotKey, UnregisterHotKey},
            Shell::{
                NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY,
                NOTIFYICONDATAW, Shell_NotifyIconW,
            },
            WindowsAndMessaging::{
                AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu,
                DispatchMessageW, GetCursorPos, GetMessageW, LoadIconW, MF_SEPARATOR, MF_STRING,
                MSG, PostMessageW, RegisterClassW, RegisterWindowMessageW, SetForegroundWindow,
                TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu, WM_APP, WM_HOTKEY,
                WM_LBUTTONUP, WM_NULL, WM_RBUTTONUP, WNDCLASSW, WS_POPUP,
            },
        },
    },
    w,
};

use crate::platform::SHORTCUTS;

const FROM_TRAY: u32 = WM_APP + 1;
const NEW_SHORTCUT: u32 = WM_APP + 2;
const SAY_HELLO: u32 = WM_APP + 3;
const HOTKEY: i32 = 1;

const MENU: [(&str, &str); 5] = [
    ("Add a task", "add"),
    ("Today", "today"),
    ("Dashboard", "board"),
    ("Pomodoro timer", "pomodoro"),
    ("Quit", "quit"),
];

struct Clerk {
    wishes: Sender<&'static str>,
    ctx: Context,
    taken: Arc<AtomicBool>,
    restarted: u32,
}

thread_local! {
    static CLERK: RefCell<Option<Clerk>> = const { RefCell::new(None) };
}

pub struct Desk {
    wishes: Receiver<&'static str>,
    window: Arc<AtomicIsize>,
    taken: Arc<AtomicBool>,
    shortcut: String,
    sent: bool,
}

impl Desk {
    pub fn new(ctx: &Context, shortcut: &str) -> Self {
        let (sender, wishes) = channel();
        let window = Arc::new(AtomicIsize::new(0));
        let taken = Arc::new(AtomicBool::new(false));
        let clerk = Clerk {
            wishes: sender,
            ctx: ctx.clone(),
            taken: taken.clone(),
            restarted: 0,
        };
        let theirs = window.clone();
        thread::spawn(move || work(clerk, &theirs));
        Self {
            wishes,
            window,
            taken,
            shortcut: shortcut.to_owned(),
            sent: false,
        }
    }

    pub fn tray(&self) -> bool {
        true
    }

    pub fn wish(&self) -> Option<&'static str> {
        self.wishes.try_recv().ok()
    }

    pub fn shortcut_taken(&self) -> bool {
        self.taken.load(Ordering::Relaxed)
    }

    pub fn listen_for(&mut self, shortcut: &str) {
        if self.sent && self.shortcut == shortcut {
            return;
        }
        let at = SHORTCUTS.iter().position(|(name, ..)| *name == shortcut);
        self.sent = self.post(NEW_SHORTCUT, at.unwrap_or(0));
        shortcut.clone_into(&mut self.shortcut);
    }

    pub fn say_still_here(&self) {
        self.post(SAY_HELLO, 0);
    }

    fn post(&self, message: u32, value: usize) -> bool {
        let window = self.window.load(Ordering::Acquire);
        window != 0 && unsafe { PostMessageW(window as HWND, message, value, 0) } != 0
    }
}

impl Drop for Desk {
    fn drop(&mut self) {
        let window = self.window.load(Ordering::Acquire);
        if window != 0 {
            unsafe { Shell_NotifyIconW(NIM_DELETE, &icon(window as HWND)) };
        }
    }
}

fn work(mut clerk: Clerk, home: &AtomicIsize) {
    unsafe {
        let program = GetModuleHandleW(null());
        let class = WNDCLASSW {
            lpfnWndProc: Some(answer),
            hInstance: program,
            lpszClassName: w!("GremlistTray"),
            ..std::mem::zeroed()
        };
        RegisterClassW(&class);
        clerk.restarted = RegisterWindowMessageW(w!("TaskbarCreated"));
        CLERK.with(|slot| *slot.borrow_mut() = Some(clerk));
        let window = CreateWindowExW(
            0,
            class.lpszClassName,
            w!("Gremlist"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            program,
            null(),
        );
        if window.is_null() {
            return;
        }
        show_icon(window);
        home.store(window as isize, Ordering::Release);
        let mut message: MSG = std::mem::zeroed();
        while GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
            DispatchMessageW(&message);
        }
    }
}

fn icon(window: HWND) -> NOTIFYICONDATAW {
    let mut data: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    data.hWnd = window;
    data.uID = 1;
    data
}

fn write(slot: &mut [u16], text: &str) {
    let room = slot.len() - 1;
    for (to, from) in slot[..room].iter_mut().zip(text.encode_utf16()) {
        *to = from;
    }
}

fn show_icon(window: HWND) {
    let mut data = icon(window);
    data.uFlags = NIF_ICON | NIF_TIP | NIF_MESSAGE;
    data.uCallbackMessage = FROM_TRAY;
    data.hIcon = unsafe { LoadIconW(GetModuleHandleW(null()), 1 as *const u16) };
    write(&mut data.szTip, "Gremlist");
    unsafe { Shell_NotifyIconW(NIM_ADD, &data) };
}

fn say_hello(window: HWND) {
    let mut data = icon(window);
    data.uFlags = NIF_INFO;
    write(&mut data.szInfoTitle, "Gremlist is still here");
    write(
        &mut data.szInfo,
        "It waits by the clock so reminders can find you. Right-click it to quit.",
    );
    unsafe { Shell_NotifyIconW(NIM_MODIFY, &data) };
}

fn wish(name: &'static str) {
    CLERK.with(|slot| {
        if let Some(clerk) = &*slot.borrow() {
            let _ = clerk.wishes.send(name);
            clerk.ctx.request_repaint_of(ViewportId::ROOT);
        }
    });
}

fn listen(window: HWND, at: usize) {
    let (_, keys, letter) = SHORTCUTS[at.min(SHORTCUTS.len() - 1)];
    let taken = unsafe {
        UnregisterHotKey(window, HOTKEY);
        letter != 0 && RegisterHotKey(window, HOTKEY, keys | MOD_NOREPEAT, letter) == 0
    };
    CLERK.with(|slot| {
        if let Some(clerk) = &*slot.borrow() {
            clerk.taken.store(taken, Ordering::Relaxed);
        }
    });
}

fn choose(window: HWND) {
    unsafe {
        let menu = CreatePopupMenu();
        for (i, (name, _)) in MENU.iter().enumerate() {
            if i + 1 == MENU.len() {
                AppendMenuW(menu, MF_SEPARATOR, 0, null());
            }
            let name: Vec<u16> = name.encode_utf16().chain([0]).collect();
            AppendMenuW(menu, MF_STRING, i + 1, name.as_ptr());
        }
        let mut at = POINT { x: 0, y: 0 };
        GetCursorPos(&mut at);
        SetForegroundWindow(window);
        let flags = TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON;
        let chosen = TrackPopupMenu(menu, flags, at.x, at.y, 0, window, null());
        PostMessageW(window, WM_NULL, 0, 0);
        DestroyMenu(menu);
        if let Some((_, name)) = (chosen as usize).checked_sub(1).and_then(|i| MENU.get(i)) {
            wish(name);
        }
    }
}

unsafe extern "system" fn answer(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let restarted = CLERK.with(|slot| slot.try_borrow().ok()?.as_ref().map(|c| c.restarted));
    match message {
        WM_HOTKEY => wish("add"),
        NEW_SHORTCUT => listen(window, wparam),
        SAY_HELLO => say_hello(window),
        FROM_TRAY => match lparam as u32 {
            WM_LBUTTONUP => wish("board"),
            WM_RBUTTONUP => choose(window),
            _ => {}
        },
        _ if Some(message) == restarted && message != 0 => show_icon(window),
        _ => return unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
    0
}
