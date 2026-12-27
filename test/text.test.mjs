// NFR-012: no text fixed inside the screens. Every word comes from src/text.en.json, and every one is used.
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { test } from "node:test";

const src = new URL("../src/", import.meta.url);
const read = (name) => readFileSync(new URL(name, src), "utf8");
const screens = readdirSync(src).filter((f) => f.endsWith(".tsx"));

test("no words between or inside the tags", () => {
  for (const file of screens) {
    const code = read(file).replace(/\/\*[\s\S]*?\*\/|\/\/.*/g, "");
    const between = [...code.matchAll(/<\/?[a-zA-Z][^<>{}]*>\s*([^<>{}]*[A-Za-z]{2,}[^<>{}]*)\s*<\//g)].map((m) => m[1]);
    const inside = [...code.matchAll(/(?:aria-label|title|placeholder|alt)="([^"]*)"/g)].map((m) => m[1]);
    assert.deepEqual([...between, ...inside], [], file);
  }
});

test("every text is used somewhere", () => {
  const code = [...screens, "glance.ts"].map(read).join("\n") + readFileSync(new URL("../src-tauri/src/app.rs", import.meta.url), "utf8");
  const text = JSON.parse(read("text.en.json"));
  const reasons = ["call", "show", "after", "film", "hours"]; // t[view.reason]
  for (const [part, words] of Object.entries(text)) {
    if (typeof words === "string") continue;
    for (const key of Object.keys(words)) {
      const used = new RegExp(`\\.${key}\\b|"${key}"|/${part}/${key}\\b`).test(code) || (part === "panel" && reasons.includes(key));
      assert.ok(used, `${part}.${key} is not used`);
    }
  }
});
