mod api;
mod atlas_ui;
mod chronology_ui;
pub mod material;
mod panels;
mod ui;
mod workbench;

fn main() {
    leptos::mount::mount_to_body(ui::App);
}
