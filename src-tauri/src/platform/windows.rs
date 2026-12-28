//! Windows. The glow and the blink line are drawn by the system itself, on a thread of their own.
//! Nothing here reads keys, window titles or the picture on the screen.

use std::{
    cell::RefCell,
    ffi::c_void,
    mem::size_of,
    sync::{LazyLock, OnceLock, mpsc},
    time::{Duration, Instant},
};
use tauri::{AppHandle, WebviewWindow};
use tauri_plugin_autostart::ManagerExt;
use windows::{
    Media::Control::{
        GlobalSystemMediaTransportControlsSessionManager as MediaSessions,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus as Playback,
    },
    Win32::{
        Foundation::*,
        Globalization::GetUserDefaultLocaleName,
        Graphics::Gdi::*,
        Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT},
        System::{
            LibraryLoader::GetModuleHandleW,
            Power::{CallNtPowerInformation, SystemExecutionState},
            Registry::*,
            RemoteDesktop::*,
            SystemInformation::{GetTickCount, GetTickCount64},
            Threading::{CreateEventW, WaitForSingleObject},
        },
        UI::{
            HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI},
            Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO},
            Shell::{QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState},
            WindowsAndMessaging::*,
        },
    },
    core::{BOOL, HSTRING, PCWSTR, PWSTR, Result, w},
};

use super::Raw;

// ---------- What is going on ----------

/// Seconds since the computer started, sleep included.
pub fn uptime() -> f64 {
    unsafe { GetTickCount64() as f64 / 1000.0 }
}

pub fn read() -> Raw {
    let awake = kept_awake();
    let class = front_class();
    let state = unsafe { SHQueryUserNotificationState() }.ok();
    let (mic, camera) = devices();
    Raw {
        idle: idle(),
        locked: locked(),
        mic,
        camera,
        full: front_fills_screen(&class),
        awake,
        media: awake && playing(),
        // The state "busy" is of no use here: Windows also reports it while our own glow shows.
        show: matches!(state, Some(QUNS_RUNNING_D3D_FULL_SCREEN | QUNS_PRESENTATION_MODE))
            || matches!(class.as_str(), "screenClass" | "PodiumParent"), // PowerPoint's slide show and its presenter view
    }
}

fn idle() -> f64 {
    let mut info = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    unsafe {
        let _ = GetLastInputInfo(&mut info);
        GetTickCount().wrapping_sub(info.dwTime) as f64 / 1000.0
    }
}

fn locked() -> bool {
    unsafe {
        let (mut buf, mut n) = (PWSTR::null(), 0u32);
        if WTSQuerySessionInformationW(None, u32::MAX, WTSSessionInfoEx, &mut buf, &mut n).is_err() {
            return false;
        }
        let flags = (*(buf.0 as *const WTSINFOEXW)).Data.WTSInfoExLevel1.SessionFlags;
        WTSFreeMemory(buf.0 as *mut c_void);
        flags as u32 == WTS_SESSIONSTATE_LOCK
    }
}

fn kept_awake() -> bool {
    const DISPLAY_REQUIRED: u32 = 2;
    let mut state = 0u32;
    let ok = unsafe {
        CallNtPowerInformation(SystemExecutionState, None, 0, Some(&mut state as *mut _ as *mut c_void), 4)
    };
    ok.is_ok() && state & DISPLAY_REQUIRED != 0
}

fn playing() -> bool {
    static SESSIONS: OnceLock<Option<MediaSessions>> = OnceLock::new();
    let sessions = SESSIONS.get_or_init(|| MediaSessions::RequestAsync().and_then(|a| a.join()).ok());
    sessions.as_ref().and_then(|m| m.GetSessions().ok()).is_some_and(|list| {
        list.into_iter()
            .any(|s| s.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()).is_ok_and(|p| p == Playback::Playing))
    })
}

/// The kind of window in front, never its title.
fn front_class() -> String {
    let mut class = [0u16; 64];
    let n = unsafe { GetClassNameW(GetForegroundWindow(), &mut class) } as usize;
    String::from_utf16_lossy(&class[..n])
}

fn front_fills_screen(class: &str) -> bool {
    if matches!(class, "" | "Progman" | "WorkerW") {
        return false; // the desktop
    }
    unsafe {
        let front = GetForegroundWindow();
        let mut r = RECT::default();
        GetWindowRect(front, &mut r).is_ok()
            && info(MonitorFromWindow(front, MONITOR_DEFAULTTONEAREST)).is_some_and(|m| m.rcMonitor == r)
    }
}

/// The apps that use the microphone and the camera right now.
fn devices() -> (Vec<String>, Vec<String>) {
    const STORE: &str = r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore";
    thread_local! {
        static WATCHES: RefCell<(Watch, Watch)> = RefCell::new((
            Watch::new(format!(r"{STORE}\microphone")),
            Watch::new(format!(r"{STORE}\webcam")),
        ));
    }
    WATCHES.with_borrow_mut(|(mic, camera)| (mic.apps(), camera.apps()))
}

/// Windows notes in the registry which app uses a device. That is a long list, and reading it was nearly all the work
/// Glance did between breaks. So Windows says when it changes, and only then it is read.
struct Watch {
    path: String,
    /// The key and its signal, or nothing if Windows refuses. Then the list is read every time.
    signal: Option<(HKEY, HANDLE)>,
    apps: Vec<String>,
}

impl Watch {
    fn new(path: String) -> Self {
        Watch { path, signal: None, apps: vec![] }
    }

    fn apps(&mut self) -> Vec<String> {
        if !self.unchanged() {
            self.apps.clear();
            walk(HKEY_CURRENT_USER, &self.path, &mut self.apps);
        }
        self.apps.clone()
    }

    /// True if nothing has changed since the last call. Asks for the next signal before the list is read, so that a
    /// change in between is noticed the next time.
    fn unchanged(&mut self) -> bool {
        unsafe {
            if let Some((_, signal)) = self.signal
                && WaitForSingleObject(signal, 0) == WAIT_TIMEOUT
            {
                return true;
            }
            if self.signal.is_none() {
                let (wide, mut key) = (HSTRING::from(self.path.as_str()), HKEY::default());
                if RegOpenKeyExW(HKEY_CURRENT_USER, &wide, None, KEY_READ, &mut key).is_ok() {
                    match CreateEventW(None, false, false, None) {
                        Ok(signal) => self.signal = Some((key, signal)),
                        Err(_) => _ = RegCloseKey(key),
                    }
                }
            }
            if let Some((key, signal)) = self.signal {
                let what = REG_NOTIFY_CHANGE_NAME | REG_NOTIFY_CHANGE_LAST_SET | REG_NOTIFY_THREAD_AGNOSTIC;
                if RegNotifyChangeKeyValue(key, true, what, Some(signal), true).is_err() {
                    self.close();
                }
            }
        }
        false
    }

    fn close(&mut self) {
        if let Some((key, signal)) = self.signal.take() {
            unsafe {
                let _ = RegCloseKey(key);
                let _ = CloseHandle(signal);
            }
        }
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.close();
    }
}

/// Apps that started using the device and have not stopped: Windows then keeps 0 as the stop time.
fn walk(parent: HKEY, name: &str, found: &mut Vec<String>) {
    let wide: Vec<u16> = name.encode_utf16().chain([0]).collect();
    let mut key = HKEY::default();
    unsafe {
        if RegOpenKeyExW(parent, PCWSTR(wide.as_ptr()), None, KEY_READ, &mut key).is_err() {
            return;
        }
        let time = |value| number::<u64>(key, PCWSTR::null(), value, RRF_RT_REG_QWORD);
        if time(w!("LastUsedTimeStart")).is_some_and(|t| t != 0) && time(w!("LastUsedTimeStop")) == Some(0) {
            found.push(name.to_string());
        }
        for i in 0.. {
            let mut child = [0u16; 256];
            let mut len = child.len() as u32;
            if RegEnumKeyExW(key, i, Some(PWSTR(child.as_mut_ptr())), &mut len, None, None, None, None).is_err() {
                break;
            }
            walk(key, &String::from_utf16_lossy(&child[..len as usize]), found);
        }
        let _ = RegCloseKey(key);
    }
}

fn number<T: Default>(key: HKEY, path: PCWSTR, name: PCWSTR, kind: REG_ROUTINE_FLAGS) -> Option<T> {
    let (mut v, mut n) = (T::default(), size_of::<T>() as u32);
    unsafe { RegGetValueW(key, path, name, kind, None, Some(&mut v as *mut _ as *mut c_void), Some(&mut n)) }
        .is_ok()
        .then_some(v)
}

/// Is the taskbar light? Then the eye beside the clock has to be dark.
pub fn light_bar() -> bool {
    let path = w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
    number::<u32>(HKEY_CURRENT_USER, path, w!("SystemUsesLightTheme"), RRF_RT_REG_DWORD) == Some(1)
}

/// The region the person chose, for times and numbers.
pub fn locale() -> String {
    let mut name = [0u16; 85];
    let n = unsafe { GetUserDefaultLocaleName(&mut name) } as usize;
    String::from_utf16_lossy(&name[..n.saturating_sub(1)])
}

fn less_motion() -> bool {
    let mut on = BOOL(1);
    let asked = unsafe {
        SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut on as *mut _ as *mut c_void), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0))
    };
    asked.is_ok() && !on.as_bool()
}

// ---------- What the app does ----------

pub fn sound() {
    static BELL: LazyLock<Vec<u8>> = LazyLock::new(super::bell);
    unsafe {
        let _ = PlaySoundW(PCWSTR(BELL.as_ptr() as *const u16), None, SND_MEMORY | SND_ASYNC | SND_NODEFAULT);
    }
}

/// Starts with the computer? `set` changes it first.
pub fn login(app: &AppHandle, set: Option<bool>) -> bool {
    let start = app.autolaunch();
    match set {
        Some(true) => drop(start.enable()),
        Some(false) => drop(start.disable()),
        None => {}
    }
    start.is_enabled().unwrap_or(false)
}

/// Shows the card at the bottom centre of the screen with the pointer, without taking the keyboard.
pub fn place_card(card: &WebviewWindow, width: f64, height: f64) {
    let Ok(hwnd) = card.hwnd() else { return };
    let Some((area, scale)) = pointer_area() else { return };
    let (width, height) = ((width * scale) as i32, (height * scale).ceil() as i32);
    unsafe {
        let _ = SetWindowPos(
            HWND(hwnd.0), Some(HWND_TOPMOST), (area.left + area.right - width) / 2,
            area.bottom - height - (24.0 * scale) as i32, width, height, SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
    }
}

pub fn close_card() {}

/// The webview draws its own round corners.
pub fn round(_: &WebviewWindow) {}

enum Order {
    Glow { alpha: f32, rgb: u32, ms: u32 },
    Blink { rgb: u32 },
}

fn order(o: Order) {
    static PAINTER: LazyLock<mpsc::Sender<Order>> = LazyLock::new(|| {
        let (tx, rx) = mpsc::channel();
        std::thread::Builder::new().name("glow".into()).spawn(move || paint(rx)).expect("a thread for the glow");
        tx
    });
    let _ = PAINTER.send(o);
}

/// Brings the glow to this opacity within `ms`. 0 takes it away.
pub fn glow(alpha: f32, rgb: u32, ms: u32) {
    order(Order::Glow { alpha, rgb, ms });
}

pub fn blink(rgb: u32) {
    order(Order::Blink { rgb });
}

// ---------- The painter's thread ----------

fn paint(orders: mpsc::Receiver<Order>) {
    let mut windows: Vec<(HWND, RECT)> = vec![];
    let mut colour = 0;
    let (mut from, mut to, mut now) = (0f32, 0f32, 0f32);
    let (mut start, mut length) = (Instant::now(), 1f32);
    loop {
        let next = if windows.is_empty() {
            match orders.recv() {
                Ok(o) => Some(o),
                Err(_) => return,
            }
        } else {
            orders.recv_timeout(Duration::from_millis(if now == to { 50 } else { 16 })).ok()
        };
        match next {
            Some(Order::Glow { alpha, rgb, ms }) => {
                let screens = screens();
                let same = colour == rgb && windows.iter().map(|w| w.1).eq(screens.iter().copied());
                if alpha > 0.0 && !same {
                    let old = std::mem::take(&mut windows);
                    windows = screens.iter().filter_map(|r| glow_window(*r, rgb, now).ok().map(|h| (h, *r))).collect();
                    close(old);
                    colour = rgb;
                }
                (from, to, start, length) = (now, alpha, Instant::now(), ms.max(1) as f32 / 1000.0);
            }
            Some(Order::Blink { rgb }) => {
                let _ = blink_once(rgb);
            }
            None => {}
        }
        if now != to {
            now = from + (to - from) * (start.elapsed().as_secs_f32() / length).min(1.0);
            for (h, _) in &windows {
                let _ = unsafe { UpdateLayeredWindow(*h, None, None, None, None, None, COLORREF(0), Some(&blend(now)), ULW_ALPHA) };
            }
        }
        if now == 0.0 && to == 0.0 {
            close(std::mem::take(&mut windows));
        }
        pump();
    }
}

fn close(windows: Vec<(HWND, RECT)>) {
    for (h, _) in windows {
        let _ = unsafe { DestroyWindow(h) };
    }
}

fn pump() {
    let mut m = MSG::default();
    unsafe {
        while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
            DispatchMessageW(&m);
        }
    }
}

fn info(m: HMONITOR) -> Option<MONITORINFO> {
    let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    unsafe { GetMonitorInfoW(m, &mut i) }.as_bool().then_some(i)
}

/// The free area of the screen with the pointer, and that screen's scaling.
fn pointer_area() -> Option<(RECT, f64)> {
    let (mut p, mut dpi, mut same) = (POINT::default(), 96, 96);
    unsafe {
        let _ = GetCursorPos(&mut p);
        let m = MonitorFromPoint(p, MONITOR_DEFAULTTOPRIMARY);
        let _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut dpi, &mut same);
        info(m).map(|i| (i.rcWork, dpi as f64 / 96.0))
    }
}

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

/// A window that no click and no key can reach.
fn layer(r: RECT) -> Result<HWND> {
    unsafe {
        let inst: HINSTANCE = GetModuleHandleW(PCWSTR::null())?.into();
        let class = WNDCLASSW { lpfnWndProc: Some(wndproc), hInstance: inst, lpszClassName: w!("StackdGlanceLight"), ..Default::default() };
        RegisterClassW(&class); // a second registration fails, and that is fine
        let h = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
            class.lpszClassName, w!("Stack'd Glance"), WS_POPUP,
            r.left, r.top, r.right - r.left, r.bottom - r.top, None, None, Some(inst), None,
        )?;
        if !cfg!(debug_assertions) {
            let _ = SetWindowDisplayAffinity(h, WDA_EXCLUDEFROMCAPTURE); // not in recordings and shared screens
        }
        Ok(h)
    }
}

fn blend(alpha: f32) -> BLENDFUNCTION {
    BLENDFUNCTION {
        BlendOp: AC_SRC_OVER as u8, BlendFlags: 0,
        SourceConstantAlpha: (alpha.clamp(0.0, 1.0) * 255.0) as u8, AlphaFormat: AC_SRC_ALPHA as u8,
    }
}

/// A picture in memory that a layer can show. Freed when dropped.
struct Picture { dc: HDC, bitmap: HBITMAP, old: HGDIOBJ, bits: *mut u32, width: i32, height: i32 }

impl Picture {
    fn new(width: i32, height: i32) -> Result<Self> {
        let header = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: width, biHeight: -height, biPlanes: 1, biBitCount: 32, ..Default::default()
        };
        let mut bits = std::ptr::null_mut();
        unsafe {
            let bitmap = CreateDIBSection(None, &BITMAPINFO { bmiHeader: header, ..Default::default() }, DIB_RGB_COLORS, &mut bits, None, 0)?;
            let dc = CreateCompatibleDC(None);
            Ok(Picture { dc, bitmap, old: SelectObject(dc, bitmap.into()), bits: bits as *mut u32, width, height })
        }
    }

    /// `alpha` gives the opacity of each point.
    fn fill(&mut self, rgb: u32, alpha: impl Fn(i32, i32) -> f32) {
        let pixels = unsafe { std::slice::from_raw_parts_mut(self.bits, (self.width * self.height) as usize) };
        let part = |shift: u32, a: f32| (((rgb >> shift & 255) as f32 * a) as u32) << shift;
        for (i, pixel) in pixels.iter_mut().enumerate() {
            let a = alpha(i as i32 % self.width, i as i32 / self.width);
            *pixel = if a <= 0.0 { 0 } else { ((a * 255.0) as u32) << 24 | part(16, a) | part(8, a) | part(0, a) };
        }
    }

    fn show(&self, h: HWND, x: i32, y: i32, alpha: f32) -> Result<()> {
        unsafe {
            UpdateLayeredWindow(
                h, None, Some(&POINT { x, y }), Some(&SIZE { cx: self.width, cy: self.height }),
                Some(self.dc), Some(&POINT::default()), COLORREF(0), Some(&blend(alpha)), ULW_ALPHA,
            )?;
            let _ = ShowWindow(h, SW_SHOWNOACTIVATE);
        }
        Ok(())
    }
}

impl Drop for Picture {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteDC(self.dc);
        }
    }
}

fn glow_window(r: RECT, rgb: u32, alpha: f32) -> Result<HWND> {
    let h = layer(r)?;
    let (width, height) = (r.right - r.left, r.bottom - r.top);
    let depth = width.min(height) as f32 * 0.14;
    let side = |i: i32, n: i32| (1.0 - i.min(n - 1 - i) as f32 / depth).max(0.0).powi(2);
    let across: Vec<f32> = (0..width).map(|x| side(x, width)).collect();
    let down: Vec<f32> = (0..height).map(|y| side(y, height)).collect();
    let mut picture = Picture::new(width, height)?;
    picture.fill(rgb, |x, y| 1.0 - (1.0 - across[x as usize]) * (1.0 - down[y as usize]));
    picture.show(h, r.left, r.top, alpha)?;
    Ok(h)
}

/// One lid: it appears, closes and is gone, in under a second.
fn blink_once(rgb: u32) -> Result<()> {
    let Some((area, scale)) = pointer_area() else { return Ok(()) };
    let s = scale as f32;
    let (width, height) = ((116.0 * s) as i32, (32.0 * s) as i32);
    let (x, y) = ((area.left + area.right - width) / 2, area.bottom - height - (6.0 * s) as i32);
    let lid = lid(width, s);
    let still = less_motion();
    let mut picture = Picture::new(width, height)?;
    let h = layer(RECT { left: x, top: y, right: x + width, bottom: y + height })?;
    let start = Instant::now();
    loop {
        let t = start.elapsed().as_secs_f32();
        if t >= 0.9 {
            break;
        }
        let open = if still { 1.0 } else { 1.0 - 0.92 * ((t - 0.22) / 0.38).clamp(0.0, 1.0) };
        let seen = 0.75 * (t / 0.22).min((0.9 - t) / 0.3).clamp(0.0, 1.0);
        let base = 27.0 * s;
        picture.fill(rgb, |px, py| {
            lid[px as usize].map_or(0.0, |(rise, slope)| {
                let off = (py as f32 + 0.5 - (base - rise * open)).abs() / (1.0 + (slope * open).powi(2)).sqrt();
                (1.5 * s + 0.5 - off).clamp(0.0, 1.0)
            })
        });
        picture.show(h, x, y, seen)?;
        pump();
        std::thread::sleep(Duration::from_millis(30));
    }
    unsafe { DestroyWindow(h) }
}

/// The curve "M4 26C24 2 92 2 112 26" of the look page: height above the base and slope for each column.
fn lid(width: i32, s: f32) -> Vec<Option<(f32, f32)>> {
    let bezier = |a: f32, b: f32, c: f32, d: f32, t: f32| {
        let u = 1.0 - t;
        u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d
    };
    let points: Vec<(f32, f32)> = (0..=200)
        .map(|i| i as f32 / 200.0)
        .map(|t| (bezier(4.0, 24.0, 92.0, 112.0, t) * s, (27.0 - bezier(26.0, 2.0, 2.0, 26.0, t)) * s))
        .collect();
    (0..width)
        .map(|x| {
            let x = x as f32 + 0.5;
            let p = points.windows(2).find(|p| x >= p[0].0 && x < p[1].0)?;
            let slope = (p[1].1 - p[0].1) / (p[1].0 - p[0].0);
            Some((p[0].1 + slope * (x - p[0].0), slope))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A list of our own in the registry, written as Windows does when an app starts and stops recording.
    #[test]
    fn a_device_is_noticed_when_it_starts_and_stops() {
        let path = format!(r"Software\Stackd Glance Test {}", std::process::id());
        let write = |app: &str, name: PCWSTR, time: u64| unsafe {
            let key = HSTRING::from(format!(r"{path}\NonPackaged\{app}"));
            RegSetKeyValueW(HKEY_CURRENT_USER, &key, name, REG_QWORD.0, Some(&time as *const _ as *const c_void), 8).ok().unwrap()
        };
        let (start, stop) = (w!("LastUsedTimeStart"), w!("LastUsedTimeStop"));
        let mut watch = Watch::new(path.clone());
        assert!(watch.apps().is_empty(), "nothing there yet");

        write("one", start, 5);
        write("one", stop, 9);
        assert!(watch.apps().is_empty(), "used before, not now");
        write("one", stop, 0);
        assert_eq!(watch.apps(), ["one"]);
        assert!(watch.unchanged(), "not read again without a change");
        assert_eq!(watch.apps(), ["one"]);
        write("two", start, 6);
        write("two", stop, 0);
        assert_eq!(watch.apps(), ["one", "two"]);
        write("one", stop, 11);
        assert_eq!(watch.apps(), ["two"]);
        write("two", stop, 12);
        assert!(watch.apps().is_empty());

        unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(path.as_str())).ok().unwrap() };
        assert!(watch.apps().is_empty(), "the list is gone");
    }

    /// Not a check: prints what each part of a look costs. cargo test --release cost -- --ignored --nocapture
    #[test]
    #[ignore]
    fn cost() {
        let time = |name: &str, f: &dyn Fn()| {
            f();
            let start = Instant::now();
            (0..50).for_each(|_| f());
            println!("{name}: {} microseconds", start.elapsed().as_micros() / 50);
        };
        time("idle", &|| _ = idle());
        time("locked", &|| _ = locked());
        time("kept awake", &|| _ = kept_awake());
        time("front", &|| _ = front_fills_screen(&front_class()));
        time("state", &|| _ = unsafe { SHQueryUserNotificationState() });
        time("playing", &|| _ = playing());
        time("devices", &|| _ = devices());
        time("devices, all read", &|| walk(HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\microphone", &mut vec![]));
        time("everything", &|| _ = read());
    }
}
