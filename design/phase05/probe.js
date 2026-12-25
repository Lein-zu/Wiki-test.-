import {attachLens} from './optics/lens.js';
const target = document.getElementById('test');
const destroy = attachLens(target, target.offsetWidth, target.offsetHeight);
target.onclick = () => { destroy(); destroy(); };
