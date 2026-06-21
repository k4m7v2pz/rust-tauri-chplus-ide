use crate::RunResult;
use std::path::Path;

/// Run a `.ch` file using the `chplus` interpreter.
///
/// On Windows it tries `chplus.exe` first, then falls back to `chplus`.
/// On other platforms it uses `./chplus`.
pub fn run_ch_file(path: &str) -> Result<RunResult, String> {
    let ch_path = Path::new(path);
    if !ch_path.exists() {
        return Err(format!("文件不存在: {}", path));
    }
    if !ch_path.extension().map_or(false, |e| e == "ch") {
        return Err("只支持 .ch 文件".into());
    }

    // Determine the interpreter executable
    let script_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| Path::new(".").to_path_buf());

    let interpreter_name = if cfg!(target_os = "windows") {
        "chplus.exe"
    } else {
        "chplus"
    };
    let interpreter = script_dir.join(interpreter_name);

    if !interpreter.exists() {
        // Try PATH
        let which = if cfg!(target_os = "windows") {
            "where chplus.exe"
        } else {
            "which chplus"
        };
        return Err(format!(
            "未找到 CH+ 解释器 (chplus)。\n\
             请将 chplus{} 放在程序同目录或加入系统PATH。\n\
             尝试查找: {}",
            if cfg!(target_os = "windows") {
                ".exe"
            } else {
                ""
            },
            which
        ));
    }

    // Build command: chplus -p <file>
    let output = std::process::Command::new(&interpreter)
        .arg("-p")
        .arg(path)
        .output()
        .map_err(|e| format!("启动解释器失败: {}", e))?;

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let exit_code = output.status.code().unwrap_or(-1);

    Ok(RunResult {
        stdout,
        stderr,
        exit_code,
    })
}
