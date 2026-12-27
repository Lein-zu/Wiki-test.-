#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod close;
mod commands;
mod materials;

use std::sync::{Arc, Mutex};

use loreforge_core::workspace::Workspaces;
use tauri::Manager;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(close::Guard::default())
        .on_window_event(close::on_event)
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
            close::confirm_close,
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
