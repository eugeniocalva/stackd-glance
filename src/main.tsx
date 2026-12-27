import "@fontsource-variable/inter";
import "@fontsource-variable/manrope";
import { StrictMode, useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import { Card } from "./Card";
import { type Hello, Info, hello, onView } from "./glance";
import { Panel } from "./Panel";
import { SettingsWindow } from "./SettingsWindow";
import "./style.css";

const screens = { card: Card, panel: Panel, settings: SettingsWindow };
const name = location.hash.slice(1) as keyof typeof screens;
const Screen = screens[name] ?? SettingsWindow;
document.documentElement.dataset.screen = name;

function App() {
  const [info, setInfo] = useState<Hello>();
  useEffect(() => {
    // Listen first, ask second, so that no change is missed in between.
    const stop = onView((view) => setInfo((old) => old && { ...old, view }));
    void stop.then(hello).then(setInfo);
    return () => void stop.then((f) => f());
  }, []);
  return info ? (
    <Info value={info}>
      <Screen />
    </Info>
  ) : null;
}

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
