// Offline source checks. These do not substitute for computed style or an AT pass.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
const read = path => readFileSync(new URL(path, import.meta.url), 'utf8')
const css = read('../../../rust-app/style.css')
const tokens = read('../../../rust-app/src/material/tokens.css')
const rust = read('../../../rust-app/src/workbench.rs')
const design = read('../DESIGN_SYSTEM.md')
const rows = [...design.matchAll(/^\| ([a-z-]+) \| (#[\dA-F]{6}) \| (#[\dA-F]{6}) \|/gm)]
assert.equal(rows.length, 27)
function roles(selector) {
  const start = tokens.indexOf(selector + ' {')
  assert.ok(start !== -1, selector)
  const block = tokens.slice(start, tokens.indexOf('}', start))
  return Object.fromEntries([...block.matchAll(/--lf-([a-z-]+): (?:var\(--lf-light-title, )?(#[\dA-F]{6})/g)]
    .map(([,name,value]) => [name, value]))
}
const light = roles(':root, .lf-material-host')
const dark = roles('.lf-material-host[data-theme="dark"]')
assert.deepEqual(roles('.lf-material-host[data-theme="system"]'), dark)
for (const [,role,a,b] of rows) {
  assert.equal(light[role], a, role)
  assert.equal(dark[role], b, role)
}
const titles = rust.match(/#[A-F0-9]{6}/g)
assert.deepEqual(titles, ['#FFFFFF','#FFF4CE','#FFFAFA','#FAEBD7','#FCF5E5','#FFF5EE','#F6F1F4','#F1F9EC'])
function luminance(hex) {
  const values = hex.slice(1).match(/../g).map(byte => parseInt(byte,16)/255)
    .map(v => v <= .04045 ? v/12.92 : ((v+.055)/1.055)**2.4)
  return values.reduce((sum,v,i) => sum+v*[.2126,.7152,.0722][i],0)
}
let count = 0
const minima = new Map()
function check(fg,bg,limit) {
  const a = luminance(fg), b = luminance(bg)
  const ratio = (Math.max(a,b)+.05)/(Math.min(a,b)+.05)
  assert.ok(ratio >= limit, [fg,bg,ratio,limit].join(' '))
  minima.set(limit, Math.min(minima.get(limit) ?? Infinity,ratio))
  count++
}
for (const theme of [light,dark]) {
  for (const surface of ['paper','toolbar','menu','title','navigator','inspector','dropdown','popover','status','tab-idle','selection','context']) {
    for (const ink of ['ink','secondary']) check(theme[ink],theme[surface],4.5)
    check(theme.focus,theme[surface],3)
  }
  for (const ink of ['link','danger','prose','success','warning']) check(theme[ink],theme.paper,4.5)
  for (const bg of ['paper','toolbar','navigator','inspector','dropdown','popover']) check(theme.control,theme[bg],3)
  check(theme['on-accent'],theme.accent,4.5)
  check(theme['rail-ink'],theme.rail,4.5)
}
for (const tint of titles) {
  check(light.ink,tint,4.5)
  check(light.secondary,tint,4.5)
  check(light.focus,tint,3)
}
for (const name of ['nav','inspector']) {
  const [,,fallback] = rust.match(new RegExp('let '+name+' = fields([\\s\\S]*?)unwrap_or\\((\\d+)\\)'))
  const [,min,max,step] = rust.match(new RegExp('min="(\\d+)" max="(\\d+)" step="(\\d+)" prop:value=move \\|\\| appearance\\.'+name+'\\.get'))
  assert.ok(+fallback >= +min && +fallback <= +max && (+fallback - +min) % +step === 0)
  assert.ok(css.includes('--lf-'+name+'-width: '+fallback+'px;'))
}
const icon = read('../../../rust-app/src-tauri/icons/meridian.svg')
assert.ok(read('../../../rust-app/src/ui.rs').includes(icon.match(/<path d="([^"]+)"/)[1]))
console.log('Production role pairs',rows.length,'contrast checks',count,'minimum by threshold',minima)
console.log('PASS: light/dark roles, system dark parity, eight tints, panel steps and Meridian path')

// Endpoint bounds for a 96% sRGB tint. Check interactive surfaces separately
// so the published Phase 2 role inventory stays comparable.
const beforeStates = count
minima.clear()
for (const theme of [light, dark]) {
  const surfaces = ['hover-surface','pressed-surface','disabled-surface','selection','context','tab-idle'].map(name=>theme[name])
  for (const end of [0, 255]) {
    surfaces.push('#' + theme.popover.slice(1).match(/../g).map(hex =>
      Math.round(.96*parseInt(hex,16)+.04*end).toString(16).padStart(2,'0')).join(''))
  }
  for (const surface of surfaces) {
    for (const fg of ['ink','secondary']) check(theme[fg],surface,4.5)
    for (const fg of ['control','focus']) check(theme[fg],surface,3)
  }
}
console.log('States and optical bounds',count-beforeStates,'text',minima.get(4.5),'controls',minima.get(3))
