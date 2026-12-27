"""Validate and hash the exact production package that will be smoke tested."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import struct
import subprocess

from payload_contract import verify

ROOT = Path(__file__).resolve().parents[2]
os.chdir(ROOT)
assert os.environ["GITHUB_REF"] == "refs/heads/design/prototype-sage"
package = Path("phase07-package")
evidence = Path("phase07-evidence")
package.mkdir(exist_ok=True)
evidence.mkdir(exist_ok=True)

def check_pe64(path):
    with path.open("rb") as f:
        assert f.read(2) == b"MZ", path
        f.seek(0x3c)
        offset, = struct.unpack("<I", f.read(4))
        f.seek(offset)
        assert f.read(4) == b"PE\0\0", path
        machine, = struct.unpack("<H", f.read(2))
        assert machine == 0x8664, (path, hex(machine))

def sha(path):
    return hashlib.file_digest(path.open("rb"), "sha256").hexdigest()

def output(*args):
    return subprocess.check_output(args, text=True).strip()

source = output("git", "rev-parse", "HEAD")
assert source == os.environ["GITHUB_SHA"]
config = json.loads(Path("rust-app/src-tauri/tauri.conf.json").read_text())
assert config["productName"] == "Loreforge"
assert config["identifier"] == "com.loreforge.desktop"
assert config["bundle"]["active"]
assert config["build"]["beforeBuildCommand"] == "trunk build --release --locked"
assert config["build"]["frontendDist"] == "../dist"
dist = Path("rust-app/dist")
assert (dist / "index.html").is_file()
assert list(dist.glob("*.wasm")) and list(dist.glob("*.js"))
assets = {}
for src in Path("rust-app/assets").rglob("*"):
    if src.is_file():
        rel = src.relative_to("rust-app")
        dest = dist / rel
        assert dest.is_file() and sha(src) == sha(dest), rel
        assets[rel.as_posix()] = sha(dest)
assert "assets/phase05/LIQUIDGLASS-LICENSE.txt" in assets
target = Path(os.environ["CARGO_TARGET_DIR"]) / "release"
check_pe64(target / "loreforge.exe")
installers = list((target / "bundle/nsis").glob("*.exe"))
assert len(installers) == 1, installers
installer = installers[0]
# The recipe identifies the exact binary sent to makensis. Archive extraction
# independently checks the embedded bytes, before any installation.
recipes = list((target / "nsis").rglob("installer.nsi"))
assert len(recipes) == 1, recipes
recipe = recipes[0].read_text(encoding="utf-8-sig")
match = re.search(r'^!define MAINBINARYSRCPATH "([^"]+)"', recipe, re.MULTILINE)
assert match, "NSIS main binary source missing"
payload_source = Path(match.group(1))
assert payload_source.is_file(), str(payload_source)
check_pe64(payload_source)
archive_root = Path(os.environ["RUNNER_TEMP"]) / "phase07-extracted-payload"
archive_root.mkdir(exist_ok=False)
sevenzip = shutil.which("7z") or str(Path(os.environ["ProgramFiles"]) / "7-Zip" / "7z.exe")
subprocess.run([sevenzip, "x", "-y", f"-o{archive_root}", str(installer)], check=True)
embedded = list(archive_root.rglob("loreforge.exe"))
assert len(embedded) == 1, embedded
check_pe64(embedded[0])
payload_info = dict(compiled_path=str(target / "loreforge.exe"),
                    compiled_bytes=(target / "loreforge.exe").stat().st_size,
                    compiled_sha256=sha(target / "loreforge.exe"),
                    nsis_source=str(payload_source), nsis_source_bytes=payload_source.stat().st_size,
                    nsis_source_sha256=sha(payload_source),
                    embedded_bytes=embedded[0].stat().st_size, embedded_sha256=sha(embedded[0]))
(evidence / "payload-integrity.json").write_text(json.dumps(payload_info, indent=2), encoding="utf-8")
print(json.dumps(payload_info, indent=2), flush=True)
assert payload_info["compiled_sha256"] == payload_info["nsis_source_sha256"], "NSIS recipe input differs from restored compiled binary"
# Upstream Tauri 2.13.1 temporarily changes precisely one bundle marker when
# creating NSIS, then restores the original executable. Independently require
# byte-for-byte equality to the compiled image with only that known patch.
payload_info.update(verify(payload_source.read_bytes(), embedded[0].read_bytes()))
assert payload_info["expected_payload_sha256"] == payload_info["embedded_sha256"]
(evidence / "payload-integrity.json").write_text(json.dumps(payload_info, indent=2), encoding="utf-8")
print(json.dumps(payload_info, indent=2), flush=True)
assert "x64" in installer.name.lower(), installer.name
# NSIS may use a 32-bit bootstrapper to install the validated x64 binary.
version = config["version"]
assert version in installer.name, installer.name
dest = package / installer.name
shutil.copy2(installer, dest)
digest = sha(dest)
(package / "SHA256SUMS.txt").write_text(f"{digest}  {dest.name}\n", encoding="ascii")
info = dict(source_commit=source, branch=os.environ["GITHUB_REF_NAME"],
            run_id=os.environ["GITHUB_RUN_ID"], run_attempt=os.environ["GITHUB_RUN_ATTEMPT"],
            runner=os.environ.get("RUNNER_OS"), image=os.environ.get("ImageOS"),
            image_version=os.environ.get("ImageVersion"), os=platform.platform(),
            machine=platform.machine(), rust=output("rustc", "-vV"),
            cargo=output("cargo", "--version"), trunk=output("trunk", "--version"),
            tauri=output("cargo", "tauri", "--version"), product=config["productName"],
            identifier=config["identifier"], version=version, target="x86_64-pc-windows-msvc",
            lock_sha256=sha(Path("rust-app/Cargo.lock")), installer=dest.name,
            bytes=dest.stat().st_size, sha256=digest,
            executable_sha256=payload_info["embedded_sha256"], executable_bytes=payload_info["embedded_bytes"],
            payload_integrity=payload_info,
            assets=assets, trunk_archive_sha256=os.environ.get("TRUNK_ARCHIVE_SHA256"),
            tauri_archive_sha256=os.environ.get("TAURI_ARCHIVE_SHA256"), webview_install_mode="downloadBootstrapper (if runtime missing)",
            install_mode="currentUser", signing="unsigned (no signing credentials supplied)")
(package / "build-manifest.json").write_text(json.dumps(info, indent=2), encoding="utf-8")
(evidence / "build-manifest.json").write_text(json.dumps(info, indent=2), encoding="utf-8")
print(json.dumps(info, indent=2), flush=True)
