// Adapted from gentpan/liquidglass's Blink backdrop graph (MIT, see LIQUIDGLASS-LICENSE.txt).
// A single displacement pass, no copied DOM, animation loop, blur or persistent map cache.
import {renderLensMap} from './lens-map.js';

let serial = 0;
// A resize may release a lens while its canvas encoder still owns pixel memory.
// Coalesce subsequent sizes per surface until that encode settles.
const encoding = new WeakMap();
function svg(tag, attrs) {
  const node = document.createElementNS('http://www.w3.org/2000/svg', tag);
  for (const [key, value] of Object.entries(attrs)) node.setAttribute(key, value);
  return node;
}

// Share pending work and the last four encoded shapes within one enabled
// session. No DOM, object URL, canvas or user content goes into this cache.
function encodedMap(cache, width, height, radius) {
  const key = [width, height, radius].join('/');
  let entry = cache.get(key);
  if (entry) {
    cache.delete(key);
  } else {
    const {canvas} = renderLensMap({width, height, radius, specular: 0, chroma: 0, bezel: 0.48});
    entry = new Promise(resolve => canvas.toBlob(resolve, 'image/png')).catch(() => null);
    entry.then(blob => {
      if (!blob && cache.get(key) === entry) cache.delete(key);
    });
    if (cache.size >= 4) cache.delete(cache.keys().next().value);
  }
  cache.set(key, entry);
  return entry;
}

// Called by a ResizeObserver on a bounded, visible border box. Caller disposes on resize or exit.
export function attachLens(target, width, height, cache = new Map()) {
  if (width < 8 || height < 8 || width > 600 || height > 280 || width * height > 125000)
    return () => {};
  const id = 'loreforge-lens-' + ++serial;
  const root = svg('svg', {width: 0, height: 0, 'aria-hidden': true, focusable: false});
  root.style.cssText = 'position:absolute;pointer-events:none;overflow:hidden';
  const filter = svg('filter', {
    id, x: 0, y: 0, width: 1, height: 1, filterUnits: 'objectBoundingBox',
    primitiveUnits: 'objectBoundingBox', 'color-interpolation-filters': 'sRGB',
  });
  const image = svg('feImage', {preserveAspectRatio: 'none', result: 'shape'});
  filter.append(
    svg('feFlood', {'flood-color': '#808080', result: 'neutral'}),
    image,
    svg('feComposite', {in: 'shape', in2: 'neutral', operator: 'over', result: 'map'}),
    svg('feDisplacementMap', {in: 'SourceGraphic', in2: 'map',
      xChannelSelector: 'R', yChannelSelector: 'G', scale: 2 * 5 / width}),
  );
  root.append(filter);
  let released = false;
  let url;
  function destroy() {
    if (released) return;
    released = true;
    image.onerror = null;
    root.remove();
    if (url) URL.revokeObjectURL(url);
    if (target.dataset.lens === id) {
      delete target.dataset.lens;
      target.style.removeProperty('backdrop-filter');
    }
  }
  image.onerror = destroy;
  async function activate() {
    const radius = parseFloat(getComputedStyle(target).borderTopLeftRadius) || 0;
    const previous = encoding.get(target);
    if (previous) await previous;
    if (released || !target.isConnected) return destroy();
    const current = encodedMap(cache, width, height, radius);
    encoding.set(target, current);
    const blob = await current;
    if (encoding.get(target) === current) encoding.delete(target);
    if (released || !blob || !target.isConnected) return destroy();
    url = URL.createObjectURL(blob);
    // feImage itself need not deliver a load event in Blink.
    const decoded = new Image();
    decoded.src = url;
    await decoded.decode();
    if (released || !target.isConnected) return destroy();
    document.body.append(root);
    image.setAttribute('href', url);
    target.dataset.lens = id;
    target.style.backdropFilter = 'url(#' + id + ')';
    if (!getComputedStyle(target).backdropFilter?.includes(id)) destroy();
  }
  activate().catch(destroy);
  return destroy;
}
