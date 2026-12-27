//! Statistics: a few numbers per day, no app and no website. They stay on the computer.

use chrono::{Days, NaiveDate};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::engine::{Event, Tick};

/// Seconds for the two times.
#[derive(Clone, Copy, Default, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct Day {
    pub taken: u32,
    pub skipped: u32,
    pub missed: u32,
    pub screen: f64,
    pub longest: f64,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Stats(BTreeMap<NaiveDate, Day>);

const KEEP: Days = Days::new(365);

impl Stats {
    /// True if something changed.
    pub fn add(&mut self, today: NaiveDate, t: &Tick, by_act: Option<Event>) -> bool {
        let event = t.event.or(by_act);
        if event.is_none() && t.screen == 0.0 {
            return false;
        }
        if !self.0.contains_key(&today) {
            let oldest = today - KEEP;
            self.0.retain(|day, _| *day >= oldest);
        }
        let day = self.0.entry(today).or_default();
        match event {
            Some(Event::Taken) => day.taken += 1,
            Some(Event::Skipped) => day.skipped += 1,
            Some(Event::Missed) => day.missed += 1,
            None => {}
        }
        day.screen = (day.screen + t.screen).max(0.0);
        day.longest = day.longest.max(t.stretch);
        true
    }

    /// Today first. None for a day on which nothing was counted.
    pub fn week(&self, today: NaiveDate) -> Vec<(NaiveDate, Option<Day>)> {
        (0..7).map(|n| today - Days::new(n)).map(|d| (d, self.0.get(&d).copied())).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(n: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, n).unwrap()
    }

    #[test] // REQ-035
    fn a_week_shows_what_was_counted() {
        let mut s = Stats::default();
        for n in 1..=8 {
            for (event, times) in [(Event::Taken, n), (Event::Skipped, 2), (Event::Missed, 1)] {
                for _ in 0..times {
                    s.add(day(n), &Tick { event: Some(event), screen: 600.0, stretch: 100.0 * n as f64 }, None);
                }
            }
        }
        let week = s.week(day(8));
        assert_eq!(week.len(), 7);
        assert_eq!(week[0], (day(8), Some(Day { taken: 8, skipped: 2, missed: 1, screen: 6600.0, longest: 800.0 })));
        assert_eq!(week[6].0, day(2));
        assert_eq!(s.week(day(12))[0].1, None);
    }

    #[test] // P11
    fn a_year_is_kept_and_no_more() {
        let mut s = Stats::default();
        let t = Tick { screen: 1.0, ..Default::default() };
        let start = NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();
        for n in 0..500 {
            s.add(start + Days::new(n), &t, None);
        }
        assert_eq!(s.0.len(), 366);
    }

    #[test] // REQ-037
    fn the_file_holds_dates_and_numbers_only() {
        let mut s = Stats::default();
        s.add(day(1), &Tick { event: Some(Event::Taken), screen: 60.0, stretch: 60.0 }, None);
        assert_eq!(
            serde_json::to_string(&s).unwrap(),
            r#"{"2026-12-01":{"taken":1,"skipped":0,"missed":0,"screen":60.0,"longest":60.0}}"#
        );
    }

    #[test]
    fn time_taken_back_never_goes_below_zero() {
        let mut s = Stats::default();
        s.add(day(1), &Tick { screen: 60.0, ..Default::default() }, None);
        s.add(day(1), &Tick { screen: -120.0, ..Default::default() }, None);
        assert_eq!(s.week(day(1))[0].1.unwrap().screen, 0.0);
    }
}
