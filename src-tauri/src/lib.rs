//! SaveSweep desktop/mobile shell (Tauri v2). All logic lives in savesweep-core;
//! this layer only exposes one command: build the session script.
//! No password, cookie, token, or network access here.

use savesweep_core::{build_script, Language, Settings};

#[tauri::command]
fn generate_script(
    limit: usize,
    delay_min_ms: u64,
    delay_max_ms: u64,
    dry_run: bool,
    lang: String,
) -> Result<String, String> {
    let settings = Settings {
        limit,
        delay_min_ms,
        delay_max_ms,
        dry_run,
        language: Language::from_code(&lang),
    };
    settings.validate()?;
    Ok(build_script(&settings))
}

#[tauri::command]
fn app_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![generate_script, app_version])
        .run(tauri::generate_context!())
        .expect("error while running SaveSweep");
}
