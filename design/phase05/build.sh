#!/usr/bin/env bash
# Build the preceding production revision and this one with the same release flags.
set -euo pipefail
root=$PWD
for variant in before after; do
  if [[ $variant == before ]]; then
    cd "$root/baseline"
    mkdir -p "$root/rust-app/target"
    ln -s "$root/rust-app/target" rust-app/target
  else
    cd "$root"
  fi
  # Both checkouts have the same package names. Rebuild their local crates.
  find rust-app/src rust-app/core/src -name '*.rs' -exec touch {} +
  bash design/phase04/build.sh
  cp "$root/design/phase05/ready.js" rust-app/dist/
  python - <<'PY'
from pathlib import Path
p = Path('rust-app/dist/index.html')
script = 'import init from "./loreforge-ui.js";await init();'
assert script in p.read_text()
p.with_name('startup.js').write_text(script)
p.write_text(p.read_text().replace('<script type="module">'+script+'</script>',
    '<script src="ready.js"></script><script type="module" src="startup.js"></script>'))
PY
  mkdir -p "$root/paired"
  cp -R rust-app/dist "$root/paired/$variant"
done
