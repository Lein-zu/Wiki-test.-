"""LF06-009/040. Run at repository root before publishing an experimental ref."""
from pathlib import Path

def check():
    for name in ("AGENTS.md", "index.html", "rust-app/Cargo.toml", "rust-app/Cargo.lock",
                 "rust-app/src/ui.rs", "rust-app/src-tauri/src/main.rs", "rust-app/core/src/store.rs",
                 "design/prototype/index.html", "design/phase03/lab/icons.rs", "design/phase03/lab/kit.rs",
                 *("docs/qa/" + f for f in ("TECHNICAL_AUDIT.md", "VISUAL_VERIFICATION.md",
                    "FUNCTIONAL_TEST_REPORT.md", "REGRESSION_REPORT.md", "TEST_RESULTS.csv",
                    "PERF_REPORT.md", "STRESS_REPORT.md", "ENDURANCE_REPORT.md"))):
        if not Path(name).is_file():
            raise SystemExit("Incomplete release tree at " + name)
    for name in ("desktop", "phase04", "phase05"):
        workflow = Path(".github/workflows", name + ".yml").read_text()
        for line in workflow.splitlines():
            if line.strip().startswith("paths:"):
                for f in ("kit", "icons"):
                    if f"design/phase03/lab/{f}.rs" not in line:
                        raise SystemExit(f"{name} misses {f}.rs")
        if "paths:" not in workflow:
            raise SystemExit("Check workflow trigger policy for " + name)
    print("Release inputs, QA history and shared kit triggers present")

if __name__ == "__main__":
    check()
