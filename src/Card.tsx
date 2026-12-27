import { count, fill, press, text, useHeight, useInfo } from "./glance";

const t = text.card;

/** The small card of the reminder. It never takes the keyboard, so "Skip" is in the panel as well. */
export function Card() {
  const { view, settings } = useInfo();
  const box = useHeight();
  const minutes = settings.long_every_min;
  const time =
    minutes === 60
      ? text.settings.anHour
      : minutes % 60 === 0
        ? fill(text.settings.hoursLong, { n: minutes / 60 })
        : fill(text.settings.minutes, { n: minutes });
  const [title, sub] =
    view.kind === "offer"
      ? [t.offer, fill(t.offerSub, { time })]
      : view.kind === "long"
        ? [t.long, t.longSub]
        : view.kind === "done" || view.kind === "counting"
          ? [t.done, fill(t.doneSub, { n: settings.every_min })]
          : view.working
            ? [fill(t.working, { n: settings.length_s }), t.workingSub]
            : [t.eye, t.eyeSub];
  const over = view.kind === "done" || view.kind === "counting";
  return (
    <div ref={box} className="card eye-card" role="status">
      <div>
        <b>{title}</b>
        <span className="meta">{sub}</span>
      </div>
      {!over && (
        <div className="count num" aria-label={fill(t.left, { n: count(view.left) })}>
          {count(view.left)}
        </div>
      )}
      {!over && (
        <div className="acts">
          {view.kind === "offer" && (
            <>
              <button className="btn primary" onClick={() => press("start")}>{t.start}</button>
              <button className="btn quiet" onClick={() => press("later")}>{t.later}</button>
            </>
          )}
          <button className="btn quiet" onClick={() => press("skip")}>{t.skip}</button>
        </div>
      )}
    </div>
  );
}
