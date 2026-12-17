#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;

use std::sync::{Arc, Mutex};

use loreforge_core::workspace::Workspaces;
use tauri::Manager;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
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
            commands::workspace,
            commands::choose_workspace,
            commands::default_workspace,
            commands::refresh,
            commands::list_articles,
            commands::open_article,
            commands::backlinks,
            commands::save_article,
            commands::history,
            commands::revision,
            commands::commit_articles,
            commands::sync,
        ])
        .run(tauri::generate_context!())
        .expect("failed to start Loreforge");
}
