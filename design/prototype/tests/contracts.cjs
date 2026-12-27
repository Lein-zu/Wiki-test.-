const fs=require('node:fs'),vm=require('node:vm'),assert=require('node:assert/strict'),path=require('node:path');
const root=path.join(__dirname,'..'), context=vm.createContext({console,localStorage:{getItem:()=>null,setItem:()=>{}},render:()=>{},toast:()=>{}});
for(const f of ['common','wiki','atlas','vector','timeline','calendar','workspace','settings','onboarding','lab']) vm.runInContext(fs.readFileSync(path.join(root,'modules',f+'.js'),'utf8'),context,{filename:f+'.js'});
const run=s=>vm.runInContext(s,context);
assert.equal(run('Object.keys(modules).length'),9);
for(const key of ['wiki','atlas','vector','timeline','calendar','workspace','settings','onboarding','lab']){
 for(const method of ['view','sidebar','inspector']){
  const value=run('modules.'+key+'.'+method+'()');assert.equal(typeof value,'string');assert(value.length>80);assert(!value.includes('undefined'));
 }
}
run("vDraft=[[10,10],[40,10],[40,40]];vTool='draw';modules.vector.action('vector-finish')");
assert.equal(run('shapes.length'),5);run("modules.vector.action('vector-undo')");assert.equal(run('shapes.length'),4);run("modules.vector.action('vector-redo')");assert.equal(run('shapes.length'),5);
run("vTool='draw';vDraft=[[1,1],[2,2]];modules.vector.action('vector-undo')");assert.equal(run('vDraft.length'),1);run("modules.vector.action('vector-redo')");assert.equal(run('vDraft.length'),2);
run("selectedShape='basin';modules.vector.action('vector-rotate');modules.vector.action('vector-scale')");
assert(run('shapes.every(s=>s.points.every(p=>p[0]>=0&&p[0]<=800&&p[1]>=0&&p[1]<=460))'));
run("modules.calendar.action('cal-prev');modules.calendar.action('cal-next')");assert.equal(run('calMonth'),2);
for (const f of ['index.html','tokens.css','components.css','materials.css','animations.css','modules/modules.css','assets/mark.svg','assets/basin-map.svg','assets/paper-grain.svg'])assert(fs.existsSync(path.join(root,f)));
console.log('PASS: 9 module render contracts; vector draw, undo and redo, draft history, transforms and bounds; calendar navigation; local assets.');
