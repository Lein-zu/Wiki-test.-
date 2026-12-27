# Loreforge contributor handoff

Preserve root index.html as v0.1 reference. Rust implementation lives in rust-app/. Read rust-app/README.md before changes.

Core requirements: offline-first, Rust application logic, Tauri 2 + Leptos, Markdown and structured portable files as source of truth, disposable SQLite index. Keep private lore in a separate private repository; no secrets in commits. ChatGPT integration initially through GitHub file operations, eventually a scoped MCP adapter. No paid API dependency. Prefer small testable changes and explicit conflict handling; do not silently overwrite or force-push user lore.

First review: make the scaffold compile, add CI, validate Tauri IPC and store tests, then improve workspace selection and Git synchronization. Report build/test evidence and remaining limitations. Do not claim untested functionality works. Preserve user files and the legacy prototype.