// Isolated experimental harness. Do not attach to application canvas or article content.
import { createGlass, engine } from "./vendor/liquid-glass.js";
const $ = id => document.getElementById(id);
const surface = $("surface");
const lens = surface.querySelector(".lens");
const reduced = matchMedia("(prefers-reduced-motion: reduce)");
const forced = matchMedia("(forced-colors: active)");
const reducedTransparency = matchMedia("(prefers-reduced-transparency: reduce)");
let controller = null;
function destroy() {
    controller?.destroy();
    controller = null;
    delete surface.dataset.glass;
}
function apply() {
    destroy();
    if (surface.hidden) {
        $("status").textContent = "Opaque fallback · closed";
        return;
    }
    surface.dataset.kind = $("kind").value;
    $("surface-label").textContent = $("kind").value;
    if ($("performance").checked || reduced.matches || forced.matches || reducedTransparency.matches) {
        $("status").textContent = "Opaque fallback · preference or performance mode";
        return;
    }
    const mode = $("optics").value;
    if (mode === "backdrop" && (engine !== "blink" || !CSS.supports("backdrop-filter", "url(#candidate)"))) {
        $("status").textContent = "Opaque fallback · arbitrary backdrop unavailable";
        return;
    }
    if (typeof ResizeObserver !== "function" || !CSS.supports("filter", "url(#candidate)")) {
        $("status").textContent = "Opaque fallback · required filter facilities unavailable";
        return;
    }
    try {
        surface.dataset.glass = mode;
        controller = createGlass(lens, {
            mode, fit: true, radius: 8, refraction: 9, bezel: 0.3, curvature: 2,
            chroma: 0, blur: 0, specular: 0.15, mapScale: 1, fallback: "none"
        });
        $("status").textContent = `Candidate lens · ${engine} · ${mode}. Visual verification required.`;
    } catch (error) {
        destroy();
        $("status").textContent = "Opaque fallback · lens initialization failed";
        console.warn("Isolated liquid-glass prototype failed", error);
    }
}
function open() {
    surface.hidden = false;
    $("open").setAttribute("aria-expanded", "true");
    apply();
    surface.querySelector("input").focus();
}
function close() {
    destroy();
    surface.hidden = true;
    $("open").setAttribute("aria-expanded", "false");
    $("status").textContent = "Opaque fallback · closed";
    $("open").focus();
}
$("open").addEventListener("click", () => surface.hidden ? open() : close());
$("close").addEventListener("click", close);
$("select").addEventListener("click", close);
for (const id of ["kind", "optics", "performance"]) $(id).addEventListener("change", apply);
document.addEventListener("keydown", event => {
    if (event.key === "Escape" && !surface.hidden) {
        event.preventDefault();
        close();
    }
});
for (const query of [reduced, forced, reducedTransparency]) query.addEventListener("change", apply);
window.addEventListener("pagehide", () => {
    destroy();
    for (const query of [reduced, forced, reducedTransparency]) query.removeEventListener("change", apply);
});
