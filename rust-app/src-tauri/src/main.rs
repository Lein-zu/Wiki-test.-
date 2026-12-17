#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod store;
use std::sync::Mutex;
use tauri::{Manager, State};
use store::{Store, Article};

#[tauri::command]
fn list_articles(state: State<'_, Mutex<Store>>, query: String) -> Result<Vec<Article>, String> {
    state.lock().map_err(|e| e.to_string())?.search(&query)
}
#[tauri::command]
fn save_article(state: State<'_, Mutex<Store>>, article: Article, expected: Option<String>) -> Result<(), String> {
    state.lock().map_err(|e| e.to_string())?.save(article, expected)
}
#[tauri::command]
fn refresh(state: State<'_, Mutex<Store>>) -> Result<(), String> {
    state.lock().map_err(|e| e.to_string())?.reindex()
}
fn main() {
    tauri::Builder::default().setup(|app| {
        let root = app.path().app_data_dir()?;
        let store = Store::new(root.join("world"), root.join("index.sqlite"))
            .map_err(std::io::Error::other)?;
        app.manage(Mutex::new(store));
        Ok(())
    }).invoke_handler(tauri::generate_handler![list_articles, save_article, refresh])
      .run(tauri::generate_context!()).expect("failed to start Loreforge");
}
