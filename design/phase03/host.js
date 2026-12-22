// Browser adapter for the isolated example. No persistence, IPC or document model.
const $ = selector => document.querySelector(selector);
const app = $('#app'), bench = $('#workbench'), overlay = $('#overlay');
let origin, notice, hold, held, concentration, drag;
function toast(message) {
  clearTimeout(notice);
  $('#toast').textContent = message;
  $('#toast').classList.add('show');
  notice = setTimeout(() => $('#toast').classList.remove('show'), 2600);
}
function show(mode, trigger) {
  if (!mode && !overlay.firstElementChild) return;
  if (mode && !overlay.firstElementChild) origin = trigger || document.activeElement;
  const rect = trigger?.getBoundingClientRect();
  overlay.dataset.mode = mode;
  overlay.dispatchEvent(new Event('input',{bubbles:true}));
  queueMicrotask(() => {
    const menu = $('.popover');
    if (menu && rect) {
      menu.style.left = Math.min(rect.left,innerWidth-212)+'px';
      menu.style.top = Math.min(rect.bottom+5,innerHeight-(menu.childElementCount*34+20))+'px';
    }
    app.inert = !!$('.dialog');
    if (mode) ($('#command-input') || $('#overlay button'))?.focus();
    else origin?.focus();
  });
}
function panel(side,closed) {
  bench.classList.toggle(side+'-closed',closed);
  const button = $('#'+side+' .side-head button');
  button.title = (closed?'Expand ':'Collapse ')+side+' panel';
  button.setAttribute('aria-expanded',String(!closed));
}
function resize(side,width) {
  const min = side==='left'?200:240;
  document.documentElement.style.setProperty('--'+side+'-width',Math.max(min,Math.min(min+60,width))+'px');
}
function width(side) {
  return parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--'+side+'-width'));
}
document.addEventListener('click',e=>{
  const b=e.target.closest('button');
  if(!b) {
    if(e.target.matches('.scrim') || ($('.popover') && !overlay.contains(e.target))) show('');
    return;
  }
  const a=b.dataset.action;
  if(b.dataset.menu) return show(b.dataset.menu,b);
  if(['command','lab-dialog','lab-menu'].includes(a)) return show(a,b);
  show('');
  if(a==='left'||a==='right') {
    if(innerWidth<=1000 || app.classList.contains('compact')) {
      bench.classList.remove('reveal-'+(a==='left'?'right':'left'));
      bench.classList.toggle('reveal-'+a);
    } else panel(a,!bench.classList.contains(a+'-closed'));
  } else if(a==='focus') {
    const sides=['left','right'];
    if(concentration) {
      sides.forEach((s,i)=>panel(s,concentration[i]));
      concentration=null;
    } else {
      concentration=sides.map(s=>bench.classList.contains(s+'-closed'));
      sides.forEach(s=>panel(s,true));
    }
  } else if(a==='window') app.classList.toggle('compact');
  else if(a?.startsWith('lab-scroll:')) $('#lab-'+a.slice(11))?.scrollIntoView({behavior:matchMedia('(prefers-reduced-motion:reduce)').matches?'instant':'smooth'});
  else if(['lab','restore','empty-action:restore'].includes(a)||b.dataset.module==='lab') {
    $('#preview-state').value='normal';
    $('#preview-state').dispatchEvent(new Event('change',{bubbles:true}));
  } else if(a==='hold-alt') {
    if(!held) toast(e.detail===0?'Keyboard confirmation accepted.':'Hold for 700 ms, or press Enter.');
    held=false;
  } else if(a==='confirm') toast('Sample confirmed.');
  else if(a==='lab-demo') toast('Control activated.');
  else if(a!=='close' && a!=='gooey' && a!=='lab-seg') {
    const intent=b.dataset.module||a;
    app.dispatchEvent(new CustomEvent('lab-intent',{detail:intent}));
    toast('Preview only · '+intent);
  }
});
document.addEventListener('input',e=>{
  if(e.target.id==='command-input') for(const b of document.querySelectorAll('.command-list button'))
    b.hidden=!b.textContent.toLowerCase().includes(e.target.value.toLowerCase());
});
document.addEventListener('keydown',e=>{
  if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='k') {
    e.preventDefault(); show('command');
  } else if(e.key==='Escape') show('');
  else if(e.key==='Enter' && e.target.id==='command-input') $('.command-list button:not([hidden])')?.click();
  else if(e.key==='Tab' && $('.dialog')) {
    const nodes=[...overlay.querySelectorAll('button:not([hidden]),input')];
    if(e.target===(e.shiftKey?nodes[0]:nodes.at(-1))) {
      e.preventDefault(); (e.shiftKey?nodes.at(-1):nodes[0]).focus();
    }
  } else if(e.target.dataset.resize && ['ArrowLeft','ArrowRight'].includes(e.key)) {
    e.preventDefault();
    const side=e.target.dataset.resize;
    resize(side,width(side)+(e.key==='ArrowRight'?10:-10)*(side==='left'?1:-1));
  }
});
function cancelHold() {
  clearTimeout(hold);
  $('#hold-btn')?.classList.remove('holding');
}
document.addEventListener('pointerdown',e=>{
  if(e.button!==0 || !e.isPrimary) return;
  const side=e.target.dataset.resize;
  if(side && !bench.classList.contains(side+'-closed')) {
    e.target.setPointerCapture(e.pointerId);
    drag={side,id:e.pointerId,start:e.clientX,width:width(side)};
  }
  const button=e.target.closest('#hold-btn');
  if(button) {
    held=false;
    button.classList.add('holding');
    button.addEventListener('pointerleave',cancelHold,{once:true});
    hold=setTimeout(()=>{cancelHold();held=true;toast('Hold confirmed.')},700);
  }
});
document.addEventListener('pointermove',e=>{
  if(drag?.id===e.pointerId) resize(drag.side,drag.width+(e.clientX-drag.start)*(drag.side==='left'?1:-1));
});
for(const type of ['pointerup','pointercancel','lostpointercapture']) document.addEventListener(type,e=>{
  if(drag?.id===e.pointerId) drag=null;
  cancelHold();
});
window.addEventListener('blur',()=>{drag=null;cancelHold()});
app.dataset.ready='true';
