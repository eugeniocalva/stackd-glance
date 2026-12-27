//! Ties the rules to the computer: one loop that looks, decides and shows.

use chrono::{DateTime, Local};
use serde::Serialize;
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{
        Mutex, MutexGuard,
        atomic::{AtomicBool, Ordering::SeqCst},
        mpsc,
    },
    time::Duration,
};
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent,
    image::Image,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

use crate::{
    engine::{Act, Engine, Event, Phase, Signals},
    platform::{self, Raw},
    settings::{self, BLINK_EVERY, COLOURS, Settings},
    stats::{Day, Stats},
};

const BLINK_COLOUR: u32 = 0x6a6be0;
/// An app that holds the microphone longer than this gets a note in the panel.
const LONG_CALL: f64 = 4.0 * 3600.0;
pub const WIDTH: f64 = 320.0;

/// Everything a screen needs to know. Sent whenever it changes.
#[derive(Serialize, Clone, PartialEq, Default, Debug)]
#[serde(rename_all = "camelCase")]
pub struct View {
    /// counting, eye, offer, long, done
    kind: &'static str,
    left: u32,
    working: bool,
    /// Minutes to the next eye break and the next longer one.
    next: u32,
    next_long: Option<u32>,
    /// call, show, after, film, paused, hours
    reason: Option<&'static str>,
    paused_until: Option<i64>,
    note: Option<App>,
    /// Breaks taken and offered today.
    today: Option<(u32, u32)>,
}

#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct App {
    id: String,
    name: String,
}

impl App {
    fn new(id: &str) -> Self {
        App { id: id.into(), name: platform::app_name(id) }
    }
}

struct Core {
    engine: Engine,
    settings: Settings,
    stats: Stats,
    stats_changed: bool,
    signals: Signals,
    /// Since when each app has held the microphone.
    mic: HashMap<String, f64>,
    /// How bright the glow is, 0 to 1, before the person's own strength.
    level: f64,
    sent: (f32, u32),
    /// The glow shows until then because its settings are being changed.
    preview: f64,
    blink: f64,
    last: f64,
    saved: f64,
    view: View,
    tray: Tray,
}

pub struct Glance {
    core: Mutex<Core>,
    wake: Mutex<mpsc::Sender<()>>,
    dir: PathBuf,
    panel: Panel,
}

/// A browser part needs most of a second to start. So the panel is prepared, unseen, as soon as the pointer
/// rests on the eye. The click then only shows it.
#[derive(Default)]
struct Panel {
    /// The pointer is on the eye.
    hover: AtomicBool,
    /// The person clicked.
    wanted: AtomicBool,
    /// It has drawn itself and lies in its place.
    drawn: AtomicBool,
    building: Mutex<()>,
    closed: Mutex<f64>,
}

type Answer<T> = Result<T, String>;

impl Glance {
    fn core(&self) -> MutexGuard<'_, Core> {
        // A panic elsewhere must not stop the reminders.
        self.core.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn wake(&self) {
        let _ = self.wake.lock().unwrap_or_else(|e| e.into_inner()).send(());
    }

    fn save_settings(&self, s: &Settings) {
        if let Err(e) = settings::save(&self.dir.join("settings.json"), s) {
            eprintln!("settings not saved: {e}");
        }
    }

    pub fn save_stats(&self) {
        let mut core = self.core();
        if core.stats_changed && settings::save(&self.dir.join("statistics.json"), &core.stats).is_ok() {
            core.stats_changed = false;
        }
    }
}

pub fn text(path: &str) -> String {
    static TEXT: std::sync::LazyLock<serde_json::Value> =
        std::sync::LazyLock::new(|| serde_json::from_str(include_str!("../../src/text.en.json")).expect("the text file is valid"));
    TEXT.pointer(path).and_then(|v| v.as_str()).unwrap_or(path).to_string()
}

// ---------- Start ----------

pub fn start(app: &AppHandle) -> tauri::Result<()> {
    let dir = match std::env::var_os("GLANCE_DIR") {
        Some(dir) if cfg!(debug_assertions) => dir.into(),
        _ => app.path().app_config_dir()?,
    };
    let first = !dir.join("settings.json").exists();
    let settings = settings::load::<Settings>(&dir.join("settings.json")).tidy();
    let stats = settings::load(&dir.join("statistics.json"));
    let now = platform::uptime();
    let (tx, rx) = mpsc::channel();
    let shortcut = settings.shortcut.clone();
    app.manage(Glance {
        core: Mutex::new(Core {
            engine: Engine::new(), settings, stats, stats_changed: false, signals: Signals::default(), mic: HashMap::new(),
            level: 0.0, sent: (0.0, 0), preview: 0.0, blink: 0.0, last: now, saved: now, view: View::default(),
            tray: (usize::MAX, false, String::new()),
        }),
        wake: Mutex::new(tx),
        dir,
        panel: Panel::default(),
    });
    tray(app)?;
    if let Some(keys) = shortcut {
        let _ = listen_to(app, &keys);
    }
    let handle = app.clone();
    std::thread::Builder::new().name("glance".into()).spawn(move || {
        loop {
            let wait = step(&handle);
            let _ = rx.recv_timeout(Duration::from_millis(wait));
        }
    })?;
    if first {
        app.state::<Glance>().save_settings(&app.state::<Glance>().core().settings);
        open_settings(app);
    }
    // For the checks in a test build: opens one screen right away.
    #[cfg(debug_assertions)]
    match std::env::var("GLANCE_SHOW").as_deref() {
        Ok("card") => act(app, Act::Rest),
        Ok("panel") => open_panel(app),
        Ok("hover") => {
            prepare_panel(app);
            let app = app.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(1500));
                open_panel(&app);
            });
        }
        Ok("settings") => open_settings(app),
        _ => {}
    }
    Ok(())
}

fn tray(app: &AppHandle) -> tauri::Result<()> {
    let item = |id: &str, key: &str| MenuItem::with_id(app, id, text(key), true, None::<&str>);
    let menu = Menu::with_items(app, &[
        &item("open", "/tray/open")?, &item("rest", "/tray/restNow")?, &item("settings", "/tray/settings")?, &item("quit", "/tray/quit")?,
    ])?;
    TrayIconBuilder::with_id("eye")
        .icon_templated(eye(0, platform::light_bar())?)
        .tooltip(text("/name"))
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, e| match e.id().as_ref() {
            "open" => open_panel(app),
            "rest" => act(app, Act::Rest),
            "settings" => open_settings(app),
            _ => quit(app),
        })
        .on_tray_icon_event(|tray, e| {
            let app = tray.app_handle();
            match e {
                TrayIconEvent::Enter { .. } => prepare_panel(app),
                TrayIconEvent::Leave { .. } => forget_panel(app),
                TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } => {
                    // The click on the eye has just closed the panel by taking its focus. That was the wish.
                    let closed = *app.state::<Glance>().panel.closed.lock().unwrap_or_else(|e| e.into_inner());
                    if platform::uptime() - closed > 0.4 {
                        open_panel(app);
                    }
                }
                _ => {}
            }
        })
        .build(app)?;
    Ok(())
}

/// Running, waiting or paused, resting. Dark on a light bar and the other way round. The Mac colours it itself.
fn eye(state: usize, light: bool) -> tauri::Result<Image<'static>> {
    macro_rules! eyes {
        ($end:literal) => {
            [
                include_bytes!(concat!("../icons/eye-on-", $end, ".png")).as_slice(),
                include_bytes!(concat!("../icons/eye-wait-", $end, ".png")).as_slice(),
                include_bytes!(concat!("../icons/eye-rest-", $end, ".png")).as_slice(),
            ]
        };
    }
    let set = if cfg!(target_os = "macos") { eyes!("mac") } else if light { eyes!("dark") } else { eyes!("light") };
    Image::from_bytes(set[state])
}

// ---------- The loop ----------

/// Looks once, acts, and says how many milliseconds to wait until the next look.
fn step(app: &AppHandle) -> u64 {
    let raw = platform::look();
    let clock = Local::now();
    let now = platform::uptime();
    let glance = app.state::<Glance>();
    let mut guard = glance.core();
    let core = &mut *guard;
    let dt = (now - core.last).clamp(0.0, 2.0);
    core.last = now;

    let signals = platform::judge(&raw, &core.settings.ignored);
    core.signals = signals;
    core.mic.retain(|app, _| raw.mic.contains(app));
    for app in &raw.mic {
        core.mic.entry(app.clone()).or_insert(now);
    }

    let rules = core.settings.rules(clock);
    let before = core.engine.phase;
    let tick = core.engine.tick(now, &signals, &rules);
    if core.settings.stats_on && core.stats.add(clock.date_naive(), &tick, None) {
        core.stats_changed = true;
    }
    if core.engine.phase == Phase::Done && before != Phase::Done && core.settings.sound && !signals.locked {
        platform::sound();
    }

    glow(core, now, dt);
    let calm = core.engine.phase == Phase::Counting && !core.engine.away && !rules.quiet;
    if core.settings.blink_on && calm && !signals.call && !signals.show && !signals.film && core.level == 0.0 {
        core.blink += dt;
        let every = BLINK_EVERY[core.settings.blink_speed];
        if core.blink >= every {
            core.blink -= every; // keeps the rest, so that 8 a minute are 8 a minute
            platform::blink(BLINK_COLOUR);
        }
    } else {
        core.blink = 0.0;
    }

    let view = look(core, clock, &raw, now);
    let changed = view != core.view;
    let card = matches!(view.kind, "eye" | "offer" | "long" | "done");
    core.view = view.clone();
    let tray = eye_for(&view);
    let old_tray = std::mem::replace(&mut core.tray, tray.clone());
    let wait = if core.engine.showing() || core.level > 0.0 || core.preview > now {
        200
    } else if core.engine.phase != Phase::Counting || core.settings.blink_on {
        1000
    } else {
        2000 // most of the day. A break may come up to 5 seconds late (NFR-003)
    };
    let save = core.stats_changed && (tick.event.is_some() || now - core.saved > 300.0);
    if save {
        core.saved = now;
    }
    // From here on without the lock: windows and the eye need the main thread, which may be waiting for it.
    drop(guard);
    if save {
        glance.save_stats();
    }
    if tray != old_tray {
        update_tray(app, &old_tray, &tray);
    }
    if changed {
        let _ = app.emit("view", &view);
    }
    match (card, app.get_webview_window("card")) {
        (true, None) => {
            if let Err(e) = open_card(app) {
                eprintln!("no card: {e}");
            }
        }
        (false, Some(window)) => {
            platform::close_card();
            let _ = window.destroy();
        }
        _ => {}
    }
    wait
}

/// The glow is the countdown: strongest at the start, fainter with every second.
fn glow(core: &mut Core, now: f64, dt: f64) {
    let part = |left: f64, all: f64| if all > 0.0 { (left / all).clamp(0.0, 1.0) } else { 0.0 };
    let length = core.settings.length_s as f64;
    let aim = match core.engine.phase {
        Phase::Eye { .. } if core.engine.working => 0.75,
        Phase::Eye { left, .. } => 0.35 + 0.65 * part(left, length),
        Phase::Film { .. } => 0.5,
        Phase::Offer => 0.75,
        Phase::Long { left } => 0.2 + 0.4 * part(left, core.settings.long_length_min as f64 * 60.0),
        _ if core.preview > now => 1.0,
        _ => 0.0,
    };
    // Up in two seconds, down in one, so that nothing ever flashes. While choosing, faster.
    let (up, down) = if core.preview > now { (2.5, 1.0) } else { (0.5, 1.0) };
    core.level += (aim - core.level).clamp(-down * dt.max(0.05), up * dt.max(0.05));
    if core.level < 0.004 && aim == 0.0 {
        core.level = 0.0;
    }
    let send = ((core.level * core.settings.strength as f64 / 100.0) as f32, COLOURS[core.settings.colour]);
    if send != core.sent {
        platform::glow(send.0, send.1, 220);
        core.sent = send;
    }
}

fn look(core: &Core, clock: DateTime<Local>, raw: &Raw, now: f64) -> View {
    let (e, s) = (&core.engine, &core.settings);
    let rules = s.rules(clock);
    let (kind, left) = match e.phase {
        Phase::Eye { left, .. } => ("eye", left),
        Phase::Offer => ("offer", s.long_length_min as f64 * 60.0),
        Phase::Long { left } => ("long", left),
        Phase::Done => ("done", 0.0),
        _ => ("counting", 0.0),
    };
    let minutes = |seconds: f64| (seconds / 60.0).ceil() as u32;
    let paused = s.paused(clock);
    let reason = if paused {
        Some("paused")
    } else if rules.quiet {
        Some("hours")
    } else if core.signals.call {
        Some("call")
    } else if core.signals.show {
        Some("show")
    } else if e.phase == Phase::Waiting {
        Some("after")
    } else if core.signals.film {
        Some("film")
    } else {
        None
    };
    let day = s.stats_on.then(|| core.stats.week(clock.date_naive())[0].1.unwrap_or_default());
    View {
        kind,
        left: left.ceil().max(0.0) as u32,
        working: e.working,
        next: minutes(e.next_eye(&rules)),
        next_long: e.next_long(&rules).map(minutes),
        reason,
        paused_until: s.paused_until.filter(|_| paused),
        note: raw.mic.iter()
            .find(|app| !s.ignored.contains(app) && core.mic.get(*app).is_some_and(|since| now - since > LONG_CALL))
            .map(|app| App::new(app)),
        today: day.map(|d| (d.taken, d.taken + d.skipped + d.missed)),
    }
}

/// Which eye, on which bar, and what it says when the pointer rests on it.
type Tray = (usize, bool, String);

fn eye_for(v: &View) -> Tray {
    let (state, words) = match (v.kind, v.reason) {
        ("counting", Some("paused" | "hours")) => (1, text("/tray/paused")),
        ("counting", Some("call" | "show" | "after")) => (1, text("/tray/wait")),
        ("counting", _) => (0, text("/tray/next").replace("{n}", &v.next.to_string())),
        _ => (2, text("/tray/rest")),
    };
    (state, platform::light_bar(), words)
}

fn update_tray(app: &AppHandle, old: &Tray, new: &Tray) {
    let Some(tray) = app.tray_by_id("eye") else { return };
    if (new.0, new.1) != (old.0, old.1) {
        if let Ok(image) = eye(new.0, new.1) {
            let _ = tray.set_icon_templated(Some(image));
        }
    }
    let _ = tray.set_tooltip(Some(format!("{}\n{}", text("/name"), new.2)));
}

// ---------- Windows ----------

fn window<'a>(app: &'a AppHandle, name: &str) -> WebviewWindowBuilder<'a, tauri::Wry, AppHandle> {
    let b = WebviewWindowBuilder::new(app, name, WebviewUrl::App(format!("index.html#{name}").into())).title(text("/name")).visible(false);
    // The first part is what Tauri sets by itself. The language gives the time fields 24 hours or AM and PM.
    // All windows need the same words here, because they share one browser part.
    #[cfg(windows)]
    let b = b.additional_browser_args(&format!(
        "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --lang={}",
        platform::locale()
    ));
    b
}

fn open_card(app: &AppHandle) -> tauri::Result<()> {
    let b = window(app, "card")
        .inner_size(WIDTH, 140.0)
        .decorations(false)
        .resizable(false)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .focusable(false)
        .accept_first_mouse(true)
        .content_protected(!cfg!(debug_assertions));
    #[cfg(windows)]
    let b = b.transparent(true);
    b.build().map(drop)
}

pub fn open_panel(app: &AppHandle) {
    #[cfg(debug_assertions)]
    println!("open: panel");
    app.state::<Glance>().panel.wanted.store(true, SeqCst);
    let app = app.clone();
    // Never on the main thread: on Windows, building a window there from an event would lock up.
    std::thread::spawn(move || match build_panel(&app) {
        // Otherwise it shows itself as soon as it has drawn itself.
        Some(window) if app.state::<Glance>().panel.drawn.load(SeqCst) => {
            let _ = window.show();
            let _ = window.set_focus();
            #[cfg(debug_assertions)]
            println!("shown: panel");
        }
        _ => {}
    });
}

fn prepare_panel(app: &AppHandle) {
    app.state::<Glance>().panel.hover.store(true, SeqCst);
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(100)); // only passing by?
        if app.state::<Glance>().panel.hover.load(SeqCst) {
            build_panel(&app);
        }
    });
}

fn forget_panel(app: &AppHandle) {
    app.state::<Glance>().panel.hover.store(false, SeqCst);
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(3));
        let panel = &app.state::<Glance>().panel;
        if !panel.hover.load(SeqCst) && !panel.wanted.load(SeqCst) {
            if let Some(window) = app.get_webview_window("panel") {
                let _ = window.destroy();
            }
        }
    });
}

/// The panel, unseen at first. The one that is there already, if there is one.
fn build_panel(app: &AppHandle) -> Option<WebviewWindow> {
    let glance = app.state::<Glance>();
    let _one_at_a_time = glance.panel.building.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(open) = app.get_webview_window("panel") {
        return Some(open);
    }
    glance.panel.drawn.store(false, SeqCst);
    let b = window(app, "panel")
        .inner_size(WIDTH, 360.0)
        .decorations(false)
        .resizable(false)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true);
    #[cfg(windows)]
    let b = b.transparent(true);
    let built = b.build().ok()?;
    platform::round(&built);
    let copy = built.clone();
    built.on_window_event(move |e| {
        let panel = &copy.state::<Glance>().panel;
        match e {
            WindowEvent::Focused(false) if copy.is_visible().unwrap_or(false) => {
                *panel.closed.lock().unwrap_or_else(|e| e.into_inner()) = platform::uptime();
                let _ = copy.destroy();
            }
            WindowEvent::Destroyed => {
                panel.wanted.store(false, SeqCst);
                panel.drawn.store(false, SeqCst);
            }
            _ => {}
        }
    });
    Some(built)
}

pub fn open_settings(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        if let Some(open) = app.get_webview_window("settings") {
            let _ = open.unminimize();
            let _ = open.set_focus();
            return;
        }
        let _ = window(&app, "settings").inner_size(780.0, 620.0).min_inner_size(560.0, 420.0).center().build();
    });
}

/// The screen has drawn itself and knows its height. Only now it is shown, so nothing flickers.
#[tauri::command]
pub async fn ready(window: WebviewWindow, height: f64) -> Answer<()> {
    let ok = |r: tauri::Result<()>| r.map_err(|e| e.to_string());
    #[cfg(debug_assertions)]
    println!("ready: {} {height}", window.label());
    match window.label() {
        "card" => platform::place_card(&window, WIDTH, height),
        "panel" => {
            ok(window.set_size(tauri::LogicalSize::new(WIDTH, height)))?;
            ok(place_panel(&window, height))?;
            let panel = &window.state::<Glance>().panel;
            if !panel.drawn.swap(true, SeqCst) && panel.wanted.load(SeqCst) {
                ok(window.show())?;
                ok(window.set_focus())?;
            }
        }
        _ => {
            ok(window.show())?;
            ok(window.set_focus())?;
        }
    }
    Ok(())
}

/// Next to the eye: under the Mac's menu bar, above the Windows taskbar, always inside the screen.
fn place_panel(window: &WebviewWindow, height: f64) -> tauri::Result<()> {
    let eye = window.app_handle().tray_by_id("eye").and_then(|t| t.rect().ok().flatten());
    let (x, y, w) = match &eye {
        Some(r) => {
            let (p, s) = (r.position.to_physical::<f64>(1.0), r.size.to_physical::<f64>(1.0));
            (p.x, p.y, s.width)
        }
        None => (f64::MAX, f64::MAX, 0.0),
    };
    let screens = window.available_monitors()?;
    let inside = |m: &&tauri::Monitor| {
        let (p, s) = (m.position(), m.size());
        x >= p.x as f64 && x < p.x as f64 + s.width as f64 && y >= p.y as f64 && y < p.y as f64 + s.height as f64
    };
    let Some(m) = screens.iter().find(inside).cloned().or(window.primary_monitor()?) else { return Ok(()) };
    let area = m.work_area();
    let scale = m.scale_factor();
    let (gap, width, height) = (8.0 * scale, WIDTH * scale, height * scale);
    let (left, top) = (area.position.x as f64, area.position.y as f64);
    let (right, bottom) = (left + area.size.width as f64, top + area.size.height as f64);
    let at = PhysicalPosition::new(
        (x + w / 2.0 - width / 2.0).clamp(left + gap, right - width - gap),
        if y < (top + bottom) / 2.0 { top + gap } else { bottom - height - gap },
    );
    window.set_position(at)
}

// ---------- What the screens and the shortcut can ask for ----------

fn act(app: &AppHandle, act: Act) {
    let glance = app.state::<Glance>();
    {
        let mut core = glance.core();
        let core = &mut *core;
        let clock = Local::now();
        let rules = core.settings.rules(clock);
        let event: Option<Event> = core.engine.act(act, &rules);
        if core.settings.stats_on && core.stats.add(clock.date_naive(), &Default::default(), event) {
            core.stats_changed = true;
        }
    }
    glance.save_stats();
    glance.wake();
}

pub fn quit(app: &AppHandle) {
    app.state::<Glance>().save_stats();
    app.exit(0);
}

/// Listens to these keys and no others. During a break they skip it, otherwise they start one.
fn listen_to(app: &AppHandle, keys: &str) -> Answer<()> {
    app.global_shortcut()
        .on_shortcut(keys, |app, _, e| {
            if e.state == ShortcutState::Pressed {
                let on = app.state::<Glance>().core().engine.showing();
                act(app, if on { Act::Skip } else { Act::Rest });
            }
        })
        .map_err(|e| e.to_string())
}

#[derive(Serialize)]
pub struct Hello {
    settings: Settings,
    view: View,
    locale: String,
    colours: Vec<String>,
    login: bool,
    ignored: Vec<App>,
    version: String,
}

#[tauri::command]
pub async fn hello(app: AppHandle) -> Hello {
    let (settings, view) = {
        let glance = app.state::<Glance>();
        let core = glance.core();
        (core.settings.clone(), core.view.clone())
    };
    Hello {
        ignored: settings.ignored.iter().map(|id| App::new(id)).collect(),
        settings,
        view,
        locale: platform::locale(),
        colours: COLOURS.iter().map(|c| format!("#{c:06x}")).collect(),
        login: platform::login(&app, None),
        version: app.package_info().version.to_string(),
    }
}

/// Takes new settings and gives back what was really kept.
#[tauri::command]
pub async fn change(app: AppHandle, settings: Settings) -> Answer<Settings> {
    let glance = app.state::<Glance>();
    let new = settings.tidy();
    let old = glance.core().settings.clone();
    if new.shortcut != old.shortcut {
        if let Some(keys) = &new.shortcut {
            listen_to(&app, keys)?;
        }
        if let Some(keys) = &old.shortcut {
            let _ = app.global_shortcut().unregister(keys.as_str());
        }
    }
    {
        let mut core = glance.core();
        if (new.strength, new.colour) != (old.strength, old.colour) {
            core.preview = platform::uptime() + 2.5;
        }
        core.settings = new.clone();
    }
    glance.save_settings(&new);
    glance.wake();
    Ok(new)
}

#[tauri::command]
pub async fn press(app: AppHandle, window: WebviewWindow, what: String) {
    match what.as_str() {
        "rest" => act(&app, Act::Rest),
        "skip" => act(&app, Act::Skip),
        "start" => act(&app, Act::StartLong),
        "later" => act(&app, Act::Later),
        "settings" => open_settings(&app),
        "quit" => quit(&app),
        "close" => drop(window.destroy()),
        _ => {}
    }
}

/// Minutes, 0 to go on, or nothing for "until tomorrow".
#[tauri::command]
pub async fn pause(app: AppHandle, minutes: Option<u32>) {
    let glance = app.state::<Glance>();
    let now = Local::now();
    let until = match minutes {
        Some(0) => None,
        Some(n) => Some(now + chrono::Duration::minutes(n as i64)),
        None => Some(settings::tomorrow(now)),
    };
    let new = {
        let mut core = glance.core();
        core.settings.paused_until = until.map(|t| t.timestamp_millis());
        core.settings.clone()
    };
    glance.save_settings(&new);
    glance.wake();
}

#[tauri::command]
pub async fn login(app: AppHandle, on: bool) -> bool {
    platform::login(&app, Some(on))
}

#[tauri::command]
pub async fn week(app: AppHandle) -> Vec<(chrono::NaiveDate, Option<Day>)> {
    app.state::<Glance>().core().stats.week(Local::now().date_naive())
}

#[tauri::command]
pub async fn forget(app: AppHandle) {
    let glance = app.state::<Glance>();
    {
        let mut core = glance.core();
        core.stats = Stats::default();
        core.stats_changed = false;
    }
    let _ = std::fs::remove_file(glance.dir.join("statistics.json"));
    glance.wake();
}
