mod api;
mod atlas_ui;
mod ui;

fn main() {
    leptos::mount::mount_to_body(ui::App);
}
