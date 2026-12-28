"""Real NSIS install/launch/uninstall smoke on disposable GitHub-hosted Windows.
No actual user data, no real Git remotes. Fail closed; do not publish a failed package.
"""
import hashlib
import json
import os
from pathlib import Path
import platform
import socket
import subprocess
import sys
import time
import urllib.request

import psutil
from playwright.sync_api import sync_playwright

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "rust-app" / "tests"))
from vector_acceptance import acceptance

assert os.environ.get("GITHUB_ACTIONS") == "true"
assert os.environ.get("RUNNER_ENVIRONMENT") == "github-hosted"
assert platform.system() == "Windows"
root = Path(os.environ["RUNNER_TEMP"]) / "phase07-loreforge-disposable"
root.mkdir(exist_ok=False)
data = Path(os.environ["APPDATA"]) / "com.loreforge.desktop"
assert not data.exists(), f"Refusing to touch an existing app-data folder: {data}"
install_dir = root / "install"
external = root / "external-world" / "articles" / "sentinel.md"
default = data / "world" / "articles" / "phase07-preserved.md"
created = default.with_name("phase07-saved.md")
external.parent.mkdir(parents=True)
default.parent.mkdir(parents=True)
default.write_bytes(b"# Previous workspace\n\nPhase 07 pre-install data.\n")
external.write_bytes(b"# External workspace\n\nDo not remove.\n")
known = {default: default.read_bytes(), external: external.read_bytes()}
out = Path("phase07-evidence")
out.mkdir(exist_ok=True)
package = Path("phase07-package")
manifest = json.loads((package / "build-manifest.json").read_text(encoding="utf-8"))
installer = (package / manifest["installer"]).resolve()
assert hashlib.file_digest(installer.open("rb"), "sha256").hexdigest() == manifest["sha256"]
result = {"source_commit": manifest["source_commit"], "os": platform.platform(),
          "fixture": "disposable default and external workspace sentinels", "steps": []}

def record(name, **details):
    result["steps"].append(dict(case=name, status="pass", **details))
    (out / "smoke.json").write_text(json.dumps(result, indent=2), encoding="utf-8")
    print(name, details, flush=True)

def preserved():
    for path, contents in known.items():
        assert path.is_file() and path.read_bytes() == contents, str(path)

def wait_until(predicate, timeout, message):
    end = time.monotonic() + timeout
    while time.monotonic() < end:
        if predicate():
            return
        time.sleep(.2)
    raise TimeoutError(message)

exe = install_dir / "loreforge.exe"
def install(cycle):
    subprocess.run([str(installer), "/S", f"/D={install_dir}"], check=True, timeout=180)
    observations = []
    def payload_ready():
        try:
            size = exe.stat().st_size
            with exe.open("rb") as stream:
                actual = hashlib.file_digest(stream, "sha256").hexdigest()
            entry = {"bytes": size, "sha256": actual}
        except OSError as exc:
            entry = {"error": str(exc)}
        if not observations or entry != observations[-1]:
            observations.append(entry)
            (out / f"installed-payload-{cycle}.json").write_text(json.dumps(observations, indent=2), encoding="utf-8")
        return entry.get("sha256") == manifest["executable_sha256"] and entry.get("bytes") == manifest["executable_bytes"]
    # Some NSIS bootstrap paths return before extraction finishes. Do not
    # confuse a transient partial file with a divergent final executable.
    wait_until(payload_ready, 30, "Installed executable never matched independently extracted NSIS payload")
    actual = observations[-1]["sha256"]
    preserved()
    record(f"07-INSTALL-{cycle}", installed_executable_sha256=actual,
           preserved_files=len(known))

def launch(cycle):
    profile = root / f"webview-profile-{cycle}"
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        port = s.getsockname()[1]
    endpoint = f"http://127.0.0.1:{port}"
    env = dict(os.environ, WEBVIEW2_USER_DATA_FOLDER=str(profile),
               WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=f"--remote-debugging-port={port} --remote-debugging-address=127.0.0.1")
    start = time.monotonic()
    app = subprocess.Popen([str(exe)], env=env)
    def cdp_ready():
        assert app.poll() is None, f"Application exited {app.returncode}"
        try:
            with urllib.request.urlopen(endpoint + "/json/list", timeout=.4) as response:
                return any("tauri.localhost" in p["url"] for p in json.load(response))
        except OSError:
            return False
    try:
        wait_until(cdp_ready, 60, "No Tauri WebView2 target")
        with sync_playwright() as pw:
            cdp = pw.chromium.connect_over_cdp(endpoint)
            ctx = cdp.contexts[0]
            page = ctx.pages[0] if ctx.pages else ctx.wait_for_event("page", timeout=15000)
            page.set_default_timeout(20000)
            errors = []
            denied = []
            page.on("pageerror", lambda e: errors.append(str(e)))
            def route_request(route):
                from urllib.parse import urlparse
                url = urlparse(route.request.url)
                if url.scheme in ("http", "https", "ws", "wss") and url.hostname not in ("tauri.localhost", "ipc.localhost", "asset.localhost", "127.0.0.1", "localhost"):
                    denied.append(route.request.url)
                    route.abort()
                else:
                    route.continue_()
            # Deny external web requests during a clean reload and IPC operations.
            # This is a page-level network restriction, not a disconnected OS.
            ctx.route("**/*", route_request)
            page.wait_for_url("**://tauri.localhost/**", timeout=30000)
            page.reload(wait_until="domcontentloaded")
            page.locator('#app[data-close-pending="false"]').wait_for(state="attached")
            page.locator(".modulebar").wait_for(state="visible")
            page.locator("html[data-backdrop]").wait_for(state="attached")
            assert page.locator(".brand strong").inner_text() == "Loreforge"
            mode = page.locator("html").get_attribute("data-backdrop")
            assert mode in ("opaque", "disabled", "mica"), mode
            ua = page.evaluate("navigator.userAgent")
            assert "Edg/" in ua, ua
            processes = [p.name() for p in psutil.Process(app.pid).children(recursive=True)]
            assert any("webview2" in p.lower() for p in processes), processes
            info = page.evaluate("async () => (await window.__TAURI__.core.invoke('workspace'))[0]")
            assert info["is_default"], info
            generation = info["generation"]
            assert page.evaluate("""async ({generation}) => (await window.__TAURI__.core.invoke('list_articles', {generation,query:'Phase 07 pre-install data'})).includes('phase07-preserved')""", {"generation": generation})
            saved_body = "# Saved during installer smoke\n\nPhase 07 native IPC.\n"
            if cycle == 1:
                page.evaluate("""async ({generation,body}) => await window.__TAURI__.core.invoke('save_article',{generation,article:{id:'phase07-saved',body},expected:null})""", {"generation": generation, "body": saved_body})
                assert created.read_bytes() == saved_body.encode()
                known[created] = saved_body.encode()
            article = page.evaluate("""async ({generation}) => await window.__TAURI__.core.invoke('open_article',{generation,id:'phase07-saved'})""", {"generation": generation})
            assert article["body"] == saved_body, article
            for selector in ("assets/mark.svg", "assets/paper-grain.svg", "assets/basin-map.svg", "assets/phase05/materials.js", "assets/phase05/lens.js", "assets/phase05/lens-map.js"):
                assert page.evaluate("async path => (await fetch(path)).ok", selector), selector
            if cycle == 1:
                try:
                    acceptance(page, evidence=out)
                except Exception:
                    page.screenshot(path=out / "vector-acceptance-failure.png")
                    raise
                record("07-VECTOR-ACCEPTANCE", defects=["LFMA-001", "LFMA-002", "LFMA-003"])
            page.screenshot(path=out / f"installed-{cycle}.png")
            assert not errors, errors
            assert not denied, denied
            preserved()
            record(f"07-START-IPC-{cycle}", mode=mode, user_agent=ua, processes=processes,
                   startup_and_reload_ms=round((time.monotonic()-start)*1000),
                   external_web_requests=denied, page_errors=errors,
                   workspace_files=len(known))
            page.locator('#app[data-close-pending="false"]').wait_for(state="attached")
            cdp.close()
        assert app.poll() is None, "App quit before requested shutdown"
        subprocess.run(["powershell", "-NoProfile", "-Command",
            f"if (!(Get-Process -Id {app.pid}).CloseMainWindow()) {{ exit 1 }}"], check=True)
        assert app.wait(timeout=15) == 0, "Clean WM_CLOSE failed"
        preserved()
        record(f"07-SHUTDOWN-{cycle}", exit_code=app.returncode, preserved_files=len(known))
    finally:
        if app.poll() is None:
            subprocess.run(["taskkill", "/PID", str(app.pid), "/T", "/F"], check=False)

def uninstall(cycle):
    candidates = list(install_dir.glob("*uninstall*.exe"))
    assert len(candidates) == 1, candidates
    subprocess.run([str(candidates[0]), "/S", f"_?={install_dir}"], check=True, timeout=120)
    wait_until(lambda: not exe.exists(), 30, "Uninstall left application binary installed")
    preserved()
    record(f"07-UNINSTALL-{cycle}", removed_binary=True, preserved_files=len(known))

try:
    for cycle in (1, 2):
        install(cycle)
        launch(cycle)
        uninstall(cycle)
    result["status"] = "pass"
except BaseException as e:
    result["status"] = "fail"
    result["error"] = repr(e)
    raise
finally:
    (out / "smoke.json").write_text(json.dumps(result, indent=2), encoding="utf-8")
