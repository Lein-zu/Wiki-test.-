#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod materials;

use std::sync::{Arc, Mutex};

use loreforge_core::workspace::Workspaces;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{Manager, WindowEvent};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};

struct CloseGuard {
    pending: AtomicBool,
    prompting: AtomicBool,
}

// Independent of the workspace mutex: the window must stay responsive during Git I/O.
#[tauri::command]
fn editor_pending(guard: tauri::State<'_, CloseGuard>, pending: bool) {
    guard.pending.store(pending, Ordering::Release);
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(CloseGuard {
            pending: AtomicBool::new(true),
            prompting: AtomicBool::new(false),
        })
        .on_window_event(|window, event| {
            let WindowEvent::CloseRequested { api, .. } = event else { return };
            let guard = window.state::<CloseGuard>();
            if !guard.pending.load(Ordering::Acquire) {
                return;
            }
            api.prevent_close();
            if guard.prompting.swap(true, Ordering::AcqRel) {
                return;
            }
            let target = window.clone();
            window.dialog()
                .message("There are unsaved edits or an operation in progress. Closing now may lose work.")
                .title("Close Loreforge?")
                .parent(window)
                .buttons(MessageDialogButtons::OkCancelCustom("Close anyway".into(), "Keep working".into()))
                .show(move |close| {
                    target.state::<CloseGuard>().prompting.store(false, Ordering::Release);
                    if close {
                        let _ = target.destroy();
                    }
                });
        })
        .setup(|app| {
            let root = app.path().app_data_dir()?;
            let (workspaces, warning) = Workspaces::open(&root).map_err(std::io::Error::other)?;
            app.manage(Arc::new(Mutex::new(commands::Desktop {
                workspaces,
                warning,
            })));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            editor_pending,
            materials::configure_materials,
            commands::workspace,
            commands::choose_workspace,
            commands::default_workspace,
            commands::sample_workspace,
            commands::leave_sample,
            commands::refresh,
            commands::list_articles,
            commands::open_article,
            commands::backlinks,
            commands::article_catalog,
            commands::metadata_index,
            commands::edit_metadata_registry,
            commands::bulk_tags,
            commands::rename_article,
            commands::save_article,
            commands::history,
            commands::revision,
            commands::commit_articles,
            commands::sync,
            commands::atlas_maps,
            commands::atlas_vector,
            commands::atlas_targets,
            commands::atlas_vector_file,
            commands::atlas_vector_sketch,
            commands::atlas_open,
            commands::atlas_import,
            commands::atlas_edit,
            commands::atlas_action,
            commands::atlas_delete,
            commands::atlas_tile,
            commands::atlas_links,
            commands::atlas_article_slug,
            commands::atlas_bind_article,
            commands::commit_atlas,
            commands::chronology_open,
            commands::chronology_edit,
            commands::chronology_action,
            commands::commit_chronology,
        ])
        .run(tauri::generate_context!())
        .expect("failed to start Loreforge");
}
