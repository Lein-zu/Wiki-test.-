"""Build a single HTML copy from the authoritative modular source (no dependencies)."""
import base64,re
from pathlib import Path
root=Path(__file__).resolve().parents[1]
src=(root/'index.html').read_text()
assets={p.relative_to(root).as_posix():'data:image/svg+xml;base64,'+base64.b64encode(p.read_bytes()).decode() for p in (root/'assets').glob('*.svg')}
def css(m):
 text=(root/m.group(1)).read_text()
 for k,v in assets.items():text=text.replace(k,v)
 return '<style>\n'+text+'\n</style>'
def js(m):
 text=(root/m.group(1)).read_text()
 for k,v in assets.items():text=text.replace(k,v)
 return '<script>\n'+text+'\n</script>'
src=re.sub(r'<link rel="stylesheet" href="([^"]+)">',css,src)
src=re.sub(r'<script src="([^"]+)"></script>',js,src)
for k,v in assets.items():src=src.replace(k,v)
(root.parent.parent/'Loreforge_Prototype.html').write_text(src)
