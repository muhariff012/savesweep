//! SaveSweep shell (Tauri v2). The Android popup engine is native Kotlin
//! in android-native/; this layer only exposes the app version. There is
//! no script for the user to copy, and no password, cookie, token, or
//! network access here.

#[tauri::command]
fn app_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![app_version])
        .run(tauri::generate_context!())
        .expect("error while running SaveSweep");
}
