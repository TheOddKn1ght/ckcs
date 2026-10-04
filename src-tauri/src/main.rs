#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod app;
#[cfg(target_os = "macos")]
mod appearance;
mod audio;
mod core;
mod input;
mod settings;
fn main() {
    app::run();
}
