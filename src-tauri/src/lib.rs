mod commands;
mod error;
mod file_scanner;
mod hasher;
mod task_manager;

use commands::{cancel_hashing, export_manifest, get_runtime_info, scan_paths, start_hashing};
use task_manager::TaskManager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .manage(TaskManager::new())
        .invoke_handler(tauri::generate_handler![
            get_runtime_info,
            scan_paths,
            start_hashing,
            cancel_hashing,
            export_manifest
        ])
        .run(tauri::generate_context!());

    if let Err(error) = result {
        eprintln!("智验助手启动失败：{error}");
    }
}
