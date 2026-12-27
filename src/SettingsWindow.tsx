import { type ReactNode, useEffect, useRef, useState } from "react";
import {
  type Day, type Hello, type Hours, type Settings, Info, change, fill, forget, hello, login, ready, text, useInfo, week,
} from "./glance";

const t = text.settings;
const sections = ["eye", "extras", "stats", "about"] as const;
type Set = (part: Partial<Settings>) => void;

export function SettingsWindow() {
  const first = useInfo();
  const [info, setInfo] = useState(first);
  const [section, setSection] = useState<(typeof sections)[number]>("eye");
  const [problem, setProblem] = useState(false);
  const latest = useRef(first.settings);
  // One at a time and always the newest, however fast the slider moves.
  const sending = useRef(false);

  useEffect(() => void ready(0), []);

  const set: Set = (part) => {
    latest.current = { ...latest.current, ...part };
    setInfo((i) => ({ ...i, settings: latest.current }));
    if (!sending.current) void send();
  };
  const send = async () => {
    sending.current = true;
    let sent: Settings;
    do {
      sent = latest.current;
      try {
        const kept = await change(sent);
        setProblem(false);
        if (latest.current === sent) sent = latest.current = kept;
      } catch {
        setProblem(true);
        if (latest.current === sent) sent = latest.current = (await hello()).settings;
      }
    } while (latest.current !== sent);
    sending.current = false;
    setInfo((i) => ({ ...i, settings: latest.current }));
  };

  const Section = { eye: Eye, extras: Extras, stats: Statistics, about: About }[section];
  return (
    <Info value={{ ...info, view: first.view }}>
      <div className="split">
        <nav aria-label={t.sections}>
          {sections.map((s) => (
            <button key={s} aria-current={s === section || undefined} onClick={() => setSection(s)}>{t[s]}</button>
          ))}
        </nav>
        <main>
          <h1>{t[section]}</h1>
          <Section set={set} info={info} setInfo={setInfo} problem={problem} />
        </main>
      </div>
    </Info>
  );
}

type Props = { set: Set; info: Hello; setInfo: (f: (i: Hello) => Hello) => void; problem: boolean };

function Row({ title, sub, children }: { title: string; sub?: string; children?: ReactNode }) {
  return (
    <div className="row">
      <span>
        <b>{title}</b>
        {sub && <span className="meta">{sub}</span>}
      </span>
      {children}
    </div>
  );
}

function Switch({ name, on, set }: { name: string; on: boolean; set: (on: boolean) => void }) {
  return <button className="switch" role="switch" aria-checked={on} aria-label={name} onClick={() => set(!on)} />;
}

function Stepper(p: { name: string; value: number; min: number; max: number; step: number; unit: string; set: (n: number) => void }) {
  const go = (by: number) => p.set(Math.min(p.max, Math.max(p.min, p.value + by)));
  return (
    <div className="stepper" role="group" aria-label={p.name}>
      <button className="btn quiet" aria-label={`${p.name}: ${t.less}`} disabled={p.value <= p.min} onClick={() => go(-p.step)}>−</button>
      <output className="num">{fill(p.unit, { n: p.value })}</output>
      <button className="btn quiet" aria-label={`${p.name}: ${t.more}`} disabled={p.value >= p.max} onClick={() => go(p.step)}>+</button>
    </div>
  );
}

function Eye({ set, info, setInfo, problem }: Props) {
  const s = info.settings;
  return (
    <>
      <Row title={t.every} sub={t.everySub}>
        <Stepper name={t.every} value={s.every_min} min={10} max={60} step={5} unit={t.min} set={(every_min) => set({ every_min })} />
      </Row>
      <Row title={t.length} sub={t.lengthSub}>
        <Stepper name={t.length} value={s.length_s} min={10} max={60} step={5} unit={t.sec} set={(length_s) => set({ length_s })} />
      </Row>
      <Row title={t.strength} sub={t.strengthSub}>
        <input type="range" min={10} max={100} step={5} value={s.strength} aria-label={t.strength} onChange={(e) => set({ strength: +e.target.value })} />
      </Row>
      <Row title={t.colour}>
        <div className="dots" role="radiogroup" aria-label={t.colour}>
          {info.colours.map((c, i) => (
            <label key={c} className="dot" style={{ "--c": c } as React.CSSProperties} title={t.colours[i]}>
              <input type="radio" name="colour" aria-label={t.colours[i]} checked={s.colour === i} onChange={() => set({ colour: i })} />
              <span />
            </label>
          ))}
        </div>
      </Row>
      <Row title={t.sound}>
        <Switch name={t.sound} on={s.sound} set={(sound) => set({ sound })} />
      </Row>
      <Row title={t.login}>
        <Switch
          name={t.login}
          on={info.login}
          set={async (on) => {
            const now = await login(on);
            setInfo((i) => ({ ...i, login: now }));
          }}
        />
      </Row>
      <Shortcut keys={s.shortcut} set={(shortcut) => set({ shortcut })} problem={problem} />
    </>
  );
}

const mac = navigator.userAgent.includes("Mac");
const shown = (keys: string) =>
  keys
    .split("+")
    .map((k) => k.replace(/^(Key|Digit)/, ""))
    .map((k) => (mac ? ({ Super: "⌘", Alt: "⌥", Ctrl: "⌃", Shift: "⇧" }[k] ?? k) : k === "Super" ? "Win" : k))
    .join(mac ? " " : " + ");

function Shortcut({ keys, set, problem }: { keys: string | null; set: (keys: string | null) => void; problem: boolean }) {
  const [asking, setAsking] = useState(false);
  const press = (e: React.KeyboardEvent) => {
    if (!asking || e.key === "Tab") return;
    e.preventDefault();
    if (e.key === "Escape") return setAsking(false);
    if (!/^(Key[A-Z]|Digit\d|F\d+|Space)$/.test(e.code) || !(e.ctrlKey || e.altKey || e.metaKey)) return;
    const held = [e.ctrlKey && "Ctrl", e.altKey && "Alt", e.shiftKey && "Shift", e.metaKey && "Super"].filter(Boolean);
    set([...held, e.code].join("+"));
    setAsking(false);
  };
  const sub = problem ? t.shortcutTaken : asking ? t.shortcutHow : t.shortcutSub;
  return (
    <Row title={t.shortcut} sub={sub}>
      <span className="pair">
        {keys && !asking && <button className="btn" onClick={() => set(null)}>{t.shortcutClear}</button>}
        <button className="btn quiet" onKeyDown={press} onBlur={() => setAsking(false)} onClick={() => setAsking(true)}>
          {asking ? t.shortcutPress : keys ? shown(keys) : t.shortcutSet}
        </button>
      </span>
    </Row>
  );
}

const clock = (minutes: number) => `${String(Math.floor(minutes / 60) % 24).padStart(2, "0")}:${String(minutes % 60).padStart(2, "0")}`;
const minutes = (value: string) => +value.slice(0, 2) * 60 + +value.slice(3, 5);

function Extras({ set, info }: Props) {
  const s = info.settings;
  const day = (i: number, hours: Hours) => set({ hours: s.hours.map((h, n) => (n === i ? hours : h)) });
  return (
    <>
      <p className="note">{t.extrasTest}</p>
      <Row title={t.hours} sub={t.hoursSub}>
        <Switch name={t.hours} on={s.hours_on} set={(hours_on) => set({ hours_on })} />
      </Row>
      {s.hours_on && (
        <div className="more">
          {s.hours.map((h, i) => (
            <div className="day" key={t.days[i]}>
              <label>
                <input type="checkbox" checked={!!h} onChange={() => day(i, h ? null : [540, 1080])} />
                {t.days[i]}
              </label>
              {h ? (
                <span className="pair">
                  <input type="time" aria-label={fill(t.from, { day: t.days[i] })} value={clock(h[0])} onChange={(e) => e.target.value && day(i, [minutes(e.target.value), h[1]])} />
                  <span aria-hidden="true">–</span>
                  <input type="time" aria-label={fill(t.to, { day: t.days[i] })} value={clock(h[1])} onChange={(e) => e.target.value && day(i, [h[0], minutes(e.target.value)])} />
                </span>
              ) : (
                <span className="meta">{t.free}</span>
              )}
            </div>
          ))}
        </div>
      )}
      <Row title={t.long} sub={t.longSub}>
        <Switch name={t.long} on={s.long_on} set={(long_on) => set({ long_on })} />
      </Row>
      {s.long_on && (
        <div className="more">
          <Row title={t.longEvery}>
            <Stepper name={t.longEvery} value={s.long_every_min} min={30} max={180} step={15} unit={t.min} set={(long_every_min) => set({ long_every_min })} />
          </Row>
          <Row title={t.longLength}>
            <Stepper name={t.longLength} value={s.long_length_min} min={3} max={20} step={1} unit={t.min} set={(long_length_min) => set({ long_length_min })} />
          </Row>
        </div>
      )}
      <Row title={t.blink} sub={t.blinkSub}>
        <Switch name={t.blink} on={s.blink_on} set={(blink_on) => set({ blink_on })} />
      </Row>
      {s.blink_on && (
        <div className="more">
          <Row title={t.blinkSpeed}>
            <select aria-label={t.blinkSpeed} value={s.blink_speed} onChange={(e) => set({ blink_speed: +e.target.value })}>
              {t.blinkSpeeds.map((name, i) => <option key={name} value={i}>{name}</option>)}
            </select>
          </Row>
        </div>
      )}
      <Row title={t.statsOn} sub={t.statsSub}>
        <Switch name={t.statsOn} on={s.stats_on} set={(stats_on) => set({ stats_on })} />
      </Row>
    </>
  );
}

const span = (seconds: number) => {
  const all = Math.round(seconds / 60);
  return fill(t.hourMin, { h: Math.floor(all / 60), m: String(all % 60).padStart(2, "0") });
};

function Statistics({ info }: Props) {
  const [days, setDays] = useState<[string, Day | null][]>();
  const [sure, setSure] = useState(false);
  // Asks again whenever a break ends.
  const breaks = info.view.today?.join();
  useEffect(() => void week().then(setDays), [breaks]);
  if (!days) return null;
  const s = info.settings;
  const now = days[0][1] ?? { taken: 0, skipped: 0, missed: 0 };
  const all = now.taken + now.skipped + now.missed;
  const pips = [..."y".repeat(now.taken), ..."n".repeat(now.skipped), ..."m".repeat(now.missed)];
  const name = (date: string, i: number) => (i ? t.days[(new Date(`${date}T12:00`).getDay() + 6) % 7] : t.today);
  const outside = (date: string) => s.hours_on && !s.hours[(new Date(`${date}T12:00`).getDay() + 6) % 7];
  return (
    <>
      {!s.stats_on && <p className="note">{t.statsOff}</p>}
      <h2 className="label">{t.today}</h2>
      {all ? (
        <>
          <div className="pips" role="img" aria-label={fill(t.todayAll, { n: all, a: now.taken, b: now.skipped, c: now.missed })}>
            {pips.map((kind, i) => <span key={i} className={`pip ${kind}`} />)}
          </div>
          <p className="meta"><b>{fill(t.todayTaken, { n: now.taken })}</b> {fill(t.todayRest, { a: now.skipped, b: now.missed })}</p>
        </>
      ) : (
        <p className="meta">{t.todayNone}</p>
      )}
      <div className="wide-table">
        <table className="num">
          <thead>
            <tr>{[t.day, t.taken, t.skipped, t.missed, t.screen, t.longest].map((h) => <th key={h} scope="col">{h}</th>)}</tr>
          </thead>
          <tbody>
            {days.map(([date, d], i) => (
              <tr key={date} className={i ? "" : "now"}>
                <th scope="row">{name(date, i)}</th>
                {d ? (
                  <>
                    <td>{d.taken}</td>
                    <td>{d.skipped}</td>
                    <td>{d.missed}</td>
                    <td>{span(d.screen)}</td>
                    <td>{span(d.longest)}</td>
                  </>
                ) : (
                  <td colSpan={5} className="none">{outside(date) ? t.outside : t.nothing}</td>
                )}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {sure ? (
        <div className="pair end">
          <span>{t.forgetSure}</span>
          <button className="btn primary" onClick={() => void forget().then(week).then(setDays).then(() => setSure(false))}>{t.forgetYes}</button>
          <button className="btn quiet" autoFocus onClick={() => setSure(false)}>{t.forgetNo}</button>
        </div>
      ) : (
        <button className="btn quiet end" onClick={() => setSure(true)}>{t.forget}</button>
      )}
    </>
  );
}

function About({ set, info }: Props) {
  const { ignored } = info.settings;
  const known = useInfo().ignored;
  return (
    <>
      <p className="about">{t.aboutText}</p>
      <Row title={t.privacy} sub={t.privacySub} />
      {ignored.map((id) => {
        const app = known.find((a) => a.id === id)?.name ?? id;
        return (
          <Row key={id} title={`${t.ignored}: ${app}`} sub={t.ignoredSub}>
            <button className="btn quiet" onClick={() => set({ ignored: ignored.filter((a) => a !== id) })}>{fill(t.again, { app })}</button>
          </Row>
        );
      })}
      <Row title={t.help} sub={t.helpSub} />
      <Row title={t.fonts} sub={t.fontsSub} />
      <Row title={t.version}><span className="num">{info.version}</span></Row>
    </>
  );
}
