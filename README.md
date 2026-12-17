# Loreforge

The [Rust desktop app](rust-app/README.md) is the active implementation. It stores portable Markdown, builds a disposable SQLite index and can sync with a separate private GitHub lore repository. The [interactive atlas](rust-app/ATLAS.md) adds tiled PNG maps, editable territories and historical borders. See the [engineering audit](rust-app/AUDIT.md) for verification and release status.

## Browser prototype v0.1

A dependency-free, local-first worldbuilding wiki and image atlas. Open index.html in a modern browser, or run `python -m http.server 8000 --bind 127.0.0.1` from this folder and visit http://localhost:8000.

Features: create/edit/delete articles, basic Markdown rendering, [[wikilinks]], backlinks, text search, Markdown import/export, local revision history (body restoration), map image and linked markers, JSON backup/restore.

Storage: browser localStorage, not a server database. Export backups regularly. Different browsers/devices do not synchronize. No authentication, Git synchronization, advanced Markdown, territory polygons, or server-side persistence yet. Do not expose a server containing private backups. Only sample content is included. For Git versioning, export Markdown and backups to a private repository manually. Never commit private lore to a public repository. No network or AI API is required.
