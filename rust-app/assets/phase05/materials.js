// Presentation only. The Leptos view owns all buttons, actions and preferences.
const documentRoot = document.documentElement;
const queries = ['(prefers-reduced-motion: reduce)', '(prefers-reduced-transparency: reduce)',
  '(forced-colors: active)', '(prefers-contrast: more)', 'print'].map(q => matchMedia(q));
const native = window.__TAURI__?.core;
const eligible = () => !document.hidden && !queries.some(q => q.matches)
  && !app.matches('.opaque-materials,.reduce-motion,.compact');
const supported = () => Number(navigator.userAgent.match(/Chrome\/(\d+)/)?.[1]) >= 131
  && typeof ResizeObserver === 'function' && typeof SVGFEDisplacementMapElement === 'function'
  && CSS.supports('backdrop-filter', 'url(#lens)') && CSS.supports('background', 'color-mix(in srgb, white 80%, transparent)');

function observeSurfaces(attachLens) {
  const maps = new Map();
  const targets = new Map();
  const size = new ResizeObserver(entries => {
    for (const {target} of entries) {
      if (!targets.has(target)) continue;
      targets.get(target)?.();
      const w = target.offsetWidth, h = target.offsetHeight;
      targets.set(target, w && h ? attachLens(target, w, h, maps) : null);
    }
  });
  // Only direct overlay and Atlas stage mounts are observed. Vector paths,
  // editor text, zoom and pointer movement never enter this observer.
  const mounts = new MutationObserver(refresh);
  const menu = new MutationObserver(refresh);
  function refresh() {
    const dialog = app.querySelector('.production-command > .dialog');
    menu.disconnect();
    if (dialog) menu.observe(dialog, {attributes:true, attributeFilter:['aria-label']});
    const next = new Set([
      app.querySelector('.atlas .map-sheet > .map-tools.floating'),
      app.querySelector('#operation-status'),
      dialog?.matches('[aria-label="File"],[aria-label="Edit"],[aria-label="Help"]') ? dialog : null,
    ].filter(Boolean));
    for (const [target, destroy] of targets) {
      if (next.has(target)) continue;
      size.unobserve(target);
      destroy?.();
      targets.delete(target);
    }
    for (const target of next) {
      if (targets.has(target)) continue;
      targets.set(target, null);
      size.observe(target, {box:'border-box'});
    }
  }
  mounts.observe(app, {childList:true});
  const atlas = app.querySelector('.atlas .main');
  if (atlas) mounts.observe(atlas, {childList:true});
  refresh();
  return () => {
    mounts.disconnect();
    menu.disconnect();
    size.disconnect();
    for (const destroy of targets.values()) destroy?.();
    targets.clear();
    maps.clear();
  };
}

let app, stopGlass, requested = 0, running = false, active = false;
const preferences = new MutationObserver(sync);
function cover() {
  delete documentRoot.dataset.backdrop;
  stopGlass?.();
  stopGlass = null;
}
async function sync() {
  requested++;
  if (!active || !eligible()) cover();
  if (running) return;
  running = true;
  // Serialize native changes, ignoring any reply superseded by an accessibility change.
  try {
    for (;;) {
      const revision = requested;
      const enabled = active && eligible();
      try {
        const state = await native.invoke('configure_materials', {enabled});
        if (revision !== requested) continue;
        documentRoot.dataset.backdrop = enabled ? state.backdrop : 'disabled';
        if (enabled && state.glass === true && supported()) {
          if (!stopGlass) {
            const {attachLens} = await import('./lens.js');
            if (revision !== requested) continue;
            stopGlass = observeSurfaces(attachLens);
          }
        } else {
          stopGlass?.();
          stopGlass = null;
        }
      } catch {
        cover();
        documentRoot.dataset.backdrop = 'unavailable';
      }
      if (revision === requested) break;
    }
  } finally {
    running = false;
  }
}

function start() {
  if (active) return;
  app = document.getElementById('app');
  if (!app) return;
  active = true;
  preferences.observe(app, {attributes:true, attributeFilter:['class']});
  for (const q of queries) q.addEventListener('change', sync);
  document.addEventListener('visibilitychange', sync);
  window.addEventListener('focus', sync);
  sync();
}
function stop() {
  active = false;
  mounted.disconnect();
  preferences.disconnect();
  for (const q of queries) q.removeEventListener('change', sync);
  document.removeEventListener('visibilitychange', sync);
  window.removeEventListener('focus', sync);
  sync();
}
const mounted = new MutationObserver(() => {
  if (document.getElementById('app')) {
    mounted.disconnect();
    start();
  }
});
if (native && window.__TAURI_INTERNALS__) {
  if (document.getElementById('app')) start();
  else mounted.observe(document.body, {childList:true});
  window.addEventListener('pagehide', stop);
  window.addEventListener('pageshow', start);
}
