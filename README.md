# CodeBuddy Windows GUI

Windows 桌面客户端，用于连接运行在 **WSL2 Ubuntu** 中的 [CodeBuddy Code](https://www.codebuddy.cn/) Web UI。

基于 **[Tauri](https://tauri.app/)** 构建，空载内存仅 **60–150 MB**，远低于 Electron。通过 WebView2 原生渲染 WSL 中的 CodeBuddy Web 界面，无需在 Windows 上打开浏览器。

> ⚠️ 本 GUI **不在 Windows 上重新跑 CodeBuddy**，而是作为远程前端客户端，WSL 里继续运行 `codebuddy --serve`，两者通过 HTTP 通信。

---

## 功能特点

| 特性 | 说明 |
|------|------|
| **轻量原生** | Tauri + WebView2，无 Chromium 内嵌，空载 60–150 MB |
| **WSL 集成** | 自动从 WSL 提取 IP 地址，构造 `http://<wsl-ip>:7890` 并加载 |
| **无需浏览器** | 在 Windows 桌面原生窗口中直接使用 CodeBuddy Web UI |
| **GitHub Actions 自动构建** | 推送 Tag `v*` 自动打包 `.exe` 与 `.msi` 并创建 Release |

---

## 快速开始

### 第一步：在 WSL 中启动 CodeBuddy

确保 WSL2 已安装并有一个发行版（如 `Ubuntu-24.04`），CodeBuddy 已安装并可运行。

在 WSL 终端执行：

```bash
# 启动 CodeBuddy HTTP 服务（不打开浏览器）
codebuddy --serve --port 7890
```

CodeBuddy 启动后会在终端打印访问密码（默认 `--auth password`）。

### 第二步：在 Windows 上安装 GUI

#### 方案 A：下载 Release（推荐）

前往 GitHub 仓库的 **[Releases](https://github.com/superliurui/codebuddy-windows-gui/releases)** 页面，下载最新的 `codebuddy-windows-gui.exe`（免安装）或 `.msi` 安装包。

#### 方案 B：自行编译

见 [构建说明](#构建说明)。

### 第三步：运行并连接

1. 双击运行 `codebuddy-windows-gui.exe`。
2. 点击 **“自动获取 WSL IP”**（或手动输入 WSL 的 IP 地址，如 `172.20.x.x`）。
3. 点击 **“连接 CodeBuddy”**，本窗口将直接加载 CodeBuddy Web UI。
4. 若 CodeBuddy 开启了密码认证，在打开的页面中输入 WSL 终端显示的密码。

---

## 项目结构

```
codebuddy-windows-gui/
├── .github/workflows/build-windows.yml   # GitHub Actions：自动构建 .exe/.msi
├── .gitignore                            # 忽略构建产物
├── README.md                             # 本文件
├── src/
│   └── index.html                        # 前端连接界面
└── src-tauri/
    ├── Cargo.toml                        # Rust 依赖
    ├── tauri.conf.json                   # Tauri 配置
    ├── icons/
    │   ├── icon.ico                      # Windows 图标
    │   └── icon.png
    └── src/
        └── main.rs                       # 后端命令（获取 WSL IP、导航到 CodeBuddy）
```

---

## 构建说明

### 前提条件（Windows）

1. **Rust 工具链**：https://rustup.rs/ 安装后重启终端，验证 `cargo --version` `rustc --version`。
2. **Tauri CLI**：`cargo install tauri-cli --version ^1.6`
3. **WebView2 Runtime**：Windows 10/11 通常已预装，没有可去微软官网下载。
4. **C++ 构建工具**：Visual Studio 2022 生成工具，勾选“使用 C++ 的桌面开发”。

### 编译命令

```powershell
# 进入项目目录
cd C:\path\to\codebuddy-windows-gui

# 调试运行
cargo tauri dev

# 构建发布版本（生成 .exe 和 .msi）
cargo tauri build --release
```

构建产物位于 `src-tauri/target/release/`：
- `codebuddy-windows-gui.exe` — 免安装可执行程序
- `bundle/msi/*.msi` — Windows 安装包

### GitHub Actions 自动构建

推送 Git Tag 时会自动触发构建并创建 Release：

```bash
git tag v0.1.0
git push origin v0.1.0
```

完成后，GitHub 仓库的 **Releases** 页面会出现自动构建的附件，**Actions** 选项卡可下载 Artifact。

---

## 常见问题

### Q1：连接失败，提示“无法获取 WSL IP”

- 确认 WSL 发行版名与 `src-tauri/src/main.rs` 中的 `WSL_DISTRO` 一致（默认 `Ubuntu-24.04`）。
- 确认 WSL 已启动，且能从 Windows 通过 `wsl.exe -d Ubuntu-24.04` 访问。
- 可手动输入 WSL IP 地址（在 WSL 里执行 `hostname -I` 查看）。

### Q2：打开 CodeBuddy 页面提示需要密码

CodeBuddy `--serve` 默认使用密码认证。启动时 WSL 终端会打印密码，在 GUI 加载的 Web UI 登录页输入即可。

若想免密码（仅建议在隔离环境中使用）：
```bash
codebuddy --serve --port 7890 --auth none
```

### Q3：WSL IP 变化导致无法连接

WSL 的 IP 地址可能会变化。如连接失败，请在 WSL 里执行 `hostname -I` 获取新 IP，再在 GUI 中重新输入并连接。

### Q4：构建时报错缺少 C++ 依赖

安装 Visual Studio 2022 生成工具（包含 Windows SDK 和 C++ 工具），重启终端后重试 `cargo tauri build`。

---

## 许可证

MIT License。
