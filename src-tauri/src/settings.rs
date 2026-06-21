use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Settings {
    // 外观
    pub theme: String,
    pub font: String,
    pub font_size: u32,

    // 编辑器
    pub tab_width: u32,
    pub indent_use_spaces: bool,
    pub highlight_bracket: bool,
    pub highlight_current_line: bool,
    pub line_numbers: bool,
    pub word_wrap: bool,
    pub scroll_speed: u32,

    // 自动保存
    pub auto_save_enabled: bool,
    pub auto_save_interval_ms: u64,

    // 最近文件
    pub recent_files_max: usize,
    pub recent_files: Vec<String>,

    // 颜色
    pub color_keyword: String,
    pub color_comment: String,
    pub color_string: String,
    pub color_number: String,
    pub color_operator: String,
    pub color_background: String,
    pub color_line_number: String,
    pub color_current_line: String,
    pub color_selection: String,
    pub color_cursor: String,

    // 中文转换
    pub chinese_convert_enabled: bool,
    pub chinese_exclude_strings: bool,

    // 运行时
    pub clear_output_on_run: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "浅色".into(),
            font: "Microsoft YaHei UI".into(),
            font_size: 14,
            tab_width: 4,
            indent_use_spaces: false,
            highlight_bracket: true,
            highlight_current_line: true,
            line_numbers: true,
            word_wrap: false,
            scroll_speed: 3,
            auto_save_enabled: false,
            auto_save_interval_ms: 300_000,
            recent_files_max: 10,
            recent_files: Vec::new(),
            color_keyword: "#0000FF".into(),
            color_comment: "#808080".into(),
            color_string: "#FF0000".into(),
            color_number: "#FF8C00".into(),
            color_operator: "#000000".into(),
            color_background: "#FFFFFF".into(),
            color_line_number: "#808080".into(),
            color_current_line: "#F0F8FF".into(),
            color_selection: "#ADD8E6".into(),
            color_cursor: "#000000".into(),
            chinese_convert_enabled: false,
            chinese_exclude_strings: true,
            clear_output_on_run: false,
        }
    }
}

/// Load settings from a JSON file.
pub fn load_from_file(path: &Path) -> Result<Settings, String> {
    if !path.exists() {
        return Err("设置文件不存在".into());
    }
    let content = fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&content).map_err(|e| format!("解析设置文件失败: {}", e))
}

/// Save settings to a JSON file.
pub fn save_to_file(settings: &Settings) -> Result<(), String> {
    let app_dir = get_app_config_dir();
    fs::create_dir_all(&app_dir).map_err(|e| e.to_string())?;
    let path = app_dir.join("settings.json");
    let content = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    fs::write(&path, content).map_err(|e| e.to_string())
}

/// Get the app config directory.
fn get_app_config_dir() -> std::path::PathBuf {
    // Try to use a platform-appropriate config directory
    #[cfg(target_os = "windows")]
    {
        let appdata = std::env::var("APPDATA").unwrap_or_else(|_| ".".into());
        std::path::PathBuf::from(appdata).join("chplus-ide")
    }
    #[cfg(not(target_os = "windows"))]
    {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        std::path::PathBuf::from(home).join(".config").join("chplus-ide")
    }
}
