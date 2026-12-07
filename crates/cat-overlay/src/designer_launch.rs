//! Launching the Cat Designer process next to the overlay.

#[allow(unused_imports)]
use super::*;

pub(crate) fn spawn_designer_binary(pipe_name: &str) -> Option<u32> {
    let exe = std::env::current_exe().ok()?;
    let designer_exe = exe.with_file_name("cat-designer.exe");
    if !designer_exe.exists() {
        return None;
    }
    // Pass pipe name via inherited environment variable (NEVER CLI args!)
    let child = Command::new(designer_exe)
        .env("DESKTOP_CAT_IPC_PIPE", pipe_name)
        .spawn()
        .ok()?;
    Some(child.id())
}

pub(crate) fn spawn_designer_focus_helper() {
    if let Ok(exe) = std::env::current_exe() {
        let designer_exe = exe.with_file_name("cat-designer.exe");
        if designer_exe.exists() {
            let _ = Command::new(designer_exe).spawn();
        }
    }
}
