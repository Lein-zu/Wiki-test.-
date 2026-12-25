mod api;
mod atlas_ui;
mod chronology_ui;
mod ui;
mod presentation;

fn main() {
    leptos::mount::mount_to_body(ui::App);
}
