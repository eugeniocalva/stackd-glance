//! What the person can set, and working hours. One small file on the computer.

use chrono::{DateTime, Datelike, Duration, Local, Timelike};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{fs, io::Write, path::Path};

use crate::engine::Rules;

/// From and to, in minutes after midnight. When "to" is not after "from", it means the next day.
type Hours = Option<(u16, u16)>;

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct Settings {
    pub every_min: u32,
    pub length_s: u32,
    /// Percent.
    pub strength: u32,
    /// Place in `COLOURS`.
    pub colour: usize,
    pub sound: bool,
    pub shortcut: Option<String>,
    /// Milliseconds since 1970, by the computer's clock.
    pub paused_until: Option<i64>,
    /// Apps whose microphone or camera does not mean "in a call".
    pub ignored: Vec<String>,
    pub hours_on: bool,
    /// Monday to Sunday.
    pub hours: [Hours; 7],
    pub long_on: bool,
    pub long_every_min: u32,
    pub long_length_min: u32,
    pub blink_on: bool,
    /// Place in `BLINK_EVERY`.
    pub blink_speed: usize,
    pub stats_on: bool,
}

/// Apricot, rose, indigo, sea, leaf.
pub const COLOURS: [u32; 5] = [0xf2a365, 0xe8709a, 0x6a6be0, 0x2f9fb5, 0x4fa56c];
/// 8 times a minute, 2 times a minute, every 5 minutes.
pub const BLINK_EVERY: [f64; 3] = [7.5, 30.0, 300.0];

impl Default for Settings {
    fn default() -> Self {
        let day = Some((9 * 60, 18 * 60));
        Settings {
            every_min: 20,
            length_s: 20,
            strength: 70,
            colour: 0,
            sound: false,
            shortcut: None,
            paused_until: None,
            ignored: vec![],
            hours_on: false,
            hours: [day, day, day, day, day, None, None],
            long_on: false,
            long_every_min: 60,
            long_length_min: 5,
            blink_on: false,
            blink_speed: 0,
            stats_on: true,
        }
    }
}

impl Settings {
    /// Keeps every number within what the PRD allows, whatever the file or the screen says.
    pub fn tidy(mut self) -> Self {
        self.every_min = self.every_min.clamp(10, 60);
        self.length_s = self.length_s.clamp(10, 60);
        self.strength = self.strength.clamp(10, 100);
        self.colour = self.colour.min(COLOURS.len() - 1);
        self.long_every_min = self.long_every_min.clamp(30, 180);
        self.long_length_min = self.long_length_min.clamp(3, 20);
        self.blink_speed = self.blink_speed.min(BLINK_EVERY.len() - 1);
        for day in &mut self.hours {
            *day = day.map(|(a, b)| (a.min(1439), b.min(1440)));
        }
        self
    }

    pub fn paused(&self, now: DateTime<Local>) -> bool {
        self.paused_until.is_some_and(|t| now.timestamp_millis() < t)
    }

    pub fn off_hours(&self, now: DateTime<Local>) -> bool {
        self.hours_on && !within(&self.hours, now.weekday().num_days_from_monday() as usize, (now.hour() * 60 + now.minute()) as i32)
    }

    pub fn rules(&self, now: DateTime<Local>) -> Rules {
        let minute = 60.0 / speed();
        Rules {
            every: self.every_min as f64 * minute,
            length: self.length_s as f64,
            long: self.long_on.then_some((self.long_every_min as f64 * minute, self.long_length_min as f64 * 60.0)),
            quiet: self.paused(now) || self.off_hours(now),
        }
    }
}

/// A test build can wait seconds instead of minutes: GLANCE_FAST=60.
fn speed() -> f64 {
    if !cfg!(debug_assertions) {
        return 1.0;
    }
    std::env::var("GLANCE_FAST").ok().and_then(|v| v.parse().ok()).unwrap_or(1.0)
}

fn within(hours: &[Hours; 7], weekday: usize, minute: i32) -> bool {
    let hit = |day: usize, minute: i32| {
        hours[day].is_some_and(|(from, to)| {
            let (from, to) = (from as i32, to as i32);
            minute >= from && minute < if to <= from { to + 1440 } else { to }
        })
    };
    // The second half is the night shift that began yesterday.
    hit(weekday, minute) || hit((weekday + 6) % 7, minute + 1440)
}

/// "Until tomorrow" ends at 4 in the morning, and never within the next four hours.
pub fn tomorrow(now: DateTime<Local>) -> DateTime<Local> {
    let mut t = now + Duration::hours(4);
    while t.hour() != 4 {
        t += Duration::minutes(60 - t.minute() as i64);
    }
    t - Duration::minutes(t.minute() as i64) - Duration::seconds(t.second() as i64)
}

/// Reads a file. A damaged one is put aside, so that the app always starts.
pub fn load<T: DeserializeOwned + Default>(path: &Path) -> T {
    let Ok(text) = fs::read_to_string(path) else { return T::default() };
    serde_json::from_str(&text).unwrap_or_else(|_| {
        let _ = fs::rename(path, path.with_extension("damaged"));
        T::default()
    })
}

/// Writes beside the file and then swaps, so a crash in the middle leaves the old one whole.
pub fn save<T: Serialize>(path: &Path, value: &T) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let new = path.with_extension("new");
    let mut file = fs::File::create(&new)?;
    file.write_all(&serde_json::to_vec_pretty(value)?)?;
    file.sync_all()?;
    drop(file);
    fs::rename(new, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn at(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> DateTime<Local> {
        Local.with_ymd_and_hms(y, mo, d, h, mi, 0).unwrap()
    }

    #[test] // REQ-026
    fn silent_after_six_and_on_saturday() {
        let s = Settings { hours_on: true, ..Default::default() };
        // 28 December 2026 is a Monday.
        assert!(s.off_hours(at(2026, 12, 28, 8, 59)));
        assert!(!s.off_hours(at(2026, 12, 28, 9, 0)));
        assert!(!s.off_hours(at(2026, 12, 28, 17, 59)));
        assert!(s.off_hours(at(2026, 12, 28, 18, 1)));
        assert!(s.off_hours(at(2027, 1, 2, 12, 0)));
        assert!(!Settings::default().off_hours(at(2027, 1, 2, 12, 0)), "off at the start");
    }

    #[test] // REQ-027
    fn a_night_shift_runs_past_midnight_and_past_the_end_of_the_week() {
        let mut hours = [None; 7];
        hours[6] = Some((22 * 60, 6 * 60));
        assert!(!within(&hours, 6, 21 * 60 + 59));
        assert!(within(&hours, 6, 23 * 60));
        assert!(within(&hours, 0, 5 * 60 + 59));
        assert!(!within(&hours, 0, 6 * 60));
        assert!(!within(&hours, 6, 5 * 60), "Saturday night was free");
        hours[2] = Some((0, 0));
        assert!((0..1440).all(|m| within(&hours, 2, m)), "the same time twice is the whole day");
        assert!(!within(&hours, 3, 0));
    }

    #[test] // REQ-017
    fn a_pause_ends_by_itself() {
        let start = at(2026, 12, 28, 10, 0);
        let s = Settings { paused_until: Some((start + Duration::hours(1)).timestamp_millis()), ..Default::default() };
        assert!(s.paused(start + Duration::minutes(59)));
        assert!(!s.paused(start + Duration::hours(2)));
        assert_eq!(tomorrow(at(2026, 12, 28, 15, 20)), at(2026, 12, 29, 4, 0));
        assert_eq!(tomorrow(at(2026, 12, 29, 1, 10)), at(2026, 12, 30, 4, 0));
        assert_eq!(tomorrow(at(2026, 12, 28, 23, 59)), at(2026, 12, 29, 4, 0));
    }

    #[test] // REQ-025
    fn settings_survive_and_a_damaged_file_does_no_harm() {
        let dir = std::env::temp_dir().join(format!("glance-test-{}", std::process::id()));
        let file = dir.join("settings.json");
        let s = Settings { every_min: 25, shortcut: Some("Ctrl+Alt+R".into()), ..Default::default() };
        save(&file, &s).unwrap();
        assert_eq!(load::<Settings>(&file), s);
        fs::write(&file, r#"{"every_min": 30, "from_a_newer_version": 1}"#).unwrap();
        assert_eq!(load::<Settings>(&file), Settings { every_min: 30, ..Default::default() });
        fs::write(&file, r#"{"every_min": 3"#).unwrap();
        assert_eq!(load::<Settings>(&file), Settings::default());
        assert!(dir.join("settings.damaged").exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test] // REQ-008, REQ-028
    fn numbers_stay_within_their_limits() {
        let s = Settings { every_min: 1, length_s: 900, strength: 0, colour: 99, long_every_min: 5, long_length_min: 90, blink_speed: 7, ..Default::default() }.tidy();
        assert_eq!((s.every_min, s.length_s, s.strength, s.colour), (10, 60, 10, 4));
        assert_eq!((s.long_every_min, s.long_length_min, s.blink_speed), (30, 20, 2));
    }
}
