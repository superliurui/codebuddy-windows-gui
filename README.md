# CodeBuddy Windows GUI

Windows 桌面客户端，用于连接运行在 **WSL2 Ubuntu** 中的 [CodeBuddy Code](https://www.codebuddy.cn/) Web UI。

基于 **[Tauri](https://tauri.app/)** 构建，空载内存仅 **60–150 MB**，远低于 Electron。通过 WebView2 原生渲染 WSL 中的 CodeBuddy Web 界面，无需在 Windows 上打开浏览器。

> ⚠️ 本 GUI **不在 Windows 上重新跑 CodeBuddy**，而是作为远程前端客户端，WSL 里继续运行 `codebuddy --serve`，两者通过 HTTP 通信。

---

## 功能特点

| 特性 | 说明 |
|------|------|
| **轻量原生** | Tauri + WebView2，无 Chromium 内嵌，空载 60–150 MB |
| **自动获取 URL** | 自动从 WSL 提取 CodeBuddy 访问地址，并自带 `?password=` 认证参数，打开即自动登录 |
| **无需浏览器** | 在 Windows 桌面原生窗口中直接使用 CodeBuddy Web UI |
| **单文件免安装** | 提供 `.exe` 单文件版，双击即运行，无需安装 |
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

### 第二步：在 WSL 中部署 URL 提取脚本（一次性）

GUI 需要从 WSL 自动提取 CodeBuddy 的完整访问 URL（含认证参数）。请在 WSL 中执行以下命令部署辅助脚本：

```bash
# 将脚本拷进 WSL 并赋权
sudo cp codebuddy-web-url.sh /usr/local/bin/codebuddy-web-url.sh
sudo chmod +x /usr/local/bin/codebuddy-web-url.sh

# 测试运行（应输出类似 http://172.x.x.x:7890/?password=xxxx）
/usr/local/bin/codebuddy-web-url.sh
```

`codebuddy-web-url.sh` 位于本项目仓库根目录，也可从 GitHub 下载。

### 第三步：在 Windows 上安装/运行 GUI

#### 方案 A：下载 Release（推荐）

前往 GitHub 仓库的 **[Releases](https://github.com/superliurui/codebuddy-windows-gui/releases)** 页面。

**单文件免安装版（推荐，双击即用，无需安装）：**
- `CodeBuddy.Windows.GUI.exe` — **单文件可执行程序**，下载后直接双击运行，无需安装程序（仅需系统已安装 WebView2，Windows 10/11 通常已预装）。

**安装包（如需）：**
- `CodeBuddy.Windows.GUI_x64-setup.exe` — NSIS 安装器
- `.msi` — MSI 安装包

#### 方案 B：自行编译

见 [构建说明](#构建说明)。

### 第四步：运行并连接

1. 双击运行 `CodeBuddy.Windows.GUI.exe`（或运行 `start-wsl-codebuddy.ps1`）。
2. 程序启动后会**自动从 WSL 获取 CodeBuddy 地址**（带 `?password=` 认证参数）。
3. 点击 **“自动连接 CodeBuddy”**，窗口将直接加载 CodeBuddy Web UI。
4. URL 中已包含密码，打开后自动登录，无需手动输入。

---

## 项目结构

```
codebuddy-windows-gui/
├── .github/workflows/build-windows.yml   # GitHub Actions：自动构建 .exe/.msi 并创建 Release
├── .gitignore                            # 忽略构建产物
├── README.md                             # 本文件
├── codebuddy-web-url.sh                  # WSL 辅助脚本：输出带认证参数的 CodeBuddy URL（拷到 WSL /usr/local/bin/）
├── start-wsl-codebuddy.ps1               # PowerShell：部署脚本并启动 GUI（可加入开机自启）
├── src/
│   └── index.html                        # 前端连接界面
└── src-tauri/
    ├── Cargo.toml                        # Rust 依赖
    ├── tauri.conf.json                   # Tauri 配置
    ├── icons/
    │   ├── icon.ico                      # Windows 图标
    │   └── icon.png
    ├── build.rs                          # Tauri 构建脚本
    └── src/
        └── main.rs                       # 后端命令（从 WSL 获取 CodeBuddy URL、导航 WebView）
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

# 构建发布版本（生成单文件 .exe 和安装包）
cargo tauri build --release
```

构建产物位于 `src-tauri/target/release/`：
- `codebuddy-windows-gui.exe` — **单文件免安装可执行程序**（双击即用，无需安装）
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

### Q1：打开 GUI 提示“无法获取 CodeBuddy 地址”

- 确认 WSL 中已启动 `codebuddy --serve --port 7890`。
- 确认已部署 `/usr/local/bin/codebuddy-web-url.sh` 并赋权（见“第二步”）。
- 确认 WSL 发行版名与 `src-tauri/src/main.rs` 中的 `WSL_DISTRO` 一致（默认 `Ubuntu-24.04`）。

### Q2：打开 Web UI 仍提示输入密码

CodeBuddy `--serve` 默认使用密码认证。GUI 会自动从 `~/.codebuddy/settings.json` 读取密码并拼入 URL（`?password=...`），打开后应自动登录。若未生效，请手动在登录页输入 WSL 终端显示的密码。

若想免密码（仅建议在隔离环境中使用）：
```bash
codebuddy --serve --port 7890 --auth none
```

### Q3：WSL IP 变化导致无法连接

WSL 的 IP 地址可能会变化。如连接失败，请在 GUI 中重新点击“自动连接 CodeBuddy”，程序会重新获取当前 IP。

### Q4：哪个文件是单文件免安装版？

Releases 中的 **`CodeBuddy.Windows.GUI.exe`** 即为单文件免安装版，下载后直接双击运行，无需安装程序。`.msi` 和 `_setup.exe` 是安装包，可选。

### Q5：构建时报错缺少 C++ 依赖

安装 Visual Studio 2022 生成工具（包含 Windows SDK 和 C++ 工具），重启终端后重试 `cargo tauri build`。

---

## 许可证

MIT License。
