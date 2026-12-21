// Source/opaque-contrast regression checks, not browser or native verification.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
const read = path => readFileSync(new URL(path, import.meta.url), "utf8");
const css = read("../../../rust-app/style.css");
const tokens = read("../../../rust-app/src/material/tokens.css");
const prefs = read("../../../rust-app/src/workbench.rs");
const ui = read("../../../rust-app/src/ui.rs");
const prototype = read("../glass-prototype/prototype.js");
const config = JSON.parse(read("../../../rust-app/src-tauri/tauri.conf.json"));
for (const token of [
    "--lf-base: #F2EBF3", "--lf-light-shadow: #FFFFFF", "--lf-dark-shadow: #D5C8D8",
    "--lf-brand-primary: #A05BBA", "--lf-brand-highlight: #F4D9EE",
    "--lf-brand-secondary: #8849A3", "--lf-ink: #40364E",
    "--lf-brand-secondary-text: #756780", "--lf-accent: #78388F", "--lf-secondary: #60536C"
]) assert.ok(tokens.includes(token), token);
const title = ui.slice(ui.indexOf('<div class="lf-title">'), ui.indexOf('<div id="lf-main-toolbar"'));
assert.ok(title.includes("Hide tools") && title.includes("Show tools"));
assert.ok(!title.includes("w.path.clone()"));
assert.ok(ui.includes('class="lf-status-path" tabindex="0"'));
assert.ok(ui.includes('hidden=move || !appearance.toolbar_open.get()'));
assert.ok(prefs.includes('let toolbar_open = fields.next() != Some("0");'));
assert.ok(prefs.includes("u8::from(appearance.toolbar_open.get())"));
for (let i = 1; i <= 4; i++) assert.ok(ui.includes('Digit' + i));
assert.ok(css.includes(".lf-toolbar-collapsed .lf-menu"));
assert.ok(css.includes("--lf-raised: none; --lf-recessed: none; --lf-shadow: none;"));
assert.ok(prototype.includes('controller?.destroy()'));
assert.ok(prototype.includes('mode, fit: true'));
assert.ok(prototype.includes('pagehide'));
assert.ok(!config.app.security.csp.includes("data:"));
assert.ok(config.app.windows.every(window => !window.transparent && !window.windowEffects));
console.log("PASS: exact palette, derived tokens, persisted toolbar contract, restoration hooks, isolated refraction and unchanged CSP/base non-Windows window defaults");
