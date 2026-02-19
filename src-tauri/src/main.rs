// main.rs
#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

use tauri::{Manager, WindowEvent};
use tauri_plugin_shell;

fn main() {
  tauri::Builder::default()
    .plugin(tauri_plugin_shell::init())
    .setup(|app| {
      let window = app.get_window("main").unwrap();
      window.on_window_event(|event| match event {
        WindowEvent::CloseRequested { api, .. } => api.prevent_default(),
        _ => {}
      });
      Ok(())
    })
    .invoke_handler(tauri::generate_handler![fetch, send_message, start_voice_record, stop_voice_record, play_tts, upload_file])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}

#[tauri::command]
async fn fetch(url: String) -> String {
  // Use reqwest or similar to fetch
  "Mock response".to_string()
}

#[tauri::command]
async fn send_message(msg: String) {
  // Send to VPS
}

#[tauri::command]
async fn start_voice_record() {
  // Start mic
}

#[tauri::command]
async fn stop_voice_record() {
  // Stop and transcribe
}

#[tauri::command]
async fn play_tts(text: String) {
  // Play audio
}

#[tauri::command]
async fn upload_file(path: String) {
  // Upload to VPS
}