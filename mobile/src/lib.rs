// Ward's To Do for Android. The page is the same ui/index.html as the PC app; this
// side only reads and saves the list file, in a folder that Syncthing shares
// with the PC. Combining the phone's and the PC's changes is done by the same
// code as on the PC (src-tauri/src/listfile.rs).

#[allow(dead_code)] // the tray count and conflict check are only used on the PC
#[path = "../../src-tauri/src/listfile.rs"]
mod listfile;

use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::{Manager, State};
use tauri_plugin_opener::OpenerExt;

/// Where the list goes unless another folder is chosen: a "Wards To Do" folder on
/// the phone's own storage, which Syncthing can share.
const DEFAULT_FOLDER: &str = "/storage/emulated/0/Wards To Do";
/// The same folder from when the app was called "Do It". If the phone has it,
/// it stays in use, so the list and the Syncthing share carry on.
const OLD_DEFAULT_FOLDER: &str = "/storage/emulated/0/Do It";
const SETTINGS_FILE: &str = "settings.json";

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
struct Settings {
    /// Empty for the usual folder.
    list_folder: String,
}

/// The chosen folder, or the usual one: the old folder if it's there.
fn pick_folder(chosen: &str, old: &str, new: &str) -> String {
    if !chosen.is_empty() {
        chosen.into()
    } else if std::path::Path::new(old).is_dir() {
        old.into()
    } else {
        new.into()
    }
}

fn folder(chosen: &str) -> String {
    pick_folder(chosen, OLD_DEFAULT_FOLDER, DEFAULT_FOLDER)
}

struct AppState {
    /// The app's own private folder: settings and the backup copy.
    dir: PathBuf,
    settings: Mutex<Settings>,
}

impl AppState {
    fn list_dir(&self) -> PathBuf {
        PathBuf::from(folder(&self.settings.lock().unwrap().list_folder))
    }
}

/// Explains a file error in words, and what to do about it.
fn explain(dir: &std::path::Path, e: String) -> String {
    if e.contains("ermission denied") || e.contains("os error 13") || e.contains("os error 1)") {
        format!("Android hasn't given Ward's To Do access to {}.", dir.display())
    } else {
        e
    }
}

fn ready(dir: &std::path::Path) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| explain(dir, e.to_string()))
}

#[tauri::command]
fn load_list(state: State<AppState>) -> Result<String, String> {
    let dir = state.list_dir();
    ready(&dir)?;
    listfile::read(&dir, &state.dir).map_err(|e| explain(&dir, e))
}

#[tauri::command]
fn save_list(state: State<AppState>, json: String) -> Result<listfile::Saved, String> {
    let dir = state.list_dir();
    ready(&dir)?;
    listfile::write(&dir, &state.dir, &json).map_err(|e| explain(&dir, e))
}

#[derive(Serialize)]
struct SettingsView {
    phone: bool,
    list_folder: String,
    list_dir: String,
    data_folder: String,
}

fn view(state: &AppState) -> SettingsView {
    let dir = folder(&state.settings.lock().unwrap().list_folder);
    SettingsView {
        phone: true,
        list_folder: dir.clone(),
        list_dir: dir,
        data_folder: state.dir.to_string_lossy().into_owned(),
    }
}

#[tauri::command]
fn get_settings(state: State<AppState>) -> SettingsView {
    view(&state)
}

/// Moves the list to another folder; empty means the usual folder.
#[tauri::command]
fn set_list_folder(state: State<AppState>, folder: String) -> Result<SettingsView, String> {
    let to = PathBuf::from(self::folder(folder.trim().trim_end_matches('/')));
    if !to.is_absolute() {
        return Err(format!("Type the whole folder path, for example {DEFAULT_FOLDER}"));
    }
    let from = state.list_dir();
    ready(&to)?;
    listfile::move_to(&from, &to, &state.dir).map_err(|e| explain(&to, e))?;
    {
        let mut s = state.settings.lock().unwrap();
        s.list_folder = to.to_string_lossy().into_owned();
        if let Ok(text) = serde_json::to_string_pretty(&*s) {
            let _ = listfile::write_atomic(&state.dir.join(SETTINGS_FILE), &text);
        }
    }
    Ok(view(&state))
}

const DONATE_URL: &str = "https://ko-fi.com/futureflow";

/// Opens the donation page in the phone's web browser.
#[tauri::command]
fn open_donate(app: tauri::AppHandle) -> Result<(), String> {
    app.opener()
        .open_url(DONATE_URL, None::<&str>)
        .map_err(|e| format!("Couldn't open your web browser: {e}. The page is {DONATE_URL}"))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![load_list, save_list, get_settings, set_list_folder, open_donate])
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            fs::create_dir_all(&dir)?;
            let settings: Settings = fs::read_to_string(dir.join(SETTINGS_FILE))
                .ok()
                .and_then(|t| serde_json::from_str(&t).ok())
                .unwrap_or_default();
            app.manage(AppState { dir, settings: Mutex::new(settings) });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Ward's To Do could not start");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_using_the_old_do_it_folder_if_it_is_there() {
        let base = std::env::temp_dir().join(format!("wards-to-do-folder-test-{}", std::process::id()));
        let old = base.join("Do It").to_string_lossy().into_owned();
        let new = base.join("Wards To Do").to_string_lossy().into_owned();
        assert_eq!(pick_folder("", &old, &new), new);
        fs::create_dir_all(&old).unwrap();
        assert_eq!(pick_folder("", &old, &new), old);
        assert_eq!(pick_folder("/my/folder", &old, &new), "/my/folder");
        let _ = fs::remove_dir_all(&base);
    }
}
