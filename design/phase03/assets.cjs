// Build-time extraction only. The reference scripts never run in the lab.
const fs = require('node:fs');
const root = 'design/prototype/';
const out = process.argv[2];
const common = fs.readFileSync(root+'modules/common.js','utf8');
const icons = [...common.split('const icon=')[0].matchAll(/(?:'([\w-]+)'|(\w+)):'([^']+)'/g)];
const compass = common.match(/const compass=\(\)=>'.*?(<svg.*?<\/svg>)/)[1];
if (icons.length < 30 || !compass) throw Error('Check icon library');
fs.writeFileSync(out+'/icons.rs', [
 'fn glyph(key:&str)-> &\'static str { match key {',
 ...icons.map(([,a,b,path])=>JSON.stringify(a||b)+' => r##"'+path+'"##,'),
 '_ => panic!("unknown icon: {key}") }}',
 'const COMPASS:&str = r##"'+compass+'"##;'
].join('\n'));
const html = fs.readFileSync(root+'index.html','utf8').split('<body>')[0];
fs.writeFileSync(out+'/index.html',html+'<body><script type="module">import init from "./phase03.js";await init();await import("./host.js");</script></body></html>');
