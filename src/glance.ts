// The bridge to the Rust side. The names match src-tauri/src/app.rs.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { createContext, useContext, useEffect, useLayoutEffect, useRef } from "react";
import text from "./text.en.json";

export { text };

export type Hours = [number, number] | null;

export type Settings = {
  every_min: number;
  length_s: number;
  strength: number;
  colour: number;
  sound: boolean;
  shortcut: string | null;
  paused_until: number | null;
  ignored: string[];
  hours_on: boolean;
  hours: Hours[];
  long_on: boolean;
  long_every_min: number;
  long_length_min: number;
  blink_on: boolean;
  blink_speed: number;
  stats_on: boolean;
};

export type App = { id: string; name: string };

export type View = {
  kind: "counting" | "eye" | "offer" | "long" | "done";
  left: number;
  working: boolean;
  next: number;
  nextLong: number | null;
  reason: "call" | "show" | "after" | "film" | "paused" | "hours" | null;
  pausedUntil: number | null;
  note: App | null;
  today: [number, number] | null;
};

export type Day = { taken: number; skipped: number; missed: number; screen: number; longest: number };

export type Hello = {
  settings: Settings;
  view: View;
  locale: string;
  colours: string[];
  login: boolean;
  ignored: App[];
  version: string;
};

export type Press = "rest" | "skip" | "start" | "later" | "settings" | "quit" | "close";

export const hello = () => invoke<Hello>("hello");
export const ready = (height: number) => invoke<void>("ready", { height });
export const change = (settings: Settings) => invoke<Settings>("change", { settings });
export const press = (what: Press) => invoke<void>("press", { what });
export const pause = (minutes: number | null) => invoke<void>("pause", { minutes });
export const login = (on: boolean) => invoke<boolean>("login", { on });
export const week = () => invoke<[string, Day | null][]>("week");
export const forget = () => invoke<void>("forget");
export const onView = (f: (v: View) => void) => listen<View>("view", (e) => f(e.payload));

export const Info = createContext<Hello>(null!);
export const useInfo = () => useContext(Info);

/** Puts values into a sentence: fill("in {n} min", { n: 5 }). */
export const fill = (sentence: string, values: Record<string, string | number>) =>
  sentence.replace(/\{(\w+)\}/g, (_, key) => String(values[key] ?? ""));

/** 5:00 for longer breaks, 20 for short ones. */
export const count = (seconds: number) =>
  seconds >= 60 ? `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}` : String(seconds);

/** Tells the app how high the card or panel is, now and whenever that changes. */
export function useHeight() {
  const ref = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const box = ref.current!;
    const tell = () => void ready(Math.ceil(box.getBoundingClientRect().height));
    tell(); // a hidden window draws nothing, so the observer alone would wait for ever
    const watch = new ResizeObserver(tell);
    watch.observe(box);
    return () => watch.disconnect();
  }, []);
  return ref;
}

export function useEscape(f: () => void) {
  useEffect(() => {
    const key = (e: KeyboardEvent) => e.key === "Escape" && f();
    addEventListener("keydown", key);
    return () => removeEventListener("keydown", key);
  }, [f]);
}
