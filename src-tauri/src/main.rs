#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::Command;
use tauri::{AppHandle, Manager, RunEvent};

const WSL_DISTRO: &str = "Ubuntu-24.04";
const CODEBUDDY_PORT: u16 = 7890;

/// 从 WSL 获取首个 IPv4 地址（供 Windows 构造 http://<wsl-ip>:7890）。
fn get_wsl_ip() -> Result<String, String> {
    let output = Command::new("wsl.exe")
        .args(["-d", WSL_DISTRO, "-e", "bash", "-lc", "hostname -I | awk '{print $1}'"])
        .output()
        .map_err(|e| format!("wsl.exe 启动失败: {}", e))?;

    if !output.status.success() {
        return Err("获取 WSL IP 失败（WSL 未就绪）".to_string());
    }

    let ip = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if ip.is_empty() {
        return Err("WSL 未返回 IP 地址".to_string());
    }
    Ok(ip)
}

fn build_codebuddy_url(addr: &str) -> String {
    format!("http://{}", addr)
}

fn navigate_to_codebuddy(app: &tauri::AppHandle, url: &str) {
    if let Some(win) = app.get_window("main") {
        let nav = format!("window.location.href = {};", serde_json::json!(url));
        let _ = win.eval(&nav);
    }
}

/// 向前端返回 WSL IP（由前端主动调用）。
#[tauri::command]
fn get_wsl_ip_cmd() -> Result<String, String> {
    get_wsl_ip()
}

/// 导航主窗口到 CodeBuddy Web UI 地址。
#[tauri::command]
fn connect_codebuddy(app: tauri::AppHandle, addr: String) -> Result<(), String> {
    let addr = addr.trim();
    if addr.is_empty() {
        return Err("地址不能为空".to_string());
    }
    // 允许用户直接输入 "ip:port" 或仅 "ip"
    let addr = if addr.contains(':') { addr.to_string() } else { format!("{}:{}", addr, CODEBUDDY_PORT) };
    let url = build_codebuddy_url(&addr);
    navigate_to_codebuddy(&app, &url);
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![get_wsl_ip_cmd, connect_codebuddy])
        .setup(|app| {
            let _app_handle = app.handle().clone();
            // 启动时不自动跳转，由前端调用命令获取 IP 后再导航，
            // 这样失败时还能展示手动输入界面。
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
