# Stack'd Glance: product requirements

Status: **approved** on 25 December 2026. The first version of the real app, phases 1 and 2, was built on 27 and
28 December 2026. The owner has been trying it since 28 December. Section 10 lists what was found out, and what is still open.
The look is in [glance-look.html](glance-look.html), light and dark.

Stack'd Glance is a small app for Mac and Windows that reminds you to rest your eyes. After every
20 minutes at the screen, a soft glow appears around the edges and a small card counts 20 seconds
while you look into the distance. Then it is gone. There is no account, and nothing leaves the computer.

**The idea that ties it together: it knows when to be quiet.** Most reminders get switched off because
they appear in the middle of a call. Glance waits for the call to end, counts a coffee break as a
break, and only counts the 20 seconds while your hands are off the keyboard.

## 01. Problem statement

### The core problem

People who work at a screen forget to look away. About 63% of the people studied have digital eye strain:
tired, burning or dry eyes, headaches, blurred vision [1][2]. The usual advice is the 20-20-20 rule: every
20 minutes, look at something 20 feet (6 metres) away for 20 seconds [2]. Nobody keeps that up by hand.
In a survey, 34% followed the rule at least now and then [3].

### Does the rule work? What we can honestly say

I read the studies, because it decides what we may promise.

| Study | People | Result |
|---|---|---|
| Valencia and Aston, 2023 [4] | 29 with symptoms, two weeks with reminders on their own laptops | Fewer symptoms. The gain was gone one week after the reminders stopped |
| New York, 2023 [5] | 30, one 40-minute reading task | 20-second breaks made no difference |
| Granada and New York, 2025 [6] | 24, one 40-minute reading task | Less burning and strain with a break every 10 minutes or at moments people chose. The single break at 20 minutes did not stand out |
| India, 2026 [7] | 100, 40 minutes of gaming | Focusing held up better in the group that followed the rule |

**What follows for Glance:**

- The rule is widely recommended, and the evidence is small and mixed. We say "reminds you to rest your
  eyes". We never say "prevents short-sightedness" or "proven".
- The benefit lasts as long as the reminders do. So the app has to be one that people keep switched on.
- Breaks at a moment people choose did well. So Glance waits for a good moment, and the rhythm can be changed.

### Why now

- The best-known app of this kind, LookAway, runs on the Mac only. Its Windows version is announced as
  "coming soon" [8].
- EU law says work at a screen has to be interrupted by breaks or other activities [9].

## 02. Goals and non-goals

**Goals.** People can:

- install it, press one button and never have to think about it again,
- rest their eyes regularly without losing their place, their typing or their patience,
- trust that it never appears in the middle of a call or a presentation,
- use the eye reminder free for ever, complete and without ads,
- get longer breaks, blink reminders, working hours and statistics with Pro.

**Not goals.** Glance does not diagnose or treat anything, does not watch you with the camera, does not
measure your work for an employer, and is not a time tracker or a to-do list.

## 03. Decisions (owner, 25 December 2026)

| # | Decision |
|---|---|
| D1 | For us first: about two weeks on your Windows PC and your Mac. Then the stores. The plan covers both |
| D2 | The reminder is a soft glow at the screen edges plus a small card with the seconds left and a Skip button |
| D3 | The 20 seconds only count while you do not type or move the mouse. No camera |
| D4 | Calls, presentations and full-screen games: Glance waits. Films: the glow still comes, only fainter |
| D5 | Version 1 also has working hours, longer breaks, blink reminders and simple statistics |
| D6 | The eye reminder is free for ever. All other features are Pro, for €4.99 a month or a cheaper year |
| D7 | Each store on its own. A subscription from Apple counts on Macs, one from Microsoft on Windows PCs. No accounts, no server |
| D8 | Mac App Store and Microsoft Store. No download from our website |
| D9 | The name is Stack'd Glance, in the design of the Stack'd family. Its colour is evening indigo with apricot |
| D10 | English first, with all texts kept separate so languages can follow |

## 04. What we take from other apps

| App | What it does well | What Stack'd Glance does |
|---|---|---|
| **Faraway** (Kickstarter, from the text and pictures you pasted) | A calm glow instead of a covered screen. One click to start | A glow too, drawn our own way, plus a card that says what it means. The glow waits until your hands are off |
| **LookAway** (Mac, $19 once) [8][10] | Knows calls, videos and games. Counts time away as a break. Long breaks, blink cues, statistics | The same good timing, on Windows as well, without covering the screen |
| **Stretchly** (free, open source) | Works on every system, many settings | Few settings with good values. Two of its most wanted open requests are "pause while camera or microphone is in use" and reminders over full-screen apps [11]. Both are requirements for Glance |
| **FarSight** (free, open source, new in December 2026) [12] | Pauses in calls, Windows and Mac, built with the same tools we plan to use | Shows that our approach works. It is also a free rival |

**What Glance does not copy from Faraway:** its name, texts, pictures, plum colour, sun-and-hills drawing
and panel layout. An idea like "a glow every 20 minutes" can be used by anyone, their work cannot. This is
my understanding, not legal advice.

**Two things on the Kickstarter page we do not repeat.** The "21% higher odds" of short-sightedness comes
from a real review, but the people in it were 9 years old on average, and it shows a connection, not a
cause [13]. And the page says the glow fades "once your eyes have rested", which an app without a camera
cannot know. We say what we measure: hands off for 20 seconds.

## 05. The app at a glance

| Part | What it is for |
|---|---|
| **The reminder** | Glow and card, on top of whatever you are doing. This is the app. Everything else is out of the way |
| **The panel** | Opens from the eye symbol in the Mac menu bar or beside the Windows clock. Shows when the next break comes. "Rest now", "Pause", settings |
| **Settings** | One window with four sections: Eye breaks, Extras, Statistics, About |
| **First start** | Three short steps, shown once |

There is no main window and nothing in the Dock or the taskbar while it runs.

## 06. Requirements

The last column is the phase in section 15. **(Pro)** marks what belongs to the subscription. Until phase 4,
everything is unlocked for you.

### How a reminder works

This table is the heart of the app. The requirements below refer to it.

| Moment | What happens |
|---|---|
| **Counting** | Screen time adds up while the computer is in use. After 20 minutes a break is due |
| **Away** | Screen locked or computer asleep: away at once. No typing or mouse for 2 minutes: away too, unless a video plays or a call is on. An absence like that counts as a rest, and the 20 minutes start again |
| **Due, but busy** | In a call, a presentation or a full-screen game, the break waits. It comes one minute after that ends |
| **Glow on** | The glow fades in over 2 seconds on every screen. The card appears on the screen with the mouse pointer |
| **Resting** | While you do not touch anything, 20 counts down to 0. The glow gets fainter as it does, so you notice the end from the corner of your eye |
| **Still working** | Typing or moving the mouse stops the count. After 5 seconds of work it goes back to 20 |
| **Done** | The glow is gone, the card says "Done" for a second, and the next 20 minutes start |
| **Skipped** | "Skip" ends it at once. The next 20 minutes start |
| **Given up** | Nobody rested for 5 minutes: glow and card leave by themselves. It counts as missed, and the next 20 minutes start |
| **Film** | A video fills the screen: a glow at half strength, without the card, for 20 seconds |

### The eye reminder (free)

*As someone who forgets the time, I get a gentle sign to look up and can carry on where I was.*

| # | Requirement | How we check it | Phase |
|---|---|---|---|
| REQ-001 | The app shall show the reminder after 20 minutes of screen time, as in the table above | A simulated day of 8 hours gives the breaks at the expected minutes | 1 |
| REQ-002 | The glow shall appear on all screens, on top of full-screen apps too | One, two and three screens with different sizes and scaling, on both systems | 0, 1 |
| REQ-003 | Clicks and typing shall go to the app underneath as if the glow were not there. The card alone takes clicks. It never takes the keyboard, so "Skip" is in the panel as well | 200 clicks at the edges and a typed page during a reminder: nothing lost | 0, 1 |
| REQ-004 | The count shall run only while there is no typing and no mouse movement | Typing at second 8 stops it. Six seconds of typing sets it back to 20 | 1 |
| REQ-005 | The card shall say what to do, show the seconds and have a Skip button | "Look far away", 20 to 0. While you work: "Take your hands off for 20 seconds" | 1 |
| REQ-006 | A reminder that nobody follows shall leave after 5 minutes | Typing without a pause for 6 minutes: the glow has gone, one missed break | 1 |
| REQ-007 | A break shall start by hand from the panel, and with a keyboard shortcut if the person sets one. During a break the same shortcut skips it | Both start the 20 seconds at once. Pressed again, the glow leaves | 1 |
| REQ-008 | The interval (10 to 60 minutes) and the length (10 to 60 seconds) shall be adjustable | 10 minutes and 30 seconds take effect without a restart | 1 |
| REQ-009 | Strength and colour of the glow shall be adjustable, with five colours and a live preview | Moving the slider shows the real glow at once | 1 |
| REQ-010 | A soft sound at the end shall be available. It is off at the start | On: one sound at zero. None when the sound is muted | 1 |

### Knowing when to be quiet (free)

*As someone in calls all day, I trust it not to embarrass me.*

| # | Requirement | How we check it | Phase |
|---|---|---|---|
| REQ-011 | A call shall hold back every reminder. A call means: another app is using the microphone or camera | Teams, Zoom, Google Meet in the browser and FaceTime, on both systems where they exist: no glow | 0, 2 |
| REQ-012 | A presentation and a full-screen game shall hold back every reminder | PowerPoint, Keynote and two games in full screen | 0, 2 |
| REQ-013 | If a call or presentation begins during a reminder, glow and card shall leave within a second | Join a call at second 5 | 2 |
| REQ-014 | A break that waited shall come one minute after the call, once, however many were missed | A two-hour call gives one reminder | 2 |
| REQ-015 | A full-screen film shall get the faint glow without the card | YouTube and a video player in full screen | 0, 2 |
| REQ-016 | Time away shall count as a rest | Lock for a minute, sleep for an hour, two minutes without touching anything: the 20 minutes start again | 1 |
| REQ-017 | Pause shall be possible for 30 minutes, 1 hour or until tomorrow. The symbol shows it, and it ends by itself | Pause for an hour, close the lid, open it two hours later: it runs again | 1 |
| REQ-018 | If one app holds the microphone for more than 4 hours, the panel shall say so and offer to ignore that app | A recording app left open all day: one note in the panel, no pop-up | 2 |
| REQ-019 | The panel shall say why nothing happens: "Waiting for your call to end", "Paused until 15:30" | Each reason in turn | 2 |

### Start and everyday use (free)

*As someone who installs it once, I never want to deal with it again.*

| # | Requirement | How we check it | Phase |
|---|---|---|---|
| REQ-020 | The first start shall show the real glow, say where the symbol is, and ask whether to start with the computer. Nothing else | Five people who have never seen it are done in under a minute | 4 |
| REQ-021 | Starting with the computer shall need a clear yes, and be changeable in the settings | Apple requires the yes [14]. Off means off after a restart | 1 |
| REQ-022 | The panel shall show the minutes to the next break, "Rest now", "Pause" and the way to the settings | Opens in under half a second. Usable with the keyboard alone | 1 |
| REQ-023 | The symbol shall be readable on light and dark bars and show three states: running, waiting or paused, resting | Compared on both systems, light and dark | 1 |
| REQ-024 | Quitting shall stop everything. Closing the settings window shall not | After quitting, no process is left | 1 |
| REQ-025 | Settings shall survive updates, restarts and a crash | Ten forced stops, nothing lost | 1 |

### Working hours (Pro)

| # | Requirement | How we check it | Phase |
|---|---|---|---|
| REQ-026 | Days and hours shall be selectable, with a different time for each day if wanted. Outside them nothing appears and nothing is counted | Monday to Friday, 9:00 to 18:00: silent at 18:01 and on Saturday | 2 |
| REQ-027 | Hours shall follow the computer's clock and time zone, also past midnight | Flight from Lisbon to Tokyo, change to summer time, a night shift from 22:00 to 06:00 | 2 |

### Longer breaks (Pro)

*As someone who sits for hours, I get up now and then.*

| # | Requirement | How we check it | Phase |
|---|---|---|---|
| REQ-028 | After 60 minutes of screen time the app shall suggest a break of 5 minutes. Both are adjustable (30 to 180 minutes, 3 to 20 minutes) | A simulated day gives the right moments | 2 |
| REQ-029 | The card shall offer "Start", "In 5 minutes" and "Skip". A longer break never starts by itself | Each button does what it says | 2 |
| REQ-030 | If a longer break and an eye break fall together, only the longer one shall appear | Minute 60 shows one card | 2 |
| REQ-031 | An absence as long as the break shall count as one | Lunch from 12:30 to 13:00: no suggestion at 13:05 | 2 |

### Blink reminders (Pro)

*As someone with dry eyes, I blink more without thinking about it.*

| # | Requirement | How we check it | Phase |
|---|---|---|---|
| REQ-032 | A small line at the lower edge of the screen shall close like an eyelid and disappear, without a sound and without taking clicks | Under one second, at most 120 px wide | 2 |
| REQ-033 | It shall be off at the start, with three speeds: 8 times a minute, 2 times a minute, every 5 minutes. It begins with 8, the speed that helped in a trial | See section 10, "Blinking" | 2 |
| REQ-034 | It shall follow the same rules for calls, presentations, games, films, pause and working hours, and stay away while a card is on screen | The runs of REQ-011 to 015 again. No line during films either | 2 |

### Statistics (Pro)

*As someone who likes to see progress, I look at my week without being judged.*

| # | Requirement | How we check it | Phase |
|---|---|---|---|
| REQ-035 | The last seven days, today included, shall show breaks taken, skipped and missed, screen time and the longest stretch without a rest | Numbers equal those of a simulated week | 2 |
| REQ-036 | There shall be no score, no streak, and no message about bad days | A look at every text | 2 |
| REQ-037 | Statistics shall stay on the computer, never name an app or website, and be deletable with one button | The file is read by hand after a week | 2 |

### Pro and the stores

| # | Requirement | How we check it | Phase |
|---|---|---|---|
| REQ-038 | Pro shall be sold as a subscription, monthly or yearly, by the store the app came from. Price, period and how to cancel shall be visible before buying | Bought, cancelled and run out in both test stores | 4 |
| REQ-039 | "Restore purchase" shall bring Pro back on another computer of the same store account | Second Mac, second Windows PC | 4 |
| REQ-040 | When Pro ends, the extras shall switch off quietly. The eye reminder, the settings and past statistics shall stay | Run out in the test store, subscribe again: everything is back as it was | 4 |
| REQ-041 | Pro shall be offered in its own place only: beside the extras in the settings. Never on the card, never as a pop-up | A look at every screen without Pro | 4 |
| REQ-042 | Without internet, Pro shall keep working for at least 14 days | Subscribe, disconnect, wait with a simulated clock | 4 |
| REQ-043 | The app shall have help, a privacy page, terms, credits and a contact address | Both stores ask for them | 4 |

## 07. Quality targets

| # | Target | How we measure it |
|---|---|---|
| NFR-001 | Hardly any work for the computer: under 0.5% of one processor core on average while nothing is shown | One hour, on both systems |
| NFR-002 | Under 50 MB of memory while nothing is shown | The same hour. Phase 0 shows whether this is realistic |
| NFR-003 | A break comes within 5 seconds of its time, also after sleep and a change of the clock | Simulated and real runs |
| NFR-004 | The glow moves smoothly: no pause over 0.1 seconds | Recorded on a 4K screen |
| NFR-005 | Nothing ever flashes. Fading takes at least 2 seconds, the end at least 1. The usual limit is three flashes a second [15], we stay far below | Brightness measured in a recording |
| NFR-006 | Text contrast at least 4.5:1, everything usable with the keyboard alone (for the card: panel or shortcut) and named for VoiceOver and Narrator, text up to 200% | Measured on every screen, light and dark |
| NFR-007 | With "reduce motion" switched on, things only fade | Both systems |
| NFR-008 | Our code contacts no address on the internet. Buying goes through the store | A test fails if a connection is opened |
| NFR-009 | macOS 14 or later on Apple and Intel processors. Windows 10 22H2 or later on Intel, AMD and ARM | A run on the oldest and newest version |
| NFR-010 | Two weeks without a crash, a restart or growing memory | Your own two weeks in phase 3 |
| NFR-011 | Download under 20 MB | The finished packages |
| NFR-012 | No text fixed inside the screens. Times and numbers follow the person's region | An automatic check, and a run with Italian settings |

## 08. Free and Pro

| | Free | Pro |
|---|---|---|
| Eye reminder with glow and card | Yes, for ever | Yes |
| Rhythm, length, strength, colours, sound | Yes | Yes |
| Waits for calls, presentations and games. Faint during films | Yes | Yes |
| Time away counts, pause, all screens, start with the computer | Yes | Yes |
| Working hours | – | Yes |
| Longer breaks | – | Yes |
| Blink reminders | – | Yes |
| Statistics | – | Yes |

**Price:** €4.99 a month or €19.99 a year, with one week free. The yearly price and the week are my
suggestions (P2 and P3).

**Two things to know before phase 4:**

1. **Apple only accepts a subscription that offers "ongoing value"** [14]. Our extras run on the computer and
   cost us nothing each month, so a reviewer may ask what people keep paying for. We need a real answer:
   improvements at regular intervals, written in the store text. If Apple refuses, the fallback is a one-time
   price for the same extras.
2. **The price is high for this kind of app.** €4.99 a month is €59.88 a year. LookAway costs $19 once [8].
   In a search of the US Mac App Store for eye break reminders, 21 of the 22 apps I found were free to
   download [16]. The year at €19.99 is what most people will compare.

Both stores keep 15%: Apple if you are in its programme for small businesses [17], Microsoft for apps that
use its payment [18].

## 09. Design

Glance keeps the skeleton of the family: Inter for text and Manrope for headings and numbers, 20 px cards with
thin lines instead of shadows, small uppercase section labels, round 44 px buttons. What it adds is the evening:

| Token | Finance | Glance, light | Glance, dark |
|---|---|---|---|
| Page | `#f4f7f9` cool grey | `#f4f4fa` | `#07070d` |
| Card | `#ffffff` | `#ffffff` | `#14141f` |
| Quiet areas | – | `#eaeaf5` | `#212131` |
| Main action, selected | `#111111` black | `#3a3a8c` indigo | `#b3b4f5` |
| Rest now | – | `#f2a365` apricot | `#f2a365` |
| Apricot as text | – | `#8a4510` | `#f5b27c` |
| Text | `#1a1e21` | `#1b1b33` | `#f1f1f8` |
| Quiet text | `#475569` | `#4b4c6b` | `#adaec6` |
| Lines | `#e2e8f0` | `#dfdfec` | `#262638` |

I measured all text colours: at least 6:1 on every background above.

- **Every colour has one job.** Indigo means "tap" or "selected". Apricot means "rest now": the glow, the
  count, a break you took. Nothing else is apricot.
- **Never colour alone.** Apricot on white is too faint to carry a meaning (2.1:1), so there is always a
  word, a number or a shape beside it.
- **The glow is the countdown.** It is strongest at the start and fades with the seconds. You look out of the
  window and still notice when it ends. This matters because nobody can read a card while looking away.
- **Glow colours:** apricot at the start, then rose, indigo, sea and leaf, so people can pick what shows up
  on their screen.
- **The card is small and still:** 320 px wide, at the bottom centre, above the taskbar or the Dock.
- **Logo:** the three white layers of the family on indigo, with a solid apricot eye, chosen by the owner on
  26 December 2026. In the menu bar and beside the clock only the eye, in one colour: solid while the time runs, an
  outline while Glance waits or is paused, closed during a break. The files are in `assets`.
- **It feels at home on both systems:** ⌘ and Ctrl, "menu bar" and "beside the clock", Mac and Windows window
  buttons where each expects them.

**The words**

| Moment | Card |
|---|---|
| Eye break | **Look far away.** Out of the window is best |
| Still working | **Take your hands off for 20 seconds** |
| Done | **Done** |
| Longer break | **Time to get up.** That was an hour at the screen |

Short, friendly, no exclamation marks, no health promises, no guilt.

## 10. How the hard parts work

### How it is built

**Tauri 2** [19]: the screens in React and TypeScript, as in Trip and Flora, and a small core in Rust that
runs all day. Three reasons:

- **Light.** It uses the browser engine the system already has. Electron, the alternative, brings its own
  Chrome, which is a lot for an app that mostly waits.
- **One code for both systems.** Only the parts below are written twice, in Swift and for Windows.
- **The browser engine only runs while a card, the panel or the settings are open.** The core counts the time.
  The glow is drawn by the system itself.

### What the app asks the computer

| Question | Windows | Mac | Permission |
|---|---|---|---|
| When was the last key or mouse movement? Never which key | `GetLastInputInfo` | `CGEventSource` | None on Windows. To be shown in phase 0 on the Mac |
| Is a microphone or camera in use? | Windows' own list of apps using them | CoreAudio and CoreMediaIO | The same |
| Is something in full screen? | `SHQueryUserNotificationState` [20] | List of windows, sizes only | The same |
| Is a video playing? Yes or no, never which one | Windows' media controls | The list of apps that keep the screen awake | To be shown in phase 0 on both |
| Is the screen locked or asleep? | Session messages | Workspace messages | None expected |

It never reads keys, window titles, websites or the picture on the screen. The one app name it ever shows is
the one holding the microphone (REQ-018), and only to you.

### Checked on this computer (25 December 2026)

| Question | Result |
|---|---|
| Can an ordinary Windows program see the time since the last input? | Yes, without a permission |
| Can it see whether something is in full screen? | It gets an answer without a permission. That was the normal state. Full screen itself comes in phase 0 |
| Can it see whether the microphone or camera is in use? | The list is readable: 24 entries for microphones, 7 for cameras, none in use at that moment. A real call comes in phase 0 |
| Is the browser engine there? | Yes, WebView2 159 |
| Can we build here? | Yes, since 26 December 2026. Rust, Microsoft's C++ tools and the Windows SDK are installed, and the test app builds in about half a minute |

### What only a test can show (phase 0)

| Question | Why I am not sure | If the answer is no |
|---|---|---|
| Does the glow show above a full-screen app on the Mac? | A report about exactly this is still open at Tauri [21] | Our own Swift window, which has more rights than Tauri's |
| Do clicks pass through the glow on today's macOS? | A search result mentions that a test version of macOS 26.3 broke this. I could not open Apple's page | Four narrow strips at the edges instead of one large window |
| Can a Mac App Store app see that a call is on, without asking for the microphone? | Store apps run in a sandbox. LookAway does it and is in that store, so there is a way | "Pause" by hand, and a clear note about it |
| Can we tell a game from a film? | Both fill the screen | Film if a video is playing, otherwise wait |
| Is under 50 MB realistic? | Measured nowhere yet | A higher target, decided with you |
| Can the Microsoft Store take the app with its own payment? | Tauri only makes EXE and MSI files [22]. Free signing and Store payment need the MSIX format [18] | We pack the MSIX ourselves with Microsoft's tool. If that fails: an EXE with a paid certificate and another payment service |

### Answers so far (26 December 2026)

Two small test apps, in the folder `probe`, were built and run on GitHub's computers: macOS 26.7 and Windows
Server. The Windows one also ran on the owner's Windows 11 PC. The Mac answers marked 28 December come from the
real app on the owner's own Mac.

| Question | Windows | Mac, in Apple's sandbox |
|---|---|---|
| Glow above a full-screen app | Yes, above a full-screen window of our own, seen by the owner. A real film in full screen is open | Yes, above Safari in full screen (28 December) |
| Clicks pass through | Yes | Yes, a click into a note arrived while it glowed (28 December) |
| Leaves the keyboard alone | Yes | Yes |
| Can be left out of recordings | Yes | No, see below |
| Microphone, camera, full screen, film, lock, last input | Each gives an answer. Full screen and last input were seen to change. A real call, film and lock are open | Each gives an answer without asking for a permission. A real call, film and lock were noticed (28 December) |
| Memory, without the browser part | 24 MB held, 6 MB of it our own | 14 MB |
| Package for the store | The MSIX packs, 93 KB. Payment can only be tried once the name is reserved at Microsoft | Not tried yet |

**Found on the way:** while our own glow shows, Windows reports that an app is in full screen. Glance must leave
that signal aside during its own glow, or it would hold back its own reminder.

### What the real app showed (27 and 28 December 2026)

Tried on the owner's Windows 11 PC, on GitHub's computers and on the owner's Mac, always inside Apple's sandbox
on the Mac.

| Question | Answer |
|---|---|
| Does a whole break work, from the reminder to "Done"? | Yes, on Windows: it asks for hands off, stops when somebody works, starts again after six seconds of work, ends, and is counted. Tried with made-up signals and seconds instead of minutes. On the Mac a break started by hand ran to "Done" |
| Does the card leave the keyboard alone? | Yes, on Windows: after a real click on "Skip", typing still lands in the other app. On the owner's Mac too |
| Work for the processor while nothing is shown | 0.042% of one core on the owner's PC, over 40 seconds. The first build needed 0.75%, because it read Windows' long list of microphone and camera apps every second. Now Windows says when that list changes. Not measured on the Mac |
| Memory while nothing is shown | 7 MB of its own on Windows, 15 to 27 MB held. 15 to 19 MB on the Mac |
| Memory while the panel is open | About 190 MB, because of the browser part. It goes back when the panel closes |
| How fast does the panel open? | 0.8 to 1 second from nothing, more than REQ-022 allows. So it is prepared as soon as the pointer rests on the eye, and then opens at once |
| Size of the downloads | 2.2 MB for Windows, 5.6 MB for the Mac |
| Does text at 200% fit? | Yes, on every screen. The week's table can then be scrolled sideways |

**Found on the way:** in the sandbox, Apple's browser part stays blank without the entry for outgoing connections,
even for pages inside the app. So the Mac app has this entry, although our code opens no connection (NFR-008).

**On the owner's Mac, 28 December 2026.** The owner went through seven steps and reports that all went as described:

1. The settings open on the first start, and a break every 10 minutes and the sound can be set there.
2. A click on "Skip" leaves the keyboard with the other app.
3. A break ends with "Done" and the soft sound.
4. Glow and card appear above Safari in full screen.
5. During a real call the panel says that it waits, and stops saying so afterwards.
6. After locking the screen the count starts again.
7. During a film in full screen only the faint glow comes, without the card.

**Still open:** on Windows a real call, a real film, the lock and the sound. On both systems two real games, a slide
show and several screens. The work for the processor on the Mac. A day of watching whether WebView2 contacts
Microsoft on its own.

### Film, game, slide show or ordinary work

Decided on 27 December 2026, when the real app was begun. Full screen alone means nothing, because many people
work that way all day. So two more questions decide: does an app keep the screen from going dark, and does a
player say that it is playing?

| The app in front | Fills the screen | Keeps it awake | A player is playing | What Glance does |
|---|---|---|---|---|
| Ordinary work | Yes or no | No | No | Reminds you as usual |
| Film | Yes | Yes | Yes | Faint glow, no card |
| Video in a small window | No | Yes | Yes | Reminds you as usual, and counts watching as screen time |
| Game | Yes | Yes | No | Waits |
| Slide show of PowerPoint or Keynote | Yes | Yes | Either | Waits |

The Mac does not say whether a player is playing. There, a game is recognised by its category in the App Store.
A game without one counts as a film and gets the faint glow. Two real games on both systems, and a real film on
Windows, still have to be tried (REQ-012 and REQ-015).

### Sharing your screen

- In a call nothing appears, so there is nothing to see.
- When you record or share without a microphone, Windows can leave the glow out of the picture [23]. On the Mac
  this no longer works reliably since macOS 15 [24]. There, "Pause" is the way.

### Blinking

**A correction.** In my question I described blink reminders as a cue "every few minutes". The one controlled trial I found
used 8 cues a minute, and its comparison group got one a minute. After two weeks the first group had fewer
dry-eye symptoms than the other, and by the end of the trial they blinked more often than before [25]. So a cue every few minutes probably does little. Glance therefore starts
with 8 a minute, very faint, and offers slower speeds for people who find that too much. Your two weeks will
show whether it is bearable.

### Longer breaks

The British safety authority recommends short breaks often, for example 5 to 10 minutes every hour rather
than 20 minutes every two hours [26]. A review of 22 samples found that short breaks help a little against
tiredness [27]. That is where 5 minutes every hour comes from.

### Privacy

- Settings and statistics are two small files on the computer. No account, no server, no analytics, no ads.
- The store knows who subscribes. We only learn "Pro: yes or no".
- On Windows the app shows its screens with Microsoft's WebView2. In a first look of ten seconds, neither the
  app nor that part opened a connection. A look over a whole day follows, so that the privacy page is right.

### Not a medical app

Glance reminds, it does not measure or treat eyes. The store text and the About page say so, and advise
seeing an optician or doctor when symptoms stay. No sentence promises an effect on short-sightedness, dry eyes
or headaches. Apple looks more closely at apps with health claims [14].

## 11. Scope

**Must have:** every requirement in section 06.

**Later, in this order:**

1. Italian, French, Spanish and Portuguese.
2. One subscription for both systems, if people ask for it. It needs a small server.
3. Showing the break on the iPhone at the same time, so that you do not pick that up instead.
4. Linking to Apple's Shortcuts and Focus modes.

**Left out on purpose:**

- **The camera.** The most accurate way, and the fastest way to lose trust.
- **A locked screen.** Glance is a reminder, not a guard.
- **Scores and streaks.** They make people feel bad about a busy day.
- **Reports for employers.** Statistics belong to the person.
- **Linux.** Nobody asked for it, and neither store covers it.

## 12. Success

| Question | We say yes when |
|---|---|
| Does it stay switched on? | After two weeks it still runs on both your computers, and you never quit it out of annoyance |
| Does it know when to be quiet? | Not one reminder during a call or presentation in those two weeks |
| Do you take the breaks? | You take at least 6 of 10. The statistics show it |
| Is it light? | You never notice it in the battery or the fan. NFR-001 and 002 are met |
| Do strangers understand it? | Four of five new people know what the glow means the first time, without help |
| Do people like it? | 4.5 stars or more after the first 50 ratings |

The app sends us nothing, so after the launch we only see what the stores tell us: downloads, subscriptions,
cancellations and ratings. I set no sales target. Three months after the launch we look at how many people
subscribe and whether the price is right.

**Version 1 is done when** every requirement passes its check, sections 07 and 12 are met except the ratings,
and both stores have approved it.

## 13. Risks

| Risk | What we do |
|---|---|
| People find the glow annoying and switch it off | Fades slowly, adjustable, waits, gives up after 5 minutes. Your two weeks come before any store |
| Apple refuses the subscription | See section 08. Regular improvements in the store text, otherwise a one-time price |
| Hardly anyone pays €4.99 a month when others are free | The yearly price. A review after three months |
| **The name.** "Glance - Prevent Eye Strain" is already in the Mac App Store for $0.99, last updated in June 2025, with the same purpose [28]. "GlanceAway" is there too | We always write "Stack'd Glance" in full, also under the icon. A trademark search before the store pages. If someone objects, only name and icon change |
| The free reminder is so good that nobody needs Pro | That is the promise of D6. Pro has to earn its price with the extras |
| An update of macOS or Windows breaks the glow | Test versions of both systems, before they come out |
| A microphone that is always on stops every reminder | REQ-018: the panel says so and offers to ignore that app |
| The glow bothers people sensitive to light | No flashing, slow fading (NFR-005), strength down to very faint |
| LookAway arrives on Windows first | We compete on calm: no covered screen, and a complete free reminder |

## 14. What I decided for you

These are my defaults. Tell me the number if you want one changed.

| # | Point | Default |
|---|---|---|
| P1 | Name and ID | "Stack'd Glance" in full everywhere, `com.stackd.glance` |
| P2 | Price of a year | €19.99 |
| P3 | Free trial of Pro | One week. Microsoft allows only a week or a month [29], so both stores get the same |
| P4 | What counts as "the eye reminder" and is free | Also rhythm, colours, strength, sound, and waiting for calls. A reminder that disturbs calls would be a bad free app |
| P5 | Working hours | Pro, because you said all other features. They could also be free, since they make the reminder itself better |
| P6 | Away | After 2 minutes without typing or mouse. The weak spot: someone who reads one page for 2 minutes without scrolling counts as away too. Only a camera could tell the difference |
| P7 | A reminder nobody follows | Leaves after 5 minutes |
| P8 | "5 more minutes" on the eye card | No, only Skip. The longer break has it |
| P9 | Speed of the blink reminders | 8 a minute, as in the trial |
| P10 | Longer breaks | 5 minutes every 60 |
| P11 | Statistics | Counted only with Pro, kept for 12 months |
| P12 | Oldest systems | macOS 14 and Windows 10 22H2 |
| P13 | Tools | Tauri 2, React, TypeScript, Rust |

## 15. Phases

Every phase ends with something you can use. The next one starts when you say so.

| Phase | What you get | Done when |
|---|---|---|
| **0. Proofs** | A test app that shows the glow and lists what it notices: calls, films, games, time away | Every question in section 10 has a yes, or its fallback is chosen |
| **1. The reminder** | The free app: glow, card, panel, settings, start with the computer. On both systems | It runs on your PC and your Mac for a day without a surprise |
| **2. Quiet, and the extras** | Calls, films and games. Working hours, longer breaks, blink reminders, statistics | All checks of phase 2 pass on both systems |
| **3. Your two weeks** | You use it, I fix what bothers you | Section 12, the first four questions |
| **4. Stores** | First start, Pro, help, privacy page, store pages | Apple and Microsoft approved it |

### What I need from you

| Phase | You |
|---|---|
| Now | Done: you approved this document on 25 December 2026 |
| 0 | A yes to install Rust and Microsoft's build tools on this PC. A yes to a GitHub repository, private or public, because the Mac version is built on GitHub's computers. About 15 minutes on your Mac, with a call and a film |
| 1 | Set up the app in your Apple account, so test builds reach your Mac through TestFlight |
| 3 | Two weeks of normal work with it, on both computers |
| 4 | A Microsoft developer account. It is free, but Microsoft wants a **company** account from anyone who sells as part of a business, freelancers included [18]. It asks for a business number (D-U-N-S) [30]. The subscription in both stores. Five people who try the first start |

I prepare each of these steps for you. Before anything goes to GitHub, Apple or Microsoft, I ask you first.

## 16. Sources

Read on 25 December 2026. For the studies I read the summaries on PubMed, not the full papers. I could not
open the Kickstarter page or Apple's developer forum, so for these I rely on the text you pasted and on
search results.

1. [Digital eye strain worldwide: review, 2026](https://pubmed.ncbi.nlm.nih.gov/43024191/)
2. [American Optometric Association: computer vision syndrome](https://www.aoa.org/healthy-eyes/eye-and-vision-conditions/computer-vision-syndrome)
3. [Who follows the 20-20-20 rule: survey, 2023](https://pubmed.ncbi.nlm.nih.gov/37203083/). 432 people
4. [Testing the 20-20-20 rule, 2023](https://pubmed.ncbi.nlm.nih.gov/35963776/). Before and after, without a comparison group
5. [20-20-20 rule: are these numbers justified?, 2023](https://pubmed.ncbi.nlm.nih.gov/36473088/)
6. [Break schedules and eye strain, 2025](https://pubmed.ncbi.nlm.nih.gov/40466853/)
7. [The rule during laptop gaming, 2026](https://pubmed.ncbi.nlm.nih.gov/42929271/)
8. [LookAway: prices](https://lookaway.com/pricing)
9. [EU directive 90/270/EEC](https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:31990L0270), article 7
10. [LookAway on the App Store](https://apps.apple.com/us/app/id6747192301)
11. [Stretchly: open requests](https://github.com/hovancik/stretchly/issues)
12. [FarSight](https://github.com/araya-code/farsight)
13. [Screen time and myopia: review, 2025](https://pubmed.ncbi.nlm.nih.gov/39982728/). 45 studies, average age 9.3 years
14. [Apple: App Review Guidelines](https://developer.apple.com/app-store/review/guidelines/), 1.4.1, 2.4.5 and 3.1.2
15. [W3C: three flashes](https://www.w3.org/WAI/WCAG22/Understanding/three-flashes-or-below-threshold.html)
16. [Apple's search service](https://itunes.apple.com/search?term=break+reminder+eye&entity=macSoftware&limit=25&country=us), "break reminder eye". Many of the free apps sell something inside
17. [Apple: Small Business Program](https://developer.apple.com/app-store/small-business-program/)
18. [Microsoft: getting started with the Store](https://learn.microsoft.com/en-us/windows/apps/publish/faq/get-started-with-the-microsoft-store)
19. [Tauri](https://v2.tauri.app/)
20. [Microsoft: full-screen and presentation states](https://learn.microsoft.com/en-us/windows/win32/api/shellapi/ne-shellapi-query_user_notification_state)
21. [Tauri: window above full-screen apps](https://github.com/tauri-apps/tauri/issues/9557)
22. [Tauri: Microsoft Store](https://v2.tauri.app/distribute/microsoft-store/)
23. [Microsoft: leaving a window out of recordings](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowdisplayaffinity)
24. [Apple forum: hidden windows still recorded](https://developer.apple.com/forums/thread/792152). Developers, not Apple. From a search result
25. [Blink software: controlled trial, 2021](https://pubmed.ncbi.nlm.nih.gov/34571605/). 46 people
26. [HSE: breaks at the screen](https://www.hse.gov.uk/msd/dse/work-routine.htm)
27. [Short breaks: review, 2022](https://pubmed.ncbi.nlm.nih.gov/36044424/)
28. [Glance - Prevent Eye Strain](https://apps.apple.com/us/app/glance-prevent-eye-strain/id6746469770)
29. [Microsoft: subscriptions](https://learn.microsoft.com/en-us/windows/uwp/monetize/enable-subscription-add-ons-for-your-app)
30. [Microsoft: company accounts](https://blogs.windows.com/windowsdeveloper/?p=57775)
