fn main() {
    // 将 synchronization.lib 前置，确保 WaitOnAddress 等同步函数从
    // api-ms-win-core-synch-l1-2-0.dll 导入，而非被旧 windows-sys 绑定到
    // vertdll.dll（Rust 1.100 链接回归，Windows 11 24H2 启动即 0xC0000005）。
    #[cfg(all(windows, target_env = "msvc"))]
    println!("cargo:rustc-link-lib=synchronization");

    tauri_build::build();
}
