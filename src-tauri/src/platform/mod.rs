//! What differs between Windows and the Mac, and the one rule that does not: what counts as busy.

use serde::Deserialize;

use crate::engine::Signals;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::*;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::*;

/// What the computer says, before anyone draws a conclusion.
#[derive(Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Raw {
    pub idle: f64,
    pub locked: bool,
    /// Apps using the microphone or the camera right now.
    pub mic: Vec<String>,
    pub camera: Vec<String>,
    /// The app in front fills its screen.
    pub full: bool,
    /// An app keeps the screen from going dark. Players, slide shows, calls and games do.
    pub awake: bool,
    /// A player says it is playing. The Mac does not tell, and always says yes.
    pub media: bool,
    /// Surely a slide show or a game.
    pub show: bool,
}

/// A test build can be told what is going on, in a file: GLANCE_RAW. So a call or a film can be played through
/// while somebody works at the computer.
pub fn look() -> Raw {
    #[cfg(debug_assertions)]
    if let Some(told) = std::env::var_os("GLANCE_RAW") {
        return std::fs::read(told).ok().and_then(|t| serde_json::from_slice(&t).ok()).unwrap_or_default();
    }
    read()
}

/// Full screen alone means nothing: on the Mac many people work that way all day.
pub fn judge(raw: &Raw, ignored: &[String]) -> Signals {
    let calls = |apps: &[String]| apps.iter().any(|a| !ignored.contains(a));
    let video = raw.awake && raw.media && !raw.show;
    Signals {
        idle: raw.idle,
        locked: raw.locked,
        call: calls(&raw.mic) || calls(&raw.camera),
        show: raw.show || (raw.full && raw.awake && !raw.media),
        video,
        film: raw.full && video,
    }
}

/// "C:#Program Files#Zoom#bin#Zoom.exe", "MSTeams_8wekyb3d8bbwe" and "us.zoom.xos" as a person would say it.
pub fn app_name(id: &str) -> String {
    let last = id.rsplit('#').next().unwrap_or(id);
    let name = match last.strip_suffix(".exe") {
        Some(name) => name,
        None if last.contains('_') => last.split('_').next().unwrap_or(last),
        None => last,
    };
    let mut letters = name.chars();
    letters.next().map(|c| c.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

/// A soft bell of 0.9 seconds as a WAV file, made here so that there is no sound file to ship.
pub fn bell() -> Vec<u8> {
    const RATE: u32 = 22050;
    let samples: Vec<u8> = (0..RATE * 9 / 10)
        .flat_map(|n| {
            let t = n as f32 / RATE as f32;
            let tone = |hz: f32, fade: f32| (t * hz * std::f32::consts::TAU).sin() * (-t * fade).exp();
            let v = (tone(528.0, 5.0) + 0.35 * tone(1056.0, 8.0)) * (t * 60.0).min(1.0) * 0.16;
            ((v * 32767.0) as i16).to_le_bytes()
        })
        .collect();
    let mut wav = Vec::with_capacity(samples.len() + 44);
    wav.extend(b"RIFF");
    wav.extend((samples.len() as u32 + 36).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    wav.extend([1, 0, 1, 0]);
    wav.extend(RATE.to_le_bytes());
    wav.extend((RATE * 2).to_le_bytes());
    wav.extend([2, 0, 16, 0]);
    wav.extend(b"data");
    wav.extend((samples.len() as u32).to_le_bytes());
    wav.extend(samples);
    wav
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw(full: bool, awake: bool, media: bool, show: bool) -> Signals {
        judge(&Raw { full, awake, media, show, ..Default::default() }, &[])
    }

    #[test] // REQ-012, REQ-015
    fn film_game_slide_show_and_ordinary_app_are_told_apart() {
        let film = raw(true, true, true, false);
        assert!(film.film && film.video && !film.show);
        let game = raw(true, true, false, false);
        assert!(game.show && !game.film);
        let slides = raw(true, true, true, true);
        assert!(slides.show && !slides.film);
        let editor = raw(true, false, false, false);
        assert!(!editor.show && !editor.film);
        let small_video = raw(false, true, true, false);
        assert!(small_video.video && !small_video.film);
        let music = raw(true, false, true, false);
        assert!(!music.video && !music.film);
    }

    #[test] // REQ-011, REQ-018
    fn microphone_or_camera_means_a_call_unless_the_app_is_ignored() {
        let mut r = Raw { mic: vec!["Recorder".into()], ..Default::default() };
        assert!(judge(&r, &[]).call);
        assert!(!judge(&r, &["Recorder".into()]).call);
        r.camera = vec!["Zoom".into()];
        assert!(judge(&r, &["Recorder".into()]).call);
    }

    #[test]
    fn apps_get_readable_names() {
        assert_eq!(app_name("C:#Program Files#Zoom#bin#Zoom.exe"), "Zoom");
        assert_eq!(app_name("MSTeams_8wekyb3d8bbwe"), "MSTeams");
        assert_eq!(app_name("C:#x#obs64.exe"), "Obs64");
        assert_eq!(app_name("FaceTime"), "FaceTime");
    }
}
