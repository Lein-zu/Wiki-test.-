# Dead code inventory

This is a suspicion register. The archaeology did **not** delete code. “Dead” means no runtime reachability was demonstrated in the audited tree, not necessarily unwanted.

| Candidate | Status | Evidence / recommendation |
|---|---|---|
| Root `/index.html` and root README browser prototype | **Confirmed separate from desktop runtime; not confirmed obsolete** | Root README calls it v0.1; desktop mounts `rust-app/src/main.rs` and Tauri loads Trunk output. `AGENTS.md` explicitly says preserve the root prototype. Keep as historical visual reference unless project owner chooses otherwise. |
| Experimental standalone prototype (`design/prototype/*`) | **Not present on main; active artifact in prototype branches** | `prototype-v2` and `prototype-qa` contain HTML/CSS/JS modules and screenshot sets. No path from Tauri build to this directory observed. It is not dead within those branches; it is an isolated prototype without proven backend integration. |
| Meridian / Sage material systems and Windows Mica files | **Not present on main; active alternative implementations in design branches** | `windows-native-mica` and `prototype-sage` include different implementations and tests. Do not label either obsolete from main; resolve branch adoption first. |
| `rust-app/core/src/metadata_json.rs` | **Unclear** | Private module is declared from `core/src/lib.rs:10`; likely serializer/helpers. Not dead by declaration alone; inspect references before any cleanup. |
| `rust-app/core/src/sample.rs` | **Reachable** | `core/src/lib.rs:11–12` storage-gates module; workspace imports sample and calls open/copies. Not dead. |
| Ignored vector benchmarks / scale workloads | **Dormant by design** | `AUDIT.md` gives explicit `--ignored` benchmark commands. Their normal omission is intentional to avoid routine cost, not dead implementation. |
| Test-only Tauri invoke handlers in `commands.rs` | **Test harness, not production entry points** | Multiple `generate_handler!` blocks inside tests support mocks. Their absence from production registry is intentional; do not report as unreachable product commands. |

## Safe cleanup conclusion

No confirmed obsolete implementation in current main was established. Root prototype is explicitly preserved by project instructions. All other candidates need consumer/reference checks or a branch adoption decision before removal.
