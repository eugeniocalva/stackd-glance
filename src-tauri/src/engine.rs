//! The timing rules: the table "How a reminder works" in docs/prd.md, section 06.
//! No clock and no computer in here. Time and signals come in, so a whole day can be tested in a moment.

/// Seconds without typing or mouse after which nobody is there.
pub const AWAY: f64 = 120.0;
/// Seconds after which a reminder nobody follows leaves.
pub const GIVE_UP: f64 = 300.0;
/// Seconds a break still waits after a call has ended.
pub const AFTER_CALL: f64 = 60.0;
/// "In 5 minutes" on the card of the longer break.
pub const LATER: f64 = 300.0;
/// Seconds of work after which the count starts again.
const WORKED: f64 = 5.0;
/// Hands count as off after this many seconds.
const HANDS_OFF: f64 = 1.0;
/// The app looks at least once a second. A longer silence means the computer was asleep.
const ASLEEP: f64 = 30.0;
/// An eye break this close to a longer one gives way to it.
const TOGETHER: f64 = 120.0;
const DONE: f64 = 1.5;

/// What is going on at the computer.
#[derive(Clone, Copy, Default, Debug)]
pub struct Signals {
    /// Seconds since the last key or mouse movement.
    pub idle: f64,
    pub locked: bool,
    pub call: bool,
    /// A presentation or a game.
    pub show: bool,
    /// A video plays, in whatever size.
    pub video: bool,
    /// A video fills the screen.
    pub film: bool,
}

impl Signals {
    fn busy(&self) -> bool {
        self.call || self.show
    }
}

/// All in seconds.
#[derive(Clone, Copy, Debug)]
pub struct Rules {
    pub every: f64,
    pub length: f64,
    /// (every, length) of the longer break, if it is on.
    pub long: Option<(f64, f64)>,
    /// Paused, or outside working hours.
    pub quiet: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Counting,
    /// A break is due, but a call or a presentation is on, or ended less than a minute ago.
    Waiting,
    Eye { left: f64, by_hand: bool },
    Film { left: f64 },
    /// The card asks whether to take the longer break.
    Offer,
    Long { left: f64 },
    Done,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    Rest,
    Skip,
    StartLong,
    Later,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Event {
    Taken,
    Skipped,
    Missed,
}

/// What one tick adds to the statistics.
#[derive(Default, Debug)]
pub struct Tick {
    pub event: Option<Event>,
    /// Screen time. Negative when it turns out that nobody was there.
    pub screen: f64,
    /// The stretch without a rest so far.
    pub stretch: f64,
}

pub struct Engine {
    pub phase: Phase,
    pub away: bool,
    /// Hands are on the keyboard or the mouse during a break.
    pub working: bool,
    last: Option<f64>,
    screen: f64,
    long: f64,
    stretch: f64,
    /// Seconds in this phase, of uninterrupted work, since the call ended, and of absence.
    age: f64,
    work: f64,
    clear: f64,
    absent: f64,
}

impl Engine {
    pub fn new() -> Self {
        Engine {
            phase: Phase::Counting, away: false, working: false, last: None, screen: 0.0, long: 0.0,
            stretch: 0.0, age: 0.0, work: 0.0, clear: 0.0, absent: 0.0,
        }
    }

    /// Glow or card is on.
    pub fn showing(&self) -> bool {
        !matches!(self.phase, Phase::Counting | Phase::Waiting)
    }

    pub fn next_eye(&self, r: &Rules) -> f64 {
        (r.every - self.screen).max(0.0)
    }

    pub fn next_long(&self, r: &Rules) -> Option<f64> {
        r.long.map(|(every, _)| (every - self.long).max(0.0))
    }

    fn enter(&mut self, phase: Phase) {
        self.phase = phase;
        self.age = 0.0;
        self.work = 0.0;
        self.clear = 0.0;
    }

    /// Ends a break. A longer one starts both clocks again.
    fn end(&mut self, event: Event) -> Option<Event> {
        if matches!(self.phase, Phase::Offer | Phase::Long { .. }) {
            self.long = 0.0;
        }
        self.screen = 0.0;
        if event == Event::Taken {
            self.stretch = 0.0;
        }
        self.enter(if event == Event::Taken { Phase::Done } else { Phase::Counting });
        Some(event)
    }

    pub fn act(&mut self, act: Act, r: &Rules) -> Option<Event> {
        match (act, self.phase) {
            (Act::Rest, Phase::Counting | Phase::Waiting | Phase::Film { .. } | Phase::Done) => {
                self.enter(Phase::Eye { left: r.length, by_hand: true });
                None
            }
            (Act::Skip, Phase::Eye { .. } | Phase::Offer | Phase::Long { .. }) => self.end(Event::Skipped),
            (Act::Skip, Phase::Film { .. }) => {
                self.screen = 0.0;
                self.enter(Phase::Counting);
                None
            }
            (Act::StartLong, Phase::Offer) => {
                self.enter(Phase::Long { left: r.long.map_or(0.0, |l| l.1) });
                None
            }
            (Act::Later, Phase::Offer) => {
                self.screen = 0.0;
                self.long = r.long.map_or(0.0, |l| l.0 - LATER);
                self.enter(Phase::Counting);
                None
            }
            _ => None,
        }
    }

    /// `now` is a clock that never jumps and keeps running while the computer sleeps.
    pub fn tick(&mut self, now: f64, s: &Signals, r: &Rules) -> Tick {
        let dt = (now - self.last.unwrap_or(now)).max(0.0);
        self.last = Some(now);
        self.age += dt;
        let mut out = Tick::default();

        let asleep = dt > ASLEEP;
        let nobody = s.idle >= AWAY && !s.video && !s.call;
        let away = asleep || s.locked || nobody;
        if away {
            if !self.away && !asleep && !s.locked {
                // The last minutes looked like screen time, but nobody was there.
                let back = s.idle.min(self.screen);
                out.screen = -back;
                self.long = (self.long - back).max(0.0);
            }
            self.absent = if nobody { s.idle.max(self.absent + dt) } else { self.absent + dt };
        } else {
            self.absent = 0.0;
        }
        self.away = away;

        // A break that has started goes on when the person leaves. That is what it is for.
        match self.phase {
            Phase::Long { left } => {
                if s.busy() {
                    self.enter(Phase::Waiting);
                } else if left - dt <= 0.0 {
                    out.event = self.end(Event::Taken);
                } else {
                    self.phase = Phase::Long { left: left - dt };
                }
                return out;
            }
            Phase::Eye { .. } if away => {
                out.event = self.end(Event::Taken);
                return out;
            }
            Phase::Done => {
                if self.age >= DONE {
                    self.enter(Phase::Counting);
                }
                return out;
            }
            _ => {}
        }

        if away {
            self.screen = 0.0;
            self.stretch = 0.0;
            if r.long.is_some_and(|(_, length)| self.absent >= length) {
                self.long = 0.0;
            }
            if self.phase != Phase::Counting {
                self.enter(Phase::Counting);
            }
            return out;
        }

        let by_hand = matches!(self.phase, Phase::Eye { by_hand: true, .. });
        if r.quiet && !by_hand {
            self.screen = 0.0;
            if self.phase != Phase::Counting {
                self.enter(Phase::Counting);
            }
            return out;
        }
        if s.busy() && self.showing() && !by_hand {
            self.enter(Phase::Waiting);
        }

        self.working = s.idle < HANDS_OFF;
        let resting = matches!(self.phase, Phase::Eye { .. }) && !self.working;
        if !resting && !r.quiet {
            self.screen += dt;
            self.long += dt;
            self.stretch += dt;
            out.screen += dt;
        }

        match self.phase {
            Phase::Counting => {
                let long_due = !s.film && self.next_long(r) == Some(0.0);
                if self.screen >= r.every || long_due {
                    if s.busy() { self.enter(Phase::Waiting) } else { self.show(s, r) }
                }
            }
            Phase::Waiting => {
                self.clear = if s.busy() { 0.0 } else { self.clear + dt };
                if self.clear >= AFTER_CALL {
                    self.show(s, r);
                }
            }
            Phase::Eye { mut left, by_hand } => {
                if self.working {
                    self.work += dt;
                    if self.work >= WORKED {
                        left = r.length;
                    }
                } else {
                    self.work = 0.0;
                    left -= dt;
                }
                self.phase = Phase::Eye { left, by_hand };
                if left <= 0.0 {
                    out.event = self.end(Event::Taken);
                } else if self.age >= GIVE_UP {
                    out.event = self.end(Event::Missed);
                } else if s.film && !by_hand {
                    self.enter(Phase::Film { left: r.length });
                }
            }
            Phase::Film { left } => {
                self.phase = Phase::Film { left: left - dt };
                if left - dt <= 0.0 {
                    // Nobody knows whether the eyes rested, so it does not count as taken.
                    self.screen = 0.0;
                    self.enter(Phase::Counting);
                }
            }
            Phase::Offer if self.age >= GIVE_UP => out.event = self.end(Event::Missed),
            _ => {}
        }
        out.stretch = (self.stretch - s.idle).max(0.0);
        out
    }

    fn show(&mut self, s: &Signals, r: &Rules) {
        let long = !s.film && self.next_long(r).is_some_and(|left| left <= TOGETHER);
        self.enter(if long {
            Phase::Offer
        } else if s.film {
            Phase::Film { left: r.length }
        } else {
            Phase::Eye { left: r.length, by_hand: false }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: f64 = 60.0;
    const RULES: Rules = Rules { every: 20.0 * MIN, length: 20.0, long: None, quiet: false };
    const LONG: Rules = Rules { long: Some((60.0 * MIN, 5.0 * MIN)), ..RULES };

    /// A person at a computer. They work, and rest when a break shows, unless told otherwise.
    struct Day {
        engine: Engine,
        rules: Rules,
        now: f64,
        idle: f64,
        signals: Signals,
        obeys: bool,
        events: Vec<(f64, Event)>,
        shown: Vec<(f64, Phase)>,
        screen: f64,
        longest: f64,
    }

    impl Day {
        fn new(rules: Rules) -> Self {
            let mut engine = Engine::new();
            engine.tick(0.0, &Signals::default(), &rules);
            Day {
                engine, rules, now: 0.0, idle: 0.0, signals: Signals::default(), obeys: true,
                events: vec![], shown: vec![], screen: 0.0, longest: 0.0,
            }
        }

        fn step(&mut self, dt: f64, hands_on: bool) {
            self.now += dt;
            self.idle = if hands_on { 0.0 } else { self.idle + dt };
            let before = self.engine.phase;
            let signals = Signals { idle: self.idle, ..self.signals };
            let t = self.engine.tick(self.now, &signals, &self.rules);
            self.screen += t.screen;
            self.longest = self.longest.max(t.stretch);
            self.events.extend(t.event.map(|e| (self.now, e)));
            let after = self.engine.phase;
            if std::mem::discriminant(&before) != std::mem::discriminant(&after) && self.engine.showing() {
                self.shown.push((self.now, after));
            }
        }

        fn run(&mut self, seconds: f64) {
            let end = self.now + seconds;
            while self.now < end - 1e-6 {
                let resting = self.obeys && matches!(self.engine.phase, Phase::Eye { .. });
                self.step(if self.engine.showing() { 0.25 } else { 1.0 }, !resting);
            }
        }

        fn leave(&mut self, seconds: f64) {
            let end = self.now + seconds;
            while self.now < end - 1e-6 {
                self.step(1.0, false);
            }
        }

        fn until_shown(&mut self) {
            while !self.engine.showing() {
                self.step(1.0, true);
            }
        }

        fn count(&self, event: Event) -> usize {
            self.events.iter().filter(|e| e.1 == event).count()
        }

        fn eye_breaks(&self) -> Vec<f64> {
            self.shown.iter().filter(|s| matches!(s.1, Phase::Eye { .. })).map(|s| s.0).collect()
        }

        fn left(&self) -> f64 {
            match self.engine.phase {
                Phase::Eye { left, .. } => left,
                other => panic!("no eye break but {other:?}"),
            }
        }
    }

    #[test] // REQ-001, NFR-003
    fn eight_hours_give_a_break_every_twenty_minutes() {
        let mut d = Day::new(RULES);
        d.run(8.0 * 60.0 * MIN);
        let at = d.eye_breaks();
        assert_eq!(at.len(), 23);
        for pair in at.windows(2) {
            let between = pair[1] - pair[0];
            assert!((20.0 * MIN..20.0 * MIN + 30.0).contains(&between), "{between}");
        }
        assert_eq!(d.count(Event::Taken), 23);
        assert!((d.longest - 20.0 * MIN).abs() < 5.0, "{}", d.longest);
    }

    #[test] // REQ-004
    fn work_stops_the_count_and_six_seconds_of_it_start_again() {
        let mut d = Day::new(RULES);
        d.until_shown();
        while d.left() > 12.0 {
            d.step(0.25, false);
        }
        let before = d.left();
        d.step(0.25, true);
        assert_eq!(d.left(), before);
        assert!(d.engine.working);
        for _ in 0..12 {
            d.step(0.25, true);
        }
        assert_eq!(d.left(), before, "three seconds only stop it");
        for _ in 0..12 {
            d.step(0.25, true);
        }
        assert_eq!(d.left(), 20.0);
    }

    #[test] // REQ-006
    fn a_reminder_nobody_follows_leaves_after_five_minutes() {
        let mut d = Day::new(RULES);
        d.obeys = false;
        d.run(26.0 * MIN);
        assert_eq!(d.count(Event::Missed), 1);
        assert!(!d.engine.showing());
        assert!((d.events[0].0 - 25.0 * MIN).abs() < 3.0);
    }

    #[test] // REQ-007
    fn a_break_by_hand_starts_at_once_even_when_paused_or_in_a_call() {
        let mut d = Day::new(Rules { quiet: true, ..RULES });
        d.signals.call = true;
        d.engine.act(Act::Rest, &d.rules);
        for _ in 0..100 {
            d.step(0.25, false);
        }
        assert_eq!(d.count(Event::Taken), 1);
        d.engine.act(Act::Rest, &d.rules);
        assert_eq!(d.engine.act(Act::Skip, &d.rules), Some(Event::Skipped));
        assert!(!d.engine.showing());
    }

    #[test] // REQ-008
    fn new_times_take_effect_at_once() {
        let mut d = Day::new(RULES);
        d.run(12.0 * MIN);
        d.rules = Rules { every: 10.0 * MIN, length: 30.0, ..RULES };
        d.step(1.0, true);
        assert_eq!(d.left(), 30.0);
    }

    #[test] // REQ-011, REQ-014
    fn a_two_hour_call_gives_one_break_one_minute_after_it() {
        let mut d = Day::new(LONG);
        d.run(10.0 * MIN);
        d.signals.call = true;
        d.run(120.0 * MIN);
        assert!(d.shown.is_empty());
        assert_eq!(d.engine.phase, Phase::Waiting);
        d.signals.call = false;
        let ended = d.now;
        d.run(3.0 * MIN);
        assert_eq!(d.shown.len(), 1);
        assert!((d.shown[0].0 - ended - 60.0).abs() <= 2.0);
    }

    #[test] // REQ-011
    fn listening_in_a_call_without_touching_anything_is_not_away() {
        let mut d = Day::new(RULES);
        d.signals.call = true;
        d.leave(30.0 * MIN);
        assert_eq!(d.engine.phase, Phase::Waiting);
    }

    #[test] // REQ-013
    fn a_call_ends_a_break_that_shows() {
        for start_long in [false, true] {
            let mut d = Day::new(if start_long { LONG } else { RULES });
            d.until_shown();
            if start_long {
                d.engine.long = 60.0 * MIN;
                d.engine.enter(Phase::Offer);
                d.engine.act(Act::StartLong, &d.rules);
            }
            d.step(0.25, false);
            assert!(d.engine.showing());
            d.signals.call = true;
            d.step(0.25, false);
            assert_eq!(d.engine.phase, Phase::Waiting);
        }
    }

    #[test] // REQ-015
    fn a_film_gets_the_glow_without_card_and_nothing_is_counted_as_taken() {
        let mut d = Day::new(LONG);
        (d.signals.film, d.signals.video) = (true, true);
        d.leave(100.0 * MIN);
        assert_eq!(d.shown.len(), 4);
        assert!(d.shown.iter().all(|s| matches!(s.1, Phase::Film { .. })));
        assert!(d.events.is_empty());
        (d.signals.film, d.signals.video) = (false, false);
        d.step(1.0, true);
        assert_eq!(d.engine.phase, Phase::Offer, "the longer break waited for the end of the film");
    }

    #[test] // REQ-016
    fn time_away_counts_as_a_rest() {
        let mut locked = Day::new(RULES);
        locked.run(15.0 * MIN);
        locked.signals.locked = true;
        locked.leave(MIN);
        locked.signals.locked = false;
        locked.run(19.0 * MIN);
        assert!(locked.shown.is_empty());
        locked.run(2.0 * MIN);
        assert_eq!(locked.eye_breaks().len(), 1);

        let mut slept = Day::new(RULES);
        slept.run(15.0 * MIN);
        slept.step(60.0 * MIN, true);
        slept.run(19.0 * MIN);
        assert!(slept.shown.is_empty());

        let mut left = Day::new(RULES);
        left.run(15.0 * MIN);
        left.leave(3.0 * MIN);
        assert!(left.engine.away);
        assert!((left.screen - 15.0 * MIN).abs() < 2.0, "the two minutes are taken back: {}", left.screen);
        left.run(19.0 * MIN);
        assert!(left.shown.is_empty());
    }

    #[test] // REQ-017, REQ-026
    fn nothing_appears_and_nothing_counts_while_quiet() {
        let mut d = Day::new(Rules { quiet: true, ..LONG });
        d.run(180.0 * MIN);
        assert!(d.shown.is_empty());
        assert_eq!(d.screen, 0.0);
        d.rules.quiet = false;
        d.run(19.0 * MIN);
        assert!(d.shown.is_empty());
        d.until_shown();
        d.rules.quiet = true;
        d.step(0.25, true);
        assert!(!d.engine.showing(), "a pause ends a break that shows");
    }

    #[test] // REQ-028, REQ-030
    fn minute_sixty_offers_only_the_longer_break() {
        let mut d = Day::new(LONG);
        d.run(62.0 * MIN);
        let kinds: Vec<_> = d.shown.iter().map(|s| std::mem::discriminant(&s.1)).collect();
        let eye = std::mem::discriminant(&Phase::Eye { left: 0.0, by_hand: false });
        assert_eq!(kinds, [eye, std::mem::discriminant(&Phase::Done), eye, std::mem::discriminant(&Phase::Done), std::mem::discriminant(&Phase::Offer)]);
        assert!((d.shown[4].0 - 60.0 * MIN).abs() < MIN);
    }

    #[test] // REQ-029
    fn the_longer_break_does_what_its_buttons_say() {
        let mut d = Day::new(LONG);
        while d.engine.phase != Phase::Offer {
            d.run(1.0);
        }
        d.run(MIN);
        assert_eq!(d.engine.phase, Phase::Offer, "it never starts by itself");
        d.engine.act(Act::Later, &d.rules);
        let asked = d.now;
        while d.engine.phase != Phase::Offer {
            d.run(1.0);
        }
        assert!((d.now - asked - 5.0 * MIN).abs() <= 2.0);
        d.engine.act(Act::StartLong, &d.rules);
        d.run(5.0 * MIN - 2.0);
        assert!(matches!(d.engine.phase, Phase::Long { .. }));
        d.run(3.0);
        assert_eq!(d.events.last().unwrap().1, Event::Taken);
        assert!(d.engine.next_long(&d.rules).unwrap() > 59.0 * MIN);

        let mut skipped = Day::new(LONG);
        while skipped.engine.phase != Phase::Offer {
            skipped.run(1.0);
        }
        assert_eq!(skipped.engine.act(Act::Skip, &skipped.rules), Some(Event::Skipped));
        skipped.run(19.0 * MIN);
        assert!(!skipped.engine.showing());
    }

    #[test] // REQ-031
    fn lunch_counts_as_a_longer_break() {
        let mut d = Day::new(LONG);
        d.run(55.0 * MIN);
        d.leave(30.0 * MIN);
        let back = d.now;
        d.run(35.0 * MIN);
        assert!(d.shown.iter().all(|s| s.0 < back || !matches!(s.1, Phase::Offer)));

        let mut short = Day::new(LONG);
        short.run(55.0 * MIN);
        short.leave(3.0 * MIN);
        short.run(10.0 * MIN);
        assert_eq!(short.engine.phase, Phase::Offer, "three minutes are not five");
    }

    #[test]
    fn locking_the_screen_during_a_longer_break_does_not_end_it() {
        let mut d = Day::new(LONG);
        d.engine.enter(Phase::Offer);
        d.engine.act(Act::StartLong, &d.rules);
        d.signals.locked = true;
        d.leave(4.0 * MIN);
        assert!(matches!(d.engine.phase, Phase::Long { .. }));
        d.leave(MIN + 1.0);
        assert_eq!(d.count(Event::Taken), 1);
    }
}
