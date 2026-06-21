mod editor;
mod highlighter;
mod project;
mod runner;
mod search;
mod settings;

use project::DirEntry;
use serde::Serialize;
use std::sync::Mutex;
use tauri::{CustomMenuItem, Manager, Menu, Submenu, State};

/// Global IDE state shared across commands
pub struct AppState {
    pub settings: Mutex<settings::Settings>,
}

// ── Command return types ─────────────────────────────────────────────

#[derive(Serialize)]
pub struct RunResult {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
}

#[derive(Serialize)]
pub struct SearchMatch {
    pub line: usize,
    pub column: usize,
    pub length: usize,
    pub line_content: String,
}

#[derive(Serialize)]
pub struct ThemeColors {
    pub background: String,
    pub surface: String,
    pub surface_hover: String,
    pub border: String,
    pub text: String,
    pub text_secondary: String,
    pub primary: String,
    pub primary_hover: String,
    pub success: String,
    pub error: String,
    pub line_number: String,
    pub current_line: String,
    pub selection: String,
    pub cursor: String,
}

// ── Tauri commands ───────────────────────────────────────────────────

#[tauri::command]
fn read_file(path: String) -> Result<String, String> {
    editor::read_file(&path).map_err(|e| e.to_string())
}

#[tauri::command]
fn write_file(path: String, content: String) -> Result<(), String> {
    editor::write_file(&path, &content).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_directory(path: String) -> Result<Vec<DirEntry>, String> {
    project::list_directory(&path).map_err(|e| e.to_string())
}

#[tauri::command]
fn create_directory(path: String) -> Result<(), String> {
    std::fs::create_dir_all(&path).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_file(path: String) -> Result<(), String> {
    if std::path::Path::new(&path).is_dir() {
        std::fs::remove_dir_all(&path).map_err(|e| e.to_string())
    } else {
        std::fs::remove_file(&path).map_err(|e| e.to_string())
    }
}

#[tauri::command]
fn rename_file(old_path: String, new_path: String) -> Result<(), String> {
    std::fs::rename(&old_path, &new_path).map_err(|e| e.to_string())
}

#[tauri::command]
fn run_ch_file(path: String) -> Result<RunResult, String> {
    runner::run_ch_file(&path).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_settings(state: State<AppState>) -> Result<settings::Settings, String> {
    let settings = state.settings.lock().map_err(|e| e.to_string())?;
    Ok(settings.clone())
}

#[tauri::command]
fn save_settings(
    new_settings: settings::Settings,
    state: State<AppState>,
) -> Result<(), String> {
    let mut settings = state.settings.lock().map_err(|e| e.to_string())?;
    *settings = new_settings.clone();
    settings::save_to_file(&new_settings).map_err(|e| e.to_string())
}

#[tauri::command]
fn search_in_file(path: String, pattern: String) -> Result<Vec<SearchMatch>, String> {
    search::search_in_file(&path, &pattern).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_ch_keywords() -> Vec<highlighter::KeywordInfo> {
    highlighter::get_keywords_with_docs()
}

#[tauri::command]
fn get_theme_colors(theme_name: String) -> ThemeColors {
    match theme_name.to_lowercase().as_str() {
        "dark" => ThemeColors {
            background: "#1E1E1E".into(),
            surface: "#252526".into(),
            surface_hover: "#2D2D30".into(),
            border: "#3E3E42".into(),
            text: "#D4D4D4".into(),
            text_secondary: "#858585".into(),
            primary: "#0078D4".into(),
            primary_hover: "#60CDFF".into(),
            success: "#4EC9B0".into(),
            error: "#F14C4C".into(),
            line_number: "#858585".into(),
            current_line: "#2A2D2E".into(),
            selection: "#264F78".into(),
            cursor: "#AEAFAD".into(),
        },
        _ => ThemeColors {
            background: "#FFFFFF".into(),
            surface: "#F3F2F1".into(),
            surface_hover: "#EDEBE9".into(),
            border: "#E1DFDD".into(),
            text: "#323130".into(),
            text_secondary: "#605E5C".into(),
            primary: "#0078D4".into(),
            primary_hover: "#106EBE".into(),
            success: "#107C10".into(),
            error: "#A80000".into(),
            line_number: "#8E8E8E".into(),
            current_line: "#F0F8FF".into(),
            selection: "#ADD8E6".into(),
            cursor: "#000000".into(),
        },
    }
}

#[tauri::command]
fn get_file_info(path: String) -> Result<editor::FileInfo, String> {
    editor::get_file_info(&path).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_project_files(dir: String, extension: Option<String>) -> Result<Vec<String>, String> {
    project::get_project_files(&dir, extension.as_deref()).map_err(|e| e.to_string())
}

// ── App entry point ──────────────────────────────────────────────────

pub fn run() {
    let app_state = AppState {
        settings: Mutex::new(settings::Settings::default()),
    };

    // ── Native macOS menu ──
    // NOTE: On macOS, the FIRST submenu becomes the app-name menu (e.g. "CH+ 中文编辑器")
    // while subsequent submenus appear as-is in the menu bar.
    let about = CustomMenuItem::new("about".to_string(), "关于 CH+");
    let preferences = CustomMenuItem::new("settings".to_string(), "设置...").accelerator("CmdOrCtrl+,");
    let quit = CustomMenuItem::new("quit".to_string(), "退出 CH+").accelerator("Cmd+Q");
    let app_menu = Submenu::new("", Menu::new()
        .add_item(about)
        .add_item(preferences)
        .add_item(quit));

    let new_file = CustomMenuItem::new("new".to_string(), "新建").accelerator("CmdOrCtrl+N");
    let open_file = CustomMenuItem::new("open".to_string(), "打开").accelerator("CmdOrCtrl+O");
    let close_window = CustomMenuItem::new("closeWindow".to_string(), "关闭窗口").accelerator("Cmd+W");
    let save = CustomMenuItem::new("save".to_string(), "保存").accelerator("CmdOrCtrl+S");
    let save_as = CustomMenuItem::new("saveAs".to_string(), "另存为")
        .accelerator("CmdOrCtrl+Shift+S");
    let file_menu = Submenu::new("文件", Menu::new()
        .add_item(new_file)
        .add_item(open_file)
        .add_item(close_window)
        .add_item(save)
        .add_item(save_as));

    let find = CustomMenuItem::new("find".to_string(), "查找").accelerator("CmdOrCtrl+F");
    let edit_menu = Submenu::new("编辑", Menu::new()
        .add_item(find));

    let run = CustomMenuItem::new("run".to_string(), "运行当前文件").accelerator("F5");
    let run_menu = Submenu::new("运行", Menu::new()
        .add_item(run));

    let help = CustomMenuItem::new("help".to_string(), "CH+ 帮助").accelerator("F1");
    let help_menu = Submenu::new("帮助", Menu::new()
        .add_item(help));

    let menu = Menu::new()
        .add_submenu(app_menu)
        .add_submenu(file_menu)
        .add_submenu(edit_menu)
        .add_submenu(run_menu)
        .add_submenu(help_menu);

    tauri::Builder::default()
        .menu(menu)
        .on_menu_event(|event| {
            let event_name = event.menu_item_id().to_string();
            match event_name.as_str() {
                "quit" | "closeWindow" => {
                    let _ = event.window().close();
                }
                _ => {
                    let _ = event.window().emit("menu-event", event_name);
                }
            }
        })
        .manage(app_state)
        .setup(|app| {
            // Load settings from disk on startup
            let settings_dir = app
                .path_resolver()
                .app_config_dir()
                .unwrap_or_else(|| std::path::PathBuf::from("."));
            let settings_path = settings_dir.join("settings.json");

            if let Ok(loaded) = settings::load_from_file(&settings_path) {
                if let Some(state) = app.try_state::<AppState>() {
                    if let Ok(mut s) = state.settings.lock() {
                        *s = loaded;
                    }
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            read_file,
            write_file,
            list_directory,
            create_directory,
            delete_file,
            rename_file,
            run_ch_file,
            get_settings,
            save_settings,
            search_in_file,
            get_ch_keywords,
            get_theme_colors,
            get_file_info,
            get_project_files,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
