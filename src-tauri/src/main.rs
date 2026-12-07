#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{AppHandle, Manager, RunEvent};

/// 固定的 CodeBuddy Web UI 地址。
/// WSL2 的 localhost 转发使 Windows 可直接访问 127.0.0.1:7890；
/// ?password= 为固定 Gateway 密码（实测 ?token= 不会触发登录，必须用 ?password=）。
const CODEBUDDY_URL: &str =
    "http://127.0.0.1:7890/?password=pFMTJ_IUCMjzCHszR6BVGawmSZrKjzbCGV0DAu3G4OA";

fn navigate_to_codebuddy(app: &tauri::AppHandle, url: &str) {
    if let Some(win) = app.get_window("main") {
        let nav = format!("window.location.href = {};", serde_json::json!(url));
        let _ = win.eval(&nav);
    }
}

/// 返回内置的 CodeBuddy 地址（前端展示用）。
#[tauri::command]
fn get_codebuddy_url_cmd() -> String {
    CODEBUDDY_URL.to_string()
}

/// 导航到 CodeBuddy Web UI。传入自定义 url 可覆盖内置地址。
#[tauri::command]
fn connect_codebuddy(app: AppHandle, url: Option<String>) -> Result<(), String> {
    let target = url
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| CODEBUDDY_URL.to_string());
    navigate_to_codebuddy(&app, &target);
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![get_codebuddy_url_cmd, connect_codebuddy])
        .setup(|app| {
            // 启动时直接打开固定地址，无需查询 WSL
            navigate_to_codebuddy(&app.handle(), CODEBUDDY_URL);
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|_app, event| {
            if matches!(event, RunEvent::Exit) {
                // CodeBuddy 服务由用户/ systemd 独立管理，GUI 退出时不干预
            }
        });
}
