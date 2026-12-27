import { useCallback, useState } from "react";
import { change, count, fill, pause, press, text, useEscape, useHeight, useInfo } from "./glance";

const t = text.panel;

export function Panel() {
  const { view, settings, locale } = useInfo();
  const [choosing, setChoosing] = useState(false);
  const box = useHeight();
  useEscape(useCallback(() => void press("close"), []));

  const resting = view.kind !== "counting";
  const quiet = view.reason === "paused" || view.reason === "hours";
  const reason = () => {
    if (view.reason !== "paused") return view.reason && t[view.reason];
    const end = new Date(view.pausedUntil!);
    if (end.toDateString() !== new Date().toDateString()) return t.pausedTomorrow;
    return fill(t.paused, { time: end.toLocaleTimeString(locale, { hour: "2-digit", minute: "2-digit" }) });
  };

  return (
    <div ref={box} className="card panel">
      <h1 className="label">{resting ? t.break : t.next}</h1>
      <div className="big num">
        {resting ? (
          <>
            {count(view.left)} {view.left < 60 && <small>{t.seconds}</small>}
          </>
        ) : quiet ? (
          <span className="off">{reason()}</span>
        ) : (
          <>
            {view.next} <small>{view.next === 1 ? t.minute : t.minutes}</small>
          </>
        )}
      </div>
      {!quiet && !resting && view.reason && <p className="why">{reason()}</p>}
      {view.note && (
        <div className="why">
          <p>{fill(t.mic, { app: view.note.name })}</p>
          <button
            className="btn quiet"
            onClick={() => change({ ...settings, ignored: [...settings.ignored, view.note!.id] })}
          >
            {fill(t.ignore, { app: view.note.name })}
          </button>
        </div>
      )}
      {choosing ? (
        <div className="stack">
          {([[t.pause30, 30], [t.pause60, 60], [t.pauseTomorrow, null]] as const).map(([name, minutes], i) => (
            <button key={name} autoFocus={i === 0} className="btn quiet" onClick={() => { void pause(minutes); setChoosing(false); }}>
              {name}
            </button>
          ))}
          <button className="btn" onClick={() => setChoosing(false)}>{t.back}</button>
        </div>
      ) : (
        <div className="two">
          {resting ? (
            <button className="btn primary" onClick={() => press("skip")}>{t.skip}</button>
          ) : (
            <button className="btn primary" autoFocus onClick={() => { void press("rest").then(() => press("close")); }}>{t.rest}</button>
          )}
          {view.reason === "paused" ? (
            <button className="btn quiet" onClick={() => pause(0)}>{t.resume}</button>
          ) : (
            <button className="btn quiet" onClick={() => setChoosing(true)}>{t.pause}</button>
          )}
        </div>
      )}
      <div className="rows">
        {view.nextLong !== null && !quiet && (
          <div className="row">
            <b>{t.long}</b>
            <span className="num">{view.nextLong ? fill(t.in, { n: view.nextLong }) : t.now}</span>
          </div>
        )}
        {view.today && (
          <div className="row">
            <b>{t.today}</b>
            <span className="num">{view.today[1] ? fill(t.taken, { a: view.today[0], b: view.today[1] }) : t.none}</span>
          </div>
        )}
        <div className="row">
          <button className="btn quiet" onClick={() => press("settings")}>{t.settings}</button>
          <button className="btn" onClick={() => press("quit")}>{t.quit}</button>
        </div>
      </div>
    </div>
  );
}
