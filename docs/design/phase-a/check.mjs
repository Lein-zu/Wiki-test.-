// Offline contract check. This does not load or style the application.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
const read = name => readFileSync(new URL(name, import.meta.url), 'utf8')
const {prefix, themes, colors, lengthPx, durationMs, easing, percent, shadows, families, type} = JSON.parse(read('tokens.json'))
assert.deepEqual(themes, ['light','dark'])
assert.equal(prefix, '--lf-')
const names = [colors, lengthPx, durationMs, easing, percent, shadows].flatMap(group => Object.keys(group))
assert.equal(new Set(names).size, names.length)
for (const [,name] of read('../../../rust-app/style.css').matchAll(/--lf-([a-z-]+)\s*:/g))
  assert.ok(names.includes(name), 'unmapped production token ' + name)
for (const pair of Object.values(colors)) {
  assert.equal(pair.length, 2)
  for (const value of pair) assert.match(value, /^#[A-F0-9]{6}$/)
}
const spec = read('../../../NEUMORPHIC_REDESIGN_SPEC.md')
assert.equal(spec.match(/^## \d+\. /gm).length, 26)
for (const [,hex] of spec.matchAll(/"(#[A-F0-9]{6})"/g))
  assert.ok(Object.values(colors).some(pair => pair[0] === hex), 'missing approved color ' + hex)
for (const value of Object.values(shadows).flat())
  for (const [,role] of value.matchAll(/var\(--lf-([a-z-]+)\)/g)) assert.ok(Object.hasOwn(colors,role))
for (const [family,size,line,weight] of Object.values(type))
  assert.ok(Object.hasOwn(families,family) && line >= size && size >= 12 && weight >= 400)
for (const [role,min,max] of [['motion-press',80,120],['hover',100,150],['motion-material',120,200],
  ['menu-motion',150,220],['palette-motion',150,220],['motion-panel',180,260],['new-motion',220,350],['motion-exit',80,120]])
  assert.ok(durationMs[role] >= min && durationMs[role] <= max, role)
assert.ok(lengthPx['target-min'] >= 24 && lengthPx.outline >= 2)
const rgb = hex => hex.slice(1).match(/../g).map(s => parseInt(s,16)/255)
const lum = c => c.map(x => x <= .04045 ? x/12.92 : ((x+.055)/1.055)**2.4)
  .reduce((y,x,i) => y+x*[.2126,.7152,.0722][i],0)
function ratio(a,b) {
  const x = lum(a), y = lum(b)
  return (Math.max(x,y)+.05)/(Math.min(x,y)+.05)
}
let count = 0
const minima = {3:Infinity, 4.5:Infinity}
const titles = [...read('../../../rust-app/src/workbench.rs').matchAll(/#[A-F0-9]{6}/g)].map(m => m[0])
assert.equal(titles.length,8)
for (const [i,theme] of themes.entries()) {
  const color = role => rgb(colors[role][i])
  function check(role,bg,limit,where) {
    const r = ratio(color(role),bg)
    assert.ok(r >= limit, [theme,role,where,r].join(' '))
    minima[limit] = Math.min(minima[limit],r)
    count++
  }
  function surface(name, amount = 100) {
    const base = name.startsWith('#') ? rgb(name) : color(name)
    for (const back of amount === 100 ? [0] : [0,1]) {
      const bg = base.map(x => back + (x-back)*amount/100)
      for (const role of ['ink','secondary','link','danger','warning','success'])
        check(role,bg,4.5,name)
      for (const role of ['focus','control','selection-mark','tool-mark','accent'])
        check(role,bg,3,name)
      if (name === 'rail') check('rail-ink',bg,4.5,name)
    }
  }
  for (const role of ['base','title','menu','rail','navigator','inspector','paper','tab-idle','toolbar',
    'dropdown','context','popover','selection','status','hover-surface','pressed-surface','disabled-surface']) surface(role)
  for (const role of ['title','menu','rail','navigator',...(i ? [] : titles)]) surface(role,percent['mica-tint-opacity'])
  surface('popover',percent['glass-tint-opacity'])
  check('on-accent',color('accent'),4.5,'accent')
  check('prose',color('paper'),4.5,'paper')
  check('label-ink',color('label-halo'),4.5,'label-halo')
  check('board-focus',color('board'),3,'board')
  for (const role of ['handle','guide']) check(role,color('handle-halo'),3,'handle-halo')
}
console.log({count,minima,roles:names.length,styles:Object.keys(type).length})
for (const role of ['brand-secondary-text','brand-primary','brand-secondary'])
  console.log(role, 'on light base',ratio(rgb(colors[role][0]),rgb(colors.base[0])).toFixed(3))
