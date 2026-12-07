#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::Command;
use tauri::{AppHandle, Manager, RunEvent};

const WSL_DISTRO: &str = "Ubuntu-24.04";
const WSL_SCRIPT: &str = "/usr/local/bin/codebuddy-web-url.sh";

/// 在 WSL 中运行脚本，获取 CodeBuddy Web UI 的完整访问 URL（带 ?token= 或 ?password=）。
fn fetch_wsl_codebuddy_url() -> Result<String, String> {
    // 保活 WSL 实例
    let _ = Command::new("wsl.exe")
        .args(["-d", WSL_DISTRO, "-e", "sleep", "inf"])
        .spawn();

    let output = Command::new("wsl.exe")
        .args(["-d", WSL_DISTRO, "-e", WSL_SCRIPT])
        .output()
        .map_err(|e| format!("wsl.exe 启动失败: {}", e))?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if err.is_empty() {
            format!("WSL 脚本 {} 执行失败", WSL_SCRIPT)
        } else {
            format!("WSL 执行失败: {}", err)
        });
    }

    let url = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if url.is_empty() {
        return Err(format!("WSL 脚本 {} 未返回 CodeBuddy URL", WSL_SCRIPT));
    }
    Ok(url)
}

fn navigate_to_codebuddy(app: &tauri::AppHandle, url: &str) {
    if let Some(win) = app.get_window("main") {
        let nav = format!("window.location.href = {};", serde_json::json!(url));
        let _ = win.eval(&nav);
    }
}

/// 向前端返回 WSL 中 CodeBuddy 的完整访问 URL（已带认证参数）。
#[tauri::command]
fn get_codebuddy_url_cmd() -> Result<String, String> {
    fetch_wsl_codebuddy_url()
}

/// 导航主窗口到 CodeBuddy Web UI（由前端调用）。
#[tauri::command]
fn connect_codebuddy(app: tauri::AppHandle) -> Result<(), String> {
    match fetch_wsl_codebuddy_url() {
        Ok(url) => {
            navigate_to_codebuddy(&app, &url);
            Ok(())
        }
        Err(e) => Err(e),
    }
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![get_codebuddy_url_cmd, connect_codebuddy])
        .setup(|app| {
            let app_handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                match fetch_wsl_codebuddy_url() {
                    Ok(url) => navigate_to_codebuddy(&app_handle, &url),
                    Err(e) => eprintln!("[codebuddy-gui] 启动时获取 CodeBuddy URL 失败: {}", e),
                }
            });
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|_app, event| {
            if matches!(event, RunEvent::Exit) {
                // CodeBuddy 是用户独立在 WSL 中启动的服务，GUI 退出时不干预它
            }
        });
}
