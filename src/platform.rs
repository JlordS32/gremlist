#[cfg(windows)]
mod imp {
    use std::{env, ptr::null, sync::OnceLock};

    use windows_sys::{
        Win32::{
            Foundation::{HWND, LPARAM},
            Graphics::Dwm::{
                DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE, DWMWA_WINDOW_CORNER_PREFERENCE,
                DWMWCP_DONOTROUND, DwmSetWindowAttribute,
            },
            Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY},
            System::Registry::{
                HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW,
                RegSetKeyValueW,
            },
            System::Threading::GetCurrentThreadId,
            UI::{
                HiDpi::GetDpiForSystem,
                WindowsAndMessaging::{
                    EnumThreadWindows, GetSystemMetrics, MB_ICONERROR, MB_OK, MessageBoxW,
                    SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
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

    unsafe extern "system" fn remove_frame(window: HWND, _: LPARAM) -> i32 {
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
        let wav = WAV.get_or_init(super::chime);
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
    pub fn starts_with_pc() -> bool {
        false
    }

    pub fn start_with_pc(_: bool) {}

    pub fn scale() -> Option<f32> {
        None
    }

    pub fn tell(text: &str) {
        eprintln!("{text}");
    }

    pub fn screen() -> Option<[f32; 4]> {
        None
    }

    pub fn remove_frames() {}

    pub fn jingle() {
        let _ = super::chime();
    }
}

pub use imp::*;

fn chime() -> Vec<u8> {
    const RATE: u32 = 22_050;
    let notes = [(523.0, 0.11), (659.0, 0.11), (784.0, 0.11), (1047.0, 0.38)];
    let mut sound = Vec::new();
    for (pitch, seconds) in notes {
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
