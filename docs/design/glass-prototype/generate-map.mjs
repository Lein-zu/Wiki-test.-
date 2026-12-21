// Reproduce the only optical asset shipped with Loreforge. Source and license
// in vendor/ are unmodified gentpan/liquidglass d5db099 (MIT).
import { readFileSync, writeFileSync } from 'node:fs';
import { deflateSync } from 'node:zlib';
const source = readFileSync(new URL('./vendor/liquid-glass.js', import.meta.url));
const { renderLensMap } = await import('data:text/javascript;base64,' + source.toString('base64'));
let pixels;
globalThis.document = { createElement: () => ({ getContext: () => ({
  createImageData: (w,h) => ({ data: new Uint8ClampedArray(w*h*4) }),
  putImageData: image => { pixels = Buffer.from(image.data); }
}) }) };
const { width, height } = renderLensMap({
  width: 288, height: 192, radius: 7, bezel: 0.14, curvature: 2, specular: 0
});
delete globalThis.document;
const be = n => { const b = Buffer.alloc(4); b.writeUInt32BE(n >>> 0); return b; };
function chunk(name, data) {
  const body = Buffer.concat([Buffer.from(name), data]);
  let crc = -1;
  for (const byte of body) {
    crc ^= byte;
    for (let i = 0; i < 8; i++) crc = (crc >>> 1) ^ ((crc & 1) ? 0xedb88320 : 0);
  }
  return Buffer.concat([be(data.length),body,be(~crc)]);
}
const rows = [];
for (let i = 0; i < pixels.length; i += width*4) {
  rows.push(Buffer.from([0]),pixels.subarray(i, i+width*4));
}
writeFileSync(new URL('../../../rust-app/lf-lens.png', import.meta.url),Buffer.concat([
  Buffer.from('89504e470d0a1a0a','hex'),
  chunk('IHDR', Buffer.concat([be(width),be(height),Buffer.from([8,6,0,0,0])])),
  chunk('IDAT', deflateSync(Buffer.concat(rows), { level: 9 })),
  chunk('IEND', Buffer.alloc(0))
]));
