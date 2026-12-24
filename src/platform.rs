pub const SHORTCUTS: [(&str, u32, u32); 5] = [
    ("Ctrl+Alt+N", 1 | 2, 0x4E),
    ("Alt+Shift+G", 1 | 4, 0x47),
    ("Alt+Shift+N", 1 | 4, 0x4E),
    ("Ctrl+Shift+Space", 2 | 4, 0x20),
    ("Off", 0, 0),
];

#[cfg(windows)]
pub use crate::tray::Desk;

#[cfg(windows)]
mod imp {
    use std::{
        env,
        ptr::{null, null_mut},
        sync::OnceLock,
    };

    use windows_sys::{
        Win32::{
            Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM},
            Graphics::Dwm::{
                DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE, DWMWA_WINDOW_CORNER_PREFERENCE,
                DWMWCP_DONOTROUND, DwmSetWindowAttribute,
            },
            Graphics::Gdi::{
                GetMonitorInfoW, MONITOR_DEFAULTTONULL, MONITORINFO, MonitorFromPoint,
            },
            Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY},
            Networking::WinHttp::{
                WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE, WinHttpCloseHandle,
                WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpReadData,
                WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetTimeouts,
            },
            System::Registry::{
                HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW,
                RegSetKeyValueW,
            },
            System::Threading::GetCurrentThreadId,
            UI::{
                HiDpi::GetDpiForSystem,
                Shell::{DefSubclassProc, SetWindowSubclass, ShellExecuteW},
                WindowsAndMessaging::{
                    EnumThreadWindows, GetSystemMetrics, IsZoomed, MB_ICONERROR, MB_OK,
                    MessageBoxW, SM_CXSCREEN, SM_CXVIRTUALSCREEN, SM_CYSCREEN, SM_CYVIRTUALSCREEN,
                    SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SW_SHOWNORMAL, SWP_FRAMECHANGED,
                    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOOWNERZORDER, SWP_NOSIZE, SWP_NOZORDER,
                    SetWindowPos, WM_NCCALCSIZE,
                },
            },
        },
        w,
    };

    const RUN: *const u16 = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
    const NAME: *const u16 = w!("Gremlist");

    pub fn starts_with_pc() -> bool {
        unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                RUN,
                NAME,
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            ) == 0
        }
    }

    pub fn start_with_pc(on: bool) {
        if !on {
            unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, NAME) };
            return;
        }
        let Ok(exe) = env::current_exe() else { return };
        let line: Vec<u16> = format!("\"{}\" --quiet\0", exe.display())
            .encode_utf16()
            .collect();
        unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                RUN,
                NAME,
                REG_SZ,
                line.as_ptr().cast(),
                (line.len() * 2) as u32,
            )
        };
    }

    pub fn scale() -> Option<f32> {
        Some(unsafe { GetDpiForSystem() }.max(96) as f32 / 96.0)
    }

    pub fn browse(page: &str) {
        let page: Vec<u16> = page.encode_utf16().chain([0]).collect();
        unsafe {
            ShellExecuteW(
                null_mut(),
                w!("open"),
                page.as_ptr(),
                null(),
                null(),
                SW_SHOWNORMAL,
            )
        };
    }

    struct Line(*mut core::ffi::c_void);

    impl Line {
        fn new(line: *mut core::ffi::c_void) -> Option<Self> {
            (!line.is_null()).then_some(Self(line))
        }
    }

    impl Drop for Line {
        fn drop(&mut self) {
            unsafe { WinHttpCloseHandle(self.0) };
        }
    }

    pub fn latest_release() -> Option<String> {
        unsafe {
            let web = Line::new(WinHttpOpen(
                w!("Gremlist"),
                WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
                null(),
                null(),
                0,
            ))?;
            WinHttpSetTimeouts(web.0, 10_000, 10_000, 10_000, 10_000);
            let site = Line::new(WinHttpConnect(web.0, w!("api.github.com"), 443, 0))?;
            let ask = Line::new(WinHttpOpenRequest(
                site.0,
                w!("GET"),
                w!("/repos/JlordS32/gremlist/releases/latest"),
                null(),
                null(),
                null(),
                WINHTTP_FLAG_SECURE,
            ))?;
            if WinHttpSendRequest(ask.0, null(), 0, null(), 0, 0, 0) == 0
                || WinHttpReceiveResponse(ask.0, null_mut()) == 0
            {
                return None;
            }
            let mut answer = Vec::new();
            let mut part = vec![0_u8; 16 * 1024];
            while answer.len() < 1024 * 1024 {
                let mut got = 0;
                let room = part.len() as u32;
                if WinHttpReadData(ask.0, part.as_mut_ptr().cast(), room, &raw mut got) == 0 {
                    return None;
                }
                if got == 0 {
                    break;
                }
                answer.extend_from_slice(&part[..got as usize]);
            }
            String::from_utf8(answer).ok()
        }
    }

    pub fn tell(text: &str) {
        let text: Vec<u16> = text.encode_utf16().chain([0]).collect();
        unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                text.as_ptr(),
                NAME,
                MB_OK | MB_ICONERROR,
            )
        };
    }

    pub fn screen() -> Option<[f32; 4]> {
        unsafe {
            let scale = scale()?;
            let [x, y, w, h] = [
                SM_XVIRTUALSCREEN,
                SM_YVIRTUALSCREEN,
                SM_CXVIRTUALSCREEN,
                SM_CYVIRTUALSCREEN,
            ]
            .map(|metric| GetSystemMetrics(metric) as f32 / scale);
            (w > 0.0).then_some([x, y, w, h])
        }
    }

    pub fn on_desk(x: f32, y: f32) -> bool {
        let Some(scale) = scale() else {
            return false;
        };
        let point = POINT {
            x: (x * scale) as i32,
            y: (y * scale) as i32,
        };
        unsafe {
            let monitor = MonitorFromPoint(point, MONITOR_DEFAULTTONULL);
            let mut info: MONITORINFO = std::mem::zeroed();
            info.cbSize = size_of::<MONITORINFO>() as u32;
            let desk = &raw mut info;
            !monitor.is_null() && GetMonitorInfoW(monitor, desk) != 0 && {
                let work = info.rcWork;
                (work.left..=work.right).contains(&point.x)
                    && (work.top..=work.bottom).contains(&point.y)
            }
        }
    }

    pub fn main_screen() -> Option<[f32; 2]> {
        let scale = scale()?;
        Some(
            [SM_CXSCREEN, SM_CYSCREEN]
                .map(|metric| unsafe { GetSystemMetrics(metric) } as f32 / scale),
        )
    }

    unsafe extern "system" fn all_paper(
        window: HWND,
        message: u32,
        whole: WPARAM,
        size: LPARAM,
        _: usize,
        _: usize,
    ) -> LRESULT {
        unsafe {
            if message == WM_NCCALCSIZE && whole != 0 && IsZoomed(window) == 0 {
                return 0;
            }
            DefSubclassProc(window, message, whole, size)
        }
    }

    unsafe extern "system" fn remove_frame(window: HWND, _: LPARAM) -> i32 {
        const ONLY_THE_FRAME: u32 = SWP_FRAMECHANGED
            | SWP_NOACTIVATE
            | SWP_NOMOVE
            | SWP_NOOWNERZORDER
            | SWP_NOSIZE
            | SWP_NOZORDER;
        unsafe {
            SetWindowSubclass(window, Some(all_paper), 1, 0);
            SetWindowPos(window, null_mut(), 0, 0, 0, 0, ONLY_THE_FRAME);
        }
        for (attribute, value) in [
            (DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND as u32),
            (DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE),
        ] {
            unsafe {
                DwmSetWindowAttribute(window, attribute as u32, (&raw const value).cast(), 4);
            }
        }
        1
    }

    pub fn remove_frames() {
        unsafe { EnumThreadWindows(GetCurrentThreadId(), Some(remove_frame), 0) };
    }

    pub fn jingle() {
        static WAV: OnceLock<Vec<u8>> = OnceLock::new();
        play(WAV.get_or_init(|| super::chime(&super::DING)));
    }

    pub fn alarm() {
        static WAV: OnceLock<Vec<u8>> = OnceLock::new();
        play(WAV.get_or_init(|| super::chime(&super::GRUMBLE)));
    }

    fn play(wav: &'static [u8]) {
        unsafe {
            PlaySoundW(
                wav.as_ptr().cast(),
                null::<core::ffi::c_void>() as _,
                SND_ASYNC | SND_MEMORY,
            )
        };
    }
}

#[cfg(not(windows))]
mod imp {
    pub struct Desk;

    impl Desk {
        pub fn new(_: &eframe::egui::Context, _: &str) -> Self {
            Self
        }

        pub fn tray(&self) -> bool {
            false
        }

        pub fn wish(&self) -> Option<&'static str> {
            None
        }

        pub fn listen_for(&mut self, _: &str) {}

        pub fn shortcut_taken(&self) -> bool {
            false
        }

        pub fn say_still_here(&self) {}
    }

    pub fn starts_with_pc() -> bool {
        false
    }

    pub fn start_with_pc(_: bool) {}

    pub fn scale() -> Option<f32> {
        None
    }

    pub fn browse(page: &str) {
        let _ = std::process::Command::new("xdg-open").arg(page).spawn();
    }

    pub fn latest_release() -> Option<String> {
        let page = "https://api.github.com/repos/JlordS32/gremlist/releases/latest";
        let answer = std::process::Command::new("curl")
            .args(["-sfm", "20", page])
            .output()
            .ok()?;
        String::from_utf8(answer.stdout).ok()
    }

    pub fn tell(text: &str) {
        eprintln!("{text}");
    }

    pub fn screen() -> Option<[f32; 4]> {
        Some([0.0, 0.0, 1600.0, 860.0])
    }

    pub fn on_desk(x: f32, y: f32) -> bool {
        (0.0..=1600.0).contains(&x) && (0.0..=860.0).contains(&y)
    }

    pub fn remove_frames() {}

    pub fn jingle() {
        let _ = super::chime(&super::DING);
    }

    pub fn alarm() {
        let _ = super::chime(&super::GRUMBLE);
    }

    pub fn main_screen() -> Option<[f32; 2]> {
        Some([1600.0, 860.0])
    }
}

pub use imp::*;

const DING: [(f32, f32); 4] = [(523.0, 0.11), (659.0, 0.11), (784.0, 0.11), (1047.0, 0.38)];

const GRUMBLE: [(f32, f32); 6] = [
    (392.0, 0.09),
    (311.0, 0.09),
    (392.0, 0.09),
    (311.0, 0.09),
    (196.0, 0.16),
    (147.0, 0.34),
];

fn chime(notes: &[(f32, f32)]) -> Vec<u8> {
    const RATE: u32 = 22_050;
    let mut sound = Vec::new();
    for &(pitch, seconds) in notes {
        let count = (RATE as f32 * seconds) as u32;
        for i in 0..count {
            let t = i as f32 / RATE as f32;
            let fade = 1.0 - i as f32 / count as f32;
            let wave = if (t * pitch).fract() < 0.25 {
                1.0
            } else {
                -1.0
            };
            sound.push((128.0 + wave * fade * 26.0) as u8);
        }
    }
    let size = sound.len() as u32;
    let mut wav = Vec::with_capacity(sound.len() + 44);
    wav.extend(b"RIFF");
    wav.extend((36 + size).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    wav.extend([1, 0, 1, 0]);
    wav.extend(RATE.to_le_bytes());
    wav.extend(RATE.to_le_bytes());
    wav.extend([1, 0, 8, 0]);
    wav.extend(b"data");
    wav.extend(size.to_le_bytes());
    wav.extend(sound);
    wav
}
