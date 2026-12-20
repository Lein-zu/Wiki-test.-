// Standalone design checks. Run with node docs/design/validation/check.mjs
// Independent arithmetic oracle for the Rust test vectors. No UI code is loaded.
const assert = (v, label) => { if (!v) throw Error(label) }
function resolve(width, task, left, right, focus = false) {
  const rail = focus || width < 480 ? 0 : 48
  const available = width - rail
  const split = task === 'split' && available >= 808
  const min = split ? 808 : task === 'canvas' ? 640 : 560
  const nav = !focus && width >= 800 && left != null ? Math.max(180, Math.min(340,left)) : 0
  const inspector = !focus && width >= 1080 && right != null ? Math.max(240,Math.min(360,right)) : 0
  for (const [n,i] of [[nav,inspector],[nav,0],[0,0]]) {
    const center = available - n - i
    if (center >= Math.min(available,min)) return {rail,n,center,i,split,min}
  }
  throw Error('no solution')
}
let cases = 0
for(let w=0;w<=4096;w++) for(const t of ['wiki','canvas','split'])
  for(const n of [null,0,222,65535]) for(const i of [null,0,264,65535]) {
    const a = resolve(w,t,n,i)
    assert(a.rail+a.n+a.center+a.i===w && a.center>=Math.min(a.min,w-a.rail),'width')
    assert(!a.split || a.center>=808,'split')
    assert(!a.i || (w>=1080 && a.i>=240 && a.i<=360),'inspector')
    assert(!a.n || (w>=800 && a.n>=180 && a.n<=340),'nav')
    assert(resolve(w,t,n,i,true).center===w,'focus')
    cases++
  }
assert(resolve(1366,'canvas',222,264).center===832,'wide')
assert(resolve(1120,'canvas',222,264).center===850,'map')
assert(resolve(1120,'wiki',222,264).center===586,'article')
assert(!resolve(855,'split',222,264).split && resolve(856,'split',222,264).split,'threshold')
console.log('layout cases',cases)
for(const [x,y] of [[1120,760],[1366,768],[1920,1080],[2560,1440]]) {
  for(const scale of [1,1.25,1.5,2]) {
    const w=Math.floor(x/scale), h=Math.floor(y/scale)
    const [l,r]=w>=2200?[288,320]:w>=1600?[256,304]:[222,264]
    const old=w<=600?w-40:w<=800?w-280:(w-296)/2
    console.log(x,scale,w,h,old,Math.min(850,Math.max(320,h*.62)).toFixed(1),
      ...['wiki','canvas','split'].map(t=>resolve(w,t,l,r).center),h-176)
  }
}
function light(c) {
  const v=c.match(/../g).map(x=>parseInt(x,16)/255).map(x=>x<=.04045?x/12.92:((x+.055)/1.055)**2.4)
  return .2126*v[0]+.7152*v[1]+.0722*v[2]
}
for (const [fg,bg,threshold] of [
  ['273632','FFFAFA',4.5],['586861','F1F9EC',4.5],['586861','FAEBD7',4.5],
  ['255E9C','FFFFFF',4.5],['FFFFFF','3D6657',4.5],['3D6657','FFF4CE',3],
  ['A5B4A9','FFFFFF',0],['68796C','FAEBD7',3],['DCE6E4','30363D',4.5],
  ['E9EEEA','161B1A',4.5],['B7D28F','34483D',3],['879E91','242B29',4.5],
  ['586861','E6E8EB',4.5],['273632','FFF4CE',4.5],['9EC9EC','161B1A',4.5]
]) {
  const a=light(fg),b=light(bg),r=(Math.max(a,b)+.05)/(Math.min(a,b)+.05)
  console.log(fg,bg,r.toFixed(2))
  assert(threshold ? r>=threshold : r<3,'contrast '+fg)
}
