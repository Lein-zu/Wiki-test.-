# Phase 06B · Rendered screenshot catalogue

Evidence is from actual rendered production WASM and the approved HTML prototype. All images are fictional fixture data or the disposable CI runner workspace. No private user data. All originals are revision-pinned artifacts and verified ZIP digests. The directory contains reduced side-by-side review images because committing every lossless reference, production and diff PNG would duplicate tens of MiB of archived material. Normal review pairs are downsampled equally on both sides to at most 1000 px width per panel, no aspect distortion; 900 px pairs retain full panel dimensions. The header and separator are editorial annotations. WebP quality 88 (supplementary images 90); use the original PNGs for pixel measurements.

## Baseline pairs

Left = approved prototype; right = actual application at a0eada708b80b14fc5a0c88c378c30561f170006. These are **before** the isolated correction.

| Module | 1440×900 | 1120×760 | 900×640 | 1440×900 concentration |
|---|---|---|---|---|
| Wiki | [pair](wiki-1440.webp) | [pair](wiki-1120.webp) | [pair](wiki-900.webp) | [pair](wiki-1440-concentration.webp) |
| Atlas | [pair](atlas-1440.webp) | [pair](atlas-1120.webp) | [pair](atlas-900.webp) | [pair](atlas-1440-concentration.webp) |
| Vector | [pair](vector-1440.webp) | [pair](vector-1120.webp) | [pair](vector-900.webp) | [pair](vector-1440-concentration.webp) |
| Timeline | [pair](timeline-1440.webp) | [pair](timeline-1120.webp) | [pair](timeline-900.webp) | [pair](timeline-1440-concentration.webp) |
| Calendars | [pair](calendar-1440.webp) | [pair](calendar-1120.webp) | [pair](calendar-900.webp) | [pair](calendar-1440-concentration.webp) |
| Workspace | [pair](workspace-1440.webp) | [pair](workspace-1120.webp) | [pair](workspace-900.webp) | [pair](workspace-1440-concentration.webp) |
| Settings | [pair](settings-1440.webp) | [pair](settings-1120.webp) | [pair](settings-900.webp) | [pair](settings-1440-concentration.webp) |
| Onboarding | [pair](onboarding-1440.webp) | [pair](onboarding-1120.webp) | [pair](onboarding-900.webp) | [pair](onboarding-1440-concentration.webp) |

[Wiki Commands focused search, 1440×900](wiki-1440-commands.webp).

## Fresh rendered correction (06c12336e12184c840e7c0e46efe98c82fcf7126)

| State | Reference / corrected production | Production before / after weekday crop (2× nearest neighbor for glyph inspection) |
|---|---|---|
| 1440×900 | [pair](calendar-1440-post.webp) | [crop](calendar-1440-weekday-retest.png) |
| 1120×760 | [pair](calendar-1120-post.webp) | [crop](calendar-1120-weekday-retest.png) |
| 900×640 | [pair](calendar-900-post.webp) | [crop](calendar-900-weekday-retest.png) |
| Concentration | [pair](calendar-1440-concentration-post.webp) | [crop](calendar-1440-concentration-weekday-retest.png) |

The 29 other fresh production images are pixel-identical to the baseline. All 33 reference PNGs were byte-identical. No further duplicated review pairs are necessary.

## Material supplements (different comparison, not the prototype)

| Evidence | Left / right | Bounds |
|---|---|---|
| [File menu](materials-menu-solid-v-glass.webp) | Solid / glass enabled, release Chromium | 1440×900, scale 1 |
| [Atlas instruments](materials-atlas-solid-v-glass.webp) | Solid / glass enabled, release Chromium | 1440×900, scale 1 |
| [Optics](optics-chromium-v-webview2.webp) | Chromium / WebView2 stripe-field probes (each internally compares the two optics controls) | 520×184, scale 1 |
| [Actual Tauri WebView2 onboarding](native-server-desktop-before-after.webp) | Phase 04 baseline / Phase 05 candidate, both opaque backdrop | 1028×749, scale 1 |
| [Actual Tauri WebView2 File menu](native-server-menu-before-after.webp) | Phase 04 baseline / Phase 05 candidate; latter shows limited glass | 1028×749, scale 1 |

The corresponding corrected-release Windows screenshots from [51864272048 / 17878822618](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51864272048/artifacts/17878822618) were verified and are pixel-identical for the after-desktop and after-menu files. Six corrected candidate launches also acknowledged opaque fallback. The Windows captures are of WebView content on Server 2022. They omit the OS composer/frame and do not establish Mica on Windows 11.

## Raw archives and reproducibility

| Actual archive | GitHub artifact | SHA-256 |
|---|---|---|
| Original 33 matched capture triplets, release client, report | [51722899049 / 17824655329](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51722899049/artifacts/17824655329) | 2ca9cdfe3e45946d3856c2c945bd4ca7c1a8982025d262a7432788ace9f9f7b5 |
| Fresh 33 matched capture triplets, corrected release | [51864271999 / 17879193403](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51864271999/artifacts/17879193403) | 8b01df787f78349a3871a45a4557ca8bd1da418793e8db7a611fbf19f87d9505 |
| Material comparisons | [51722899042 / 17824461127](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51722899042/artifacts/17824461127) | 9dccb697e98f4c8263a3fcd47b1a34944e9e2d08c328710caed31d0e65b75154 |
| Chromium optics | [51722899042 / 17824310680](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51722899042/artifacts/17824310680) | f45be157ee5aed0aa110f7dba0029dbe6d7138bd52871485605253cf2eb86201 |
| WebView2 optics | [51722899042 / 17823812661](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51722899042/artifacts/17823812661) | 950d6802e993af91af2961eb6f84c32ec97b1647fa9227ca82b3312b367ae271 |
| Corrected Windows host | [51864272048 / 17878822618](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51864272048/artifacts/17878822618) | f9d005dbd332db85b52007ffa10eca84368b18eb8389c0ed20146805e62e7419 |
| Actual Windows host | [51722899042 / 17824830183](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51722899042/artifacts/17824830183) | 2e29d272c0344a9c1c29f6a892e93270a7bab31b4190ecdea08a876fb8be1d5f |

Artifacts may expire. The committed pairs and [metrics.json](metrics.json) preserve the reviewed visual content, full raw image hashes, actual dimensions, per-case differences, before/after bounds, and reference equality. The full resolution raw evidence can be reproduced with the pinned source in a disposable checkout under the existing `.github/workflows/phase04.yml` build environment, including Rust 1.100.1, wasm32-unknown-unknown, pinned WASM tooling, Playwright 1.52/Pillow and installed Chromium. See `design/phase04/compare.py` and workflow for the exact bridge, fixture, build and capture commands. Do not add instrumentation to the shipped app. Confirm fonts, resolution, device scale, selected state, scroll, data, palette and fixture parity before comparing. Preserve future raw PNGs with run ID and SHA-256.

For an independent image check after extracting both archives into OLD and NEW, from each archive's root:

```sh
python - <<'PY'
from pathlib import Path
from PIL import Image, ImageChops
import json
root=Path("evidence")
report=json.loads((root/"phase04-report.json").read_text())
for case, r in report["captures"].items():
    a=Image.open(root/f"{case}-reference.png").convert("RGB")
    b=Image.open(root/f"{case}-production.png").convert("RGB")
    d=ImageChops.difference(a,b)
    assert a.size==b.size==(r["width"],r["height"])
    assert ImageChops.difference(d,Image.open(root/f"{case}-diff.png").convert("RGB")).getbbox() is None
    x,y,z=d.split()
    pixels=a.width*a.height-ImageChops.lighter(ImageChops.lighter(x,y),z).histogram()[0]
    assert pixels==r["changed_pixels"]
    print(case, round(100*pixels/(a.width*a.height),3), d.getbbox())
PY
```

Compare pre/post production instead of reference/production to verify the localized fix. The visual findings and limits are described in [VISUAL_VERIFICATION](../VISUAL_VERIFICATION.md).
