//! LogConvert Tauri Desktop Application

use logconvert_core::{self as core};
use tauri::{command, Manager, State};
use std::path::PathBuf;

#[command]
async fn probe_video(path: String) -> Result<core::metadata::VideoMetadata, String> {
    core::probe(&PathBuf::from(path)).map_err(|e| e.to_string())
}

#[command]
async fn convert_video(pipeline: core::pipeline::ConversionPipeline) -> Result<core::pipeline::ConversionResult, String> {
    core::pipeline::convert(pipeline).map_err(|e| e.to_string())
}

#[command]
async fn export_lut(lut: core::lut::Lut3D, path: String) -> Result<(), String> {
    let cube_data = core::lut_parser::to_cube(&lut);
    std::fs::write(&path, cube_data).map_err(|e| e.to_string())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            probe_video,
            convert_video,
            export_lut,
        ])
        .setup(|app| {
            #[cfg(debug_assertions)]
            {
                let window = app.get_webview_window("main").unwrap();
                window.open_devtools();
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}