// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

mod models;
mod service;
mod commands;

use commands::rss_command::get_rss_url;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(
            tauri::generate_handler![
                get_rss_url,
            ]
        )
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}