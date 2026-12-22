const Icons={
 book:'<path d="M3 4c4-1 6 0 9 2 3-2 5-3 9-2v15c-4-1-6 0-9 2-3-2-5-3-9-2zM12 6v15"/>',
 map:'<path d="m3 6 6-3 6 3 6-3v15l-6 3-6-3-6 3zM9 3v15m6-12v15"/>',
 vector:'<path d="m5 17 7-13 7 13zM5 17h14"/><rect x="3" y="15" width="4" height="4" rx=".5"/><rect x="17" y="15" width="4" height="4" rx=".5"/><rect x="10" y="2" width="4" height="4" rx=".5"/>',
 timeline:'<path d="M3 12h18M6 9v6m6-9v12m6-9v6"/><circle cx="12" cy="12" r="2" fill="currentColor"/>',
 calendar:'<rect x="3" y="5" width="18" height="16" rx="2"/><path d="M7 3v4m10-4v4M3 10h18m-13 4h1m6 0h1m-8 4h1m6 0h1"/>',
 folder:'<path d="M3 6h7l2 2h9v12H3zM3 6V4h7l2 2h7v2"/>',
 settings:'<path d="M10 3h4l1 3 3 1 3 3-2 3v3l-3 3-3-1-3 3-3-3-3-1v-4l-2-3 3-3 3-1z"/><circle cx="12" cy="12" r="3"/>',
 compass:'<circle cx="12" cy="12" r="9"/><path d="m15 9-2 5-5 2 2-5z"/>',
 search:'<circle cx="10.5" cy="10.5" r="6.5"/><path d="m16 16 5 5"/>',
 'panel-left':'<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M9 4v16m6-11-3 3 3 3"/>',
 'panel-right':'<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M15 4v16m-6-11 3 3-3 3"/>',
 focus:'<path d="M9 3H3v6m12-6h6v6M3 15v6h6m12-6v6h-6"/>',
 window:'<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M3 8h18"/>',
 layers:'<path d="m12 3 10 5-10 5L2 8zm-10 9 10 5 10-5M2 16l10 5 10-5"/>',
 plus:'<path d="M12 5v14M5 12h14"/>', minus:'<path d="M5 12h14"/>', chevron:'<path d="m9 6 6 6-6 6"/>', down:'<path d="m6 9 6 6 6-6"/>', file:'<path d="M5 3h9l5 5v13H5zM14 3v6h5M8 13h8m-8 4h6"/>', x:'<path d="m6 6 12 12M18 6 6 18"/>', more:'<circle cx="5" cy="12" r="1"/><circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/>', save:'<path d="M4 3h14l3 3v15H3V3zM7 3v7h10V3M7 21v-7h10v7"/>', check:'<path d="m5 12 4 4L19 6"/>', edit:'<path d="m4 16-1 5 5-1L20 8l-4-4zM13 7l4 4"/>', eye:'<path d="M2 12s4-7 10-7 10 7 10 7-4 7-10 7-10-7-10-7z"/><circle cx="12" cy="12" r="3"/>', link:'<path d="m10 14 4-4m-6 7-1 1a4 4 0 0 1-6-6l5-5a4 4 0 0 1 6 0m0 10a4 4 0 0 0 6 0l5-5a4 4 0 0 0-6-6l-1 1"/>', tag:'<path d="M3 3h9l9 9-9 9-9-9z"/><circle cx="8" cy="8" r="1.5"/>', pin:'<path d="M12 22s-6-7-6-13a6 6 0 0 1 12 0c0 6-6 13-6 13z"/><circle cx="12" cy="9" r="2"/>', undo:'<path d="M9 5 3 11l6 6M3 11h12a5 5 0 0 1 5 5v3"/>', redo:'<path d="m15 5 6 6-6 6m6-6H9a5 5 0 0 0-5 5v3"/>', cursor:'<path d="m5 3 14 12-7 1-3 6z"/>', nodes:'<path d="M4 17 12 5l8 12M4 17h16"/><circle cx="4" cy="17" r="2" fill="#fff"/><circle cx="12" cy="5" r="2" fill="#fff"/><circle cx="20" cy="17" r="2" fill="#fff"/>', hand:'<path d="M8 13V5a2 2 0 0 1 4 0v6-8a2 2 0 0 1 4 0v8-5a2 2 0 0 1 4 0v8c0 5-3 8-7 8-5 0-7-3-10-8-1-2 1-4 3-2l2 2"/>', ruler:'<path d="m3 16 13-13 5 5L8 21zM7 12l3 3m1-7 2 2m2-6 3 3"/>', trash:'<path d="M4 6h16M9 6V3h6v3m-9 0 1 15h10l1-15M10 10v7m4-7v7"/>', grid:'<rect x="3" y="3" width="18" height="18" rx="1"/><path d="M9 3v18m6-18v18M3 9h18M3 15h18"/>', lock:'<rect x="5" y="10" width="14" height="11" rx="2"/><path d="M8 10V7a4 4 0 0 1 8 0v3"/>', clock:'<circle cx="12" cy="12" r="9"/><path d="M12 6v6l4 2"/>', filter:'<path d="M3 5h18l-7 8v6l-4 2v-8z"/>', alert:'<path d="m12 3 10 18H2zM12 9v5m0 3v.1"/>', info:'<circle cx="12" cy="12" r="9"/><path d="M12 11v6m0-10v.1"/>', arrow:'<path d="M4 12h16m-6-6 6 6-6 6"/>', rotate:'<path d="M4 7a9 9 0 1 1-1 9M4 7V2m0 5h5"/>', shield:'<path d="m12 3 8 3v7c0 4-4 7-8 9-4-2-8-5-8-9V6zM8 12l3 3 5-6"/>', star:'<path d="m12 2 3 7 7 3-7 3-3 7-3-7-7-3 7-3z"/>'};
const icon=n=>'<svg class="ic" aria-hidden="true" viewBox="0 0 24 24">'+(Icons[n]||Icons.file)+'</svg>';
const esc=t=>String(t??'').replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
const button=(label,ic,action,cls='',attrs='')=>'<button class="'+cls+'" data-action="'+action+'" '+attrs+'>'+ (ic?icon(ic):'')+esc(label)+'</button>';
const ib=(ic,action,label,cls='',attrs='')=>'<button class="icon '+cls+'" data-action="'+action+'" aria-label="'+esc(label)+'" title="'+esc(label)+'" '+attrs+'>'+icon(ic)+'</button>';
const tree=(label,ic,action,active=false,nested=false)=>button(label,ic,action,'flat '+(active?'active ':'')+(nested?'nested':''),active?'aria-current="true"':'');
const section=(label,content,extra='')=>'<div class="section"><div class="section-heading"><span class="eyebrow">'+label+'</span>'+extra+'</div>'+content+'</div>';
const field=(name,html)=>'<div class="field"><label>'+name+'</label>'+html+'</div>';
const search=(placeholder='Filter…')=>'<div class="search-box">'+icon('search')+'<input aria-label="'+placeholder+'" placeholder="'+placeholder+'" data-filter></div>';
const toolbar=(crumb,tools='')=>'<div class="module-toolbar"><span class="crumb">'+crumb+'</span><div class="spacer"></div>'+tools+'</div>';
const badge=(s,green=false)=>'<span class="badge '+(green?'green':'')+'">'+esc(s)+'</span>';
const toggle=(label,checked=true,id='')=>'<label class="switch"><input type="checkbox" '+(checked?'checked ':'')+'data-setting="'+id+'"><span class="track"></span><span>'+label+'</span></label>';
const compass=()=>'<div class="compass metal" aria-label="Compass: north up"><svg viewBox="0 0 100 100"><circle cx="50" cy="50" r="43" fill="#f4ede1" stroke="#a99b84"/><circle cx="50" cy="50" r="34" fill="none" stroke="#b7a98d" stroke-dasharray="1 5"/><path d="M50 15 58 50 50 85 42 50Z" fill="#9a855e" stroke="#776244"/><path d="M50 15 50 50 42 50Z" fill="#65543d"/><path d="M15 50 50 42 85 50 50 58Z" fill="#ded0b1" stroke="#9e8b69"/><circle cx="50" cy="50" r="3" fill="#594a36"/><g font-size="10" text-anchor="middle" fill="#5d503d" font-family="Georgia"><text x="50" y="12">N</text><text x="90" y="54">E</text><text x="50" y="96">S</text><text x="10" y="54">W</text></g></svg></div>';
const modules={};
const storeGet=(k,d)=>{try{return JSON.parse(localStorage.getItem('lf-demo:'+k))??d}catch{return d}};
const storeSet=(k,v)=>{try{localStorage.setItem('lf-demo:'+k,JSON.stringify(v))}catch{}};
