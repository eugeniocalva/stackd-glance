//! Phase 0 test app for Windows. Not the product: it only answers the questions in docs/prd.md, section 10.
//!
//!   glance-probe watch [seconds]   one line whenever something Glance would notice changes
//!   glance-probe glow  [seconds]   shows the glow on every screen
//!   glance-probe test              shows the glow over a full-screen window and checks it, about 8 seconds
//!
//! It never reads keys, window titles or the picture on the screen. `test` reads the colour of a few points
//! of its own black window.

use std::{ffi::c_void, mem::size_of, thread::sleep, time::{Duration, Instant}};
use windows::{
    Media::Control::{
        GlobalSystemMediaTransportControlsSessionManager as MediaSessions,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus as Playback,
    },
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::{
            LibraryLoader::GetModuleHandleW, ProcessStatus::*, Registry::*, RemoteDesktop::*,
            SystemInformation::GetTickCount, Threading::GetCurrentProcess,
        },
        UI::{
            HiDpi::*, Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO},
            Shell::SHQueryUserNotificationState, WindowsAndMessaging::*,
        },
    },
    core::{BOOL, PCWSTR, PWSTR, Result, w},
};

const APRICOT: (f32, f32, f32) = (242.0, 163.0, 101.0);
const STRENGTH: f32 = 0.6;
const DEPTH: f32 = 0.12; // of the shorter side of the screen

// ---------- What Glance would notice ----------

fn idle_seconds() -> u32 {
    let mut info = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    unsafe {
        if !GetLastInputInfo(&mut info).as_bool() {
            return 0;
        }
        GetTickCount().wrapping_sub(info.dwTime) / 1000
    }
}

/// Windows' own answer: 2 full screen, 3 game, 4 presentation, 5 normal, 1 locked or away.
fn screen_state() -> i32 {
    unsafe { SHQueryUserNotificationState().map(|s| s.0).unwrap_or(-1) }
}

/// Is the window in front as large as its screen? The desktop itself does not count.
fn front_fills_screen() -> bool {
    unsafe {
        let front = GetForegroundWindow();
        let mut class = [0u16; 32];
        let n = GetClassNameW(front, &mut class) as usize;
        let class = String::from_utf16_lossy(&class[..n]);
        if front.is_invalid() || class == "Progman" || class == "WorkerW" {
            return false;
        }
        let mut r = RECT::default();
        let mut m = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        GetWindowRect(front, &mut r).is_ok()
            && GetMonitorInfoW(MonitorFromWindow(front, MONITOR_DEFAULTTONEAREST), &mut m).as_bool()
            && r == m.rcMonitor
    }
}

fn read_u64(key: HKEY, name: PCWSTR) -> Option<u64> {
    let (mut v, mut n) = (0u64, 8u32);
    let ok = unsafe {
        RegGetValueW(key, PCWSTR::null(), name, RRF_RT_REG_QWORD, None, Some(&mut v as *mut _ as *mut c_void), Some(&mut n))
    };
    (ok == ERROR_SUCCESS).then_some(v)
}

/// Counts apps that started using the device and have not stopped: Windows writes 0 as the stop time.
fn in_use(device: &str) -> u32 {
    fn walk(parent: HKEY, path: &str) -> u32 {
        let wide: Vec<u16> = path.encode_utf16().chain([0]).collect();
        let mut key = HKEY::default();
        let mut found = 0;
        unsafe {
            if RegOpenKeyExW(parent, PCWSTR(wide.as_ptr()), None, KEY_READ, &mut key) != ERROR_SUCCESS {
                return 0;
            }
            if read_u64(key, w!("LastUsedTimeStart")).is_some_and(|t| t != 0)
                && read_u64(key, w!("LastUsedTimeStop")) == Some(0)
            {
                found += 1;
            }
            for i in 0.. {
                let mut name = [0u16; 256];
                let mut len = name.len() as u32;
                if RegEnumKeyExW(key, i, Some(PWSTR(name.as_mut_ptr())), &mut len, None, None, None, None) != ERROR_SUCCESS {
                    break;
                }
                found += walk(key, &String::from_utf16_lossy(&name[..len as usize]));
            }
            let _ = RegCloseKey(key);
        }
        found
    }
    walk(
        HKEY_CURRENT_USER,
        &format!(r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\{device}"),
    )
}

/// Players that say they are playing now. Only yes or no is read, never a title.
fn media_playing(sessions: &Result<MediaSessions>) -> Option<bool> {
    let list = sessions.as_ref().ok()?.GetSessions().ok()?;
    Some(list.into_iter().any(|s| {
        s.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()).is_ok_and(|p| p == Playback::Playing)
    }))
}

fn locked() -> Option<bool> {
    unsafe {
        let (mut buf, mut n) = (PWSTR::null(), 0u32);
        WTSQuerySessionInformationW(None, u32::MAX, WTSSessionInfoEx, &mut buf, &mut n).ok()?;
        let flags = (*(buf.0 as *const WTSINFOEXW)).Data.WTSInfoExLevel1.SessionFlags;
        WTSFreeMemory(buf.0 as *mut c_void);
        match flags as u32 {
            WTS_SESSIONSTATE_LOCK => Some(true),
            WTS_SESSIONSTATE_UNLOCK => Some(false),
            _ => None,
        }
    }
}

/// (own memory, memory held right now) in MB
fn memory() -> (f32, f32) {
    let mut m = PROCESS_MEMORY_COUNTERS_EX { cb: size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32, ..Default::default() };
    unsafe {
        let _ = GetProcessMemoryInfo(GetCurrentProcess(), &mut m as *mut _ as *mut PROCESS_MEMORY_COUNTERS, m.cb);
    }
    (m.PrivateUsage as f32 / 1048576.0, m.WorkingSetSize as f32 / 1048576.0)
}

fn notice(sessions: &Result<MediaSessions>) -> String {
    let yes = |b: Option<bool>| b.map_or("no answer", |b| if b { "yes" } else { "no" });
    format!(
        "microphone {} | camera {} | playing {} | screen state {} | front fills screen {} | locked {}",
        in_use("microphone"),
        in_use("webcam"),
        yes(media_playing(sessions)),
        screen_state(),
        yes(Some(front_fills_screen())),
        yes(locked()),
    )
}

// ---------- The glow ----------

fn screens() -> Vec<RECT> {
    unsafe extern "system" fn add(_: HMONITOR, _: HDC, r: *mut RECT, list: LPARAM) -> BOOL {
        unsafe { (*(list.0 as *mut Vec<RECT>)).push(*r) };
        true.into()
    }
    let mut list: Vec<RECT> = vec![];
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(add), LPARAM(&mut list as *mut _ as isize));
    }
    list
}

unsafe extern "system" fn wndproc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe { DefWindowProcW(h, m, wp, lp) }
}

fn window(style: WINDOW_EX_STYLE, r: RECT) -> Result<HWND> {
    unsafe {
        let inst: HINSTANCE = GetModuleHandleW(PCWSTR::null())?.into();
        let class = WNDCLASSW {
            lpfnWndProc: Some(wndproc),
            hInstance: inst,
            lpszClassName: w!("GlanceProbe"),
            hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0),
            ..Default::default()
        };
        RegisterClassW(&class); // a second registration fails harmlessly
        CreateWindowExW(
            style, class.lpszClassName, w!("Glance probe"), WS_POPUP,
            r.left, r.top, r.right - r.left, r.bottom - r.top, None, None, Some(inst), None,
        )
    }
}

fn blend(alpha: u8) -> BLENDFUNCTION {
    BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: alpha, AlphaFormat: AC_SRC_ALPHA as u8 }
}

/// A window that no click or key can reach, painted once. The picture is freed at once, Windows keeps its own.
fn glow(r: RECT) -> Result<HWND> {
    let hwnd = window(WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW, r)?;
    let (width, height) = (r.right - r.left, r.bottom - r.top);
    let depth = width.min(height) as f32 * DEPTH;
    unsafe {
        let screen = GetDC(None);
        let dc = CreateCompatibleDC(Some(screen));
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width, biHeight: -height, biPlanes: 1, biBitCount: 32, ..Default::default()
            },
            ..Default::default()
        };
        let mut bits: *mut c_void = std::ptr::null_mut();
        let bitmap = CreateDIBSection(Some(screen), &info, DIB_RGB_COLORS, &mut bits, None, 0)?;
        let old = SelectObject(dc, bitmap.into());
        let pixels = std::slice::from_raw_parts_mut(bits as *mut u32, (width * height) as usize);
        let side = |i: i32, n: i32| (1.0 - i.min(n - 1 - i) as f32 / depth).max(0.0).powi(2);
        let across: Vec<f32> = (0..width).map(|x| side(x, width)).collect();
        for y in 0..height {
            let down = side(y, height);
            for x in 0..width {
                let a = (1.0 - (1.0 - across[x as usize]) * (1.0 - down)) * STRENGTH;
                let c = |v: f32| (v * a) as u32;
                pixels[(y * width + x) as usize] =
                    ((a * 255.0) as u32) << 24 | c(APRICOT.0) << 16 | c(APRICOT.1) << 8 | c(APRICOT.2);
            }
        }
        let done = UpdateLayeredWindow(
            hwnd, Some(screen), Some(&POINT { x: r.left, y: r.top }), Some(&SIZE { cx: width, cy: height }),
            Some(dc), Some(&POINT::default()), COLORREF(0), Some(&blend(0)), ULW_ALPHA,
        );
        SelectObject(dc, old);
        let _ = DeleteObject(bitmap.into());
        let _ = DeleteDC(dc);
        ReleaseDC(None, screen);
        done?;
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }
    Ok(hwnd)
}

fn fade(list: &[HWND], up: bool) -> Result<()> {
    for step in 0..=20u32 {
        let a = (if up { step } else { 20 - step } * 255 / 20) as u8;
        for h in list {
            unsafe { UpdateLayeredWindow(*h, None, None, None, None, None, COLORREF(0), Some(&blend(a)), ULW_ALPHA)? };
        }
        wait(20);
    }
    Ok(())
}

fn wait(ms: u64) {
    let end = Instant::now() + Duration::from_millis(ms);
    loop {
        let mut m = MSG::default();
        unsafe {
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                DispatchMessageW(&m);
            }
        }
        if Instant::now() >= end {
            break;
        }
        sleep(Duration::from_millis(5));
    }
}

// ---------- Checks ----------

fn colour_at(x: i32, y: i32) -> (u32, u32, u32) {
    unsafe {
        let dc = GetDC(None);
        let c = GetPixel(dc, x, y).0;
        ReleaseDC(None, dc);
        (c & 255, c >> 8 & 255, c >> 16 & 255)
    }
}

fn test(sessions: &Result<MediaSessions>) -> Result<bool> {
    let mut all = true;
    let mut check = |name: &str, ok: bool, detail: String| {
        println!("{}  {name}  ({detail})", if ok { "yes" } else { "NO " });
        all &= ok;
    };
    let list = screens();
    let r = list[0];
    let (cx, edge_y) = ((r.left + r.right) / 2, r.top + 2);
    let centre = (cx, (r.top + r.bottom) / 2);
    println!("screens: {list:?}\nbefore: {}", notice(sessions));

    // A black window as large as the screen stands in for a full-screen app.
    let full = window(WS_EX_TOPMOST, r)?;
    unsafe {
        let _ = ShowWindow(full, SW_SHOW);
        let _ = SetForegroundWindow(full);
    }
    wait(1500);
    let front = unsafe { GetForegroundWindow() } == full;
    println!("the full-screen window is in front: {front}\nwith it: {}", notice(sessions));
    if front {
        check("notices full screen", front_fills_screen(), format!("Windows' state {}", screen_state()));
    }

    let before = colour_at(cx, edge_y);
    let glows = list.iter().map(|r| glow(*r)).collect::<Result<Vec<_>>>()?;
    fade(&glows, true)?;
    wait(500);
    let during = colour_at(cx, edge_y);
    check("glow shows above a full-screen window", during.0 > before.0 + 60, format!("edge {before:?} -> {during:?}"));
    let middle = colour_at(centre.0, centre.1);
    check("the middle stays untouched", middle == (0, 0, 0), format!("{middle:?}"));
    let hit = unsafe { WindowFromPoint(POINT { x: cx, y: edge_y }) };
    check("clicks go through the glow", hit == full, format!("window under the pointer is the one below: {}", hit == full));
    check("the glow never takes the keyboard", !glows.contains(&unsafe { GetForegroundWindow() }), String::new());

    let hidden = glows.iter().all(|h| unsafe { SetWindowDisplayAffinity(*h, WDA_EXCLUDEFROMCAPTURE) }.is_ok());
    wait(300);
    let captured = colour_at(cx, edge_y);
    check("can be left out of recordings", hidden && captured.0 < 30, format!("accepted {hidden}, recorded edge {captured:?}"));

    println!("memory with the glow: {:.1} MB own, {:.1} MB held", memory().0, memory().1);
    fade(&glows, false)?;
    for h in glows.iter().chain([&full]) {
        unsafe { DestroyWindow(*h)? };
    }
    wait(500);
    let m = memory();
    check("under 50 MB while nothing shows", m.0 < 50.0 && m.1 < 50.0, format!("{:.1} MB own, {:.1} MB held, without the browser part", m.0, m.1));
    check("sees the last input", idle_seconds() < 86400, format!("{} s ago", idle_seconds()));
    check("can ask what is playing", media_playing(sessions).is_some(), String::new());
    check("knows whether the screen is locked", locked().is_some(), String::new());
    Ok(all)
}

fn main() -> Result<()> {
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)? };
    let args: Vec<String> = std::env::args().collect();
    let seconds: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(60);
    let sessions = MediaSessions::RequestAsync().and_then(|a| a.join());
    match args.get(1).map(String::as_str) {
        Some("glow") => {
            let glows = screens().into_iter().map(glow).collect::<Result<Vec<_>>>()?;
            fade(&glows, true)?;
            wait(seconds * 1000);
            fade(&glows, false)?;
        }
        Some("test") => {
            if !test(&sessions)? {
                std::process::exit(1);
            }
        }
        _ => {
            let (start, mut last) = (Instant::now(), String::new());
            while start.elapsed().as_secs() < seconds {
                let now = notice(&sessions);
                if now != last {
                    println!("{:>4} s  {now} | idle {} s", start.elapsed().as_secs(), idle_seconds());
                    last = now;
                }
                sleep(Duration::from_secs(1));
            }
        }
    }
    Ok(())
}
