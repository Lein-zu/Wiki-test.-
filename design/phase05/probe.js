import {attachLens} from '../../rust-app/assets/phase05/lens.js';
const target = document.getElementById('test');
const destroy = attachLens(target, target.offsetWidth, target.offsetHeight);
target.onclick = () => { destroy(); destroy(); };
