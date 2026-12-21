// Static Mica contract and conservative sRGB tint contrast; not native verification.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
const read = path => readFileSync(new URL("../../../" + path, import.meta.url), "utf8");
const config = JSON.parse(read("rust-app/src-tauri/tauri.conf.json"));
const override = JSON.parse(read("rust-app/src-tauri/tauri.windows.conf.json"));
const old = config.app.windows[0], next = override.app.windows[0];
for (const key of ["label", "title", "width", "height"]) assert.equal(next[key], old[key]);
assert.equal(next.transparent, true);
assert.equal(next.decorations, true);
assert.equal(next.resizable, true);
assert.ok(!next.windowEffects && !old.transparent);
assert.deepEqual(Object.keys(override), ["app"]);
const native = read("rust-app/src-tauri/src/mica.rs");
const prefs = read("rust-app/src/workbench.rs");
const css = read("rust-app/style.css");
const reveal = css.slice(css.indexOf("/* Native Mica reveal."));
for (const needle of ["Effect::Mica", "window.set_effects", "DWMSBT_MAINWINDOW",
    "DwmGetWindowAttribute", "SystemParametersInfoW", "EnableTransparency",
    "None::<WindowEffectsConfig>", "spawn_blocking", "recv_timeout"])
    assert.ok(native.includes(needle), needle);
assert.ok(prefs.includes('loreforge.mica.v1'));
assert.ok(prefs.includes('mica_active: RwSignal::new(false)'));
assert.ok(prefs.includes('requested.0 && result.active'));
assert.ok(reveal.includes('[data-material=mica][data-performance=false]'));
assert.ok(reveal.includes('(forced-colors: active)'));
assert.ok(reveal.includes('(prefers-reduced-transparency: reduce)'));
assert.ok(reveal.includes('.lf-article {\n    background: var(--lf-paper);'));
assert.ok(!/backdrop-filter\s*:|filter\s*:/.test(reveal));
const registry = JSON.parse(read("docs/design/phase-a/tokens.json"));
const opacity = registry.percent["mica-tint-opacity"] / 100;
assert.ok(reveal.includes("var(--lf-mica-tint-opacity)"));
const rgb = hex => hex.match(/../g).map(v => parseInt(v, 16) / 255);
const luminance = color => color.map(v => v <= .04045 ? v / 12.92 : ((v + .055) / 1.055) ** 2.4)
    .reduce((sum, v, i) => sum + v * [.2126, .7152, .0722][i], 0);
const contrast = (a, b) => (Math.max(luminance(a), luminance(b)) + .05) /
    (Math.min(luminance(a), luminance(b)) + .05);
let minText = Infinity, minEdge = Infinity, count = 0;
for (const [surfaces, ink, secondary, edge, focus] of [
    [["F2EBF3", "EEE7F5", "E9E4FA", "FFFFFF", "FFF4CE", "FFFAFA", "FAEBD7", "FCF5E5", "FFF5EE", "F6F1F4", "F1F9EC"],
        "40364E", "60536C", "79658A", "673487"],
    [["211C24", "2B2430"], "F2EBF3", "C6B4CA", "B59AC2", "D7A0F3"]
]) {
    for (const surface of surfaces) for (const backdrop of [0, 1]) {
        const tinted = rgb(surface).map(c => c * opacity + backdrop * (1 - opacity));
        for (const foreground of [ink, secondary, edge, focus]) {
            const ratio = contrast(rgb(foreground), tinted);
            const text = foreground === ink || foreground === secondary;
            if (text) minText = Math.min(minText, ratio); else minEdge = Math.min(minEdge, ratio);
            assert.ok(ratio >= (text ? 4.5 : 3), [surface, backdrop, foreground, ratio].join(" "));
            count++;
        }
    }
}
console.log(`PASS: native Mica source/config contract; ${count} tint contrast checks (text min ${minText.toFixed(3)}:1, non-text min ${minEdge.toFixed(3)}:1)`);
