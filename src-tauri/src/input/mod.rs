use crate::core::Runtime;
use std::sync::Arc;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;
pub fn start(runtime: Arc<Runtime>) {
    std::thread::Builder::new()
        .name("keyboard-listener".into())
        .spawn(move || {
            #[cfg(target_os = "macos")]
            macos::run(runtime);
            #[cfg(target_os = "windows")]
            windows::run(runtime);
            #[cfg(target_os = "linux")]
            linux::run(runtime);
        })
        .expect("Could not start keyboard listener");
}
pub fn request_permission() -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        macos::request_permission();
    }
    Ok(())
}
