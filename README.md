# CodeBuddy Windows GUI

Windows 桌面客户端，用于连接运行在 **WSL2 Ubuntu** 中的 [CodeBuddy Code](https://www.codebuddy.cn/) Web UI。

基于 **[Tauri](https://tauri.app/)** 构建，空载内存仅 **60–150 MB**，远低于 Electron。通过 WebView2 原生渲染 WSL 中的 CodeBuddy Web 界面，无需在 Windows 上打开浏览器。

> ⚠️ 本 GUI **不在 Windows 上重新跑 CodeBuddy**，WSL 里继续运行 `codebuddy --serve`，Windows 通过 WSL2 的 **localhost 转发**访问 `127.0.0.1:7890`。

---

## 功能特点

| 特性 | 说明 |
|------|------|
| **轻量原生** | Tauri + WebView2，无 Chromium 内嵌，空载 60–150 MB |
| **启动即连** | 内置固定地址 `http://127.0.0.1:7890/?password=...`，启动自动打开并登录 |
| **固定密码** | 地址与 Gateway 密码写死在程序里，无需动态获取 WSL IP，不受 IP 变化影响 |
| **无需浏览器** | 在 Windows 桌面原生窗口中直接使用 CodeBuddy Web UI |
| **单文件免安装** | 提供 `.exe` 单文件版，双击即运行，无需安装 |
| **GitHub Actions 自动构建** | 推送 Tag `v*` 自动打包 `.exe` 与 `.msi` 并创建 Release |

---

## 前置条件（一次性）

### 1. WSL 中设置固定 Gateway 密码

CodeBuddy `--serve` 默认首次启动会随机生成密码并写入 `~/.codebuddy/settings.json`，导致 URL 变化。需固定：

编辑 `~/.codebuddy/settings.json`：
```json
{
  "gateway": {
    "auth": "password",
    "password": "pFMTJ_IUCMjzCHszR6BVGawmSZrKjzbCGV0DAu3G4OA"
  }
}
```

密码格式要求：32–256 字符，仅允许 `A-Za-z0-9._~+/=-`。

若用 systemd 服务启动，在 `[Service]` 加（优先级最高）：
```ini
Environment=CODEBUDDY_GATEWAY_PASSWORD=pFMTJ_IUCMjzCHszR6BVGawmSZrKjzbCGV0DAu3G4OA
```
然后 `systemctl daemon-reload && systemctl restart codebuddy-serve.service`。

> 注意：`?token=` **不会**触发登录，认证参数必须是 `?password=`（已实测：`?password=` 返回 302 + 登录 Cookie，`?token=` 只返回登录页）。

### 2. WSL 中启动服务

```bash
codebuddy --serve --port 7890
```
服务监听 `127.0.0.1:7890`。WSL2 的 localhost 转发使 Windows 上 `http://127.0.0.1:7890` 直达 WSL 服务（已验证）。

---

## 安装 / 运行

### 方案 A：下载 Release（推荐）

前往 **[Releases](https://github.com/superliurui/codebuddy-windows-gui/releases)** 页面：

- **`CodeBuddy.Windows.GUI.exe`** — **单文件免安装版**，下载后直接双击运行，无需安装程序（仅需系统已安装 WebView2，Windows 10/11 通常已预装）。
- `CodeBuddy.Windows.GUI_x64-setup.exe` — NSIS 安装器（可选）
- `.msi` — MSI 安装包（可选）

双击 exe 后，程序**自动打开**内置固定地址并完成登录。若加载失败，界面会提供“重新连接 CodeBuddy”按钮，也可手动修改地址。

### 方案 B：自行编译

见 [构建说明](#构建说明)。

---

## 项目结构

```
codebuddy-windows-gui/
├── .github/workflows/build-windows.yml   # GitHub Actions：构建 .exe/.msi 并创建 Release
├── .gitignore
├── README.md
├── start-wsl-codebuddy.ps1               # 可选：保活 WSL 并启动 GUI
├── src/
│   └── index.html                        # 前端连接界面（含内置固定地址）
└── src-tauri/
    ├── Cargo.toml
    ├── tauri.conf.json
    ├── build.rs
    ├── icons/
    │   ├── icon.ico
    │   └── icon.png
    └── src/
        └── main.rs                       # 内置固定 URL，启动时直接导航
```

---

## 构建说明

### 前提条件（Windows）

1. **Rust 工具链**：https://rustup.rs/
2. **Tauri CLI**：`cargo install tauri-cli --version ^1.6`
3. **WebView2 Runtime**：Windows 10/11 通常已预装
4. **C++ 构建工具**：Visual Studio 2022 生成工具，勾选“使用 C++ 的桌面开发”

```powershell
cd C:\path\to\codebuddy-windows-gui
cargo tauri dev              # 调试
cargo tauri build --release  # 生成单文件 .exe 与安装包
```

产物位于 `src-tauri/target/release/`：
- `codebuddy-windows-gui.exe` — **单文件免安装可执行程序**
- `bundle/msi/*.msi`、`bundle/nsis/*.exe` — 安装包

### GitHub Actions

推送 Tag 自动构建并创建 Release：
```bash
git tag v0.1.2
git push origin v0.1.2
```

---

## 常见问题

### Q1：打开是空白页 / 连接失败

- 确认 WSL 中 `codebuddy --serve --port 7890` 正在运行。
- 在 Windows 上验证转发是否通：`curl.exe -I http://127.0.0.1:7890`。
- 点击界面上的“重新连接 CodeBuddy”。

### Q2：提示需要登录密码

说明固定密码未生效。确认 `~/.codebuddy/settings.json` 的 `gateway.password` 与程序内置值一致（或 systemd 里 `CODEBUDDY_GATEWAY_PASSWORD` 一致）。

### Q3：Windows 上 127.0.0.1 转发不通

检查 WSL 配置 `%USERPROFILE%\.wslconfig` 中 `[wsl2] localhostForwarding` 未被设为 `false`（默认开启），然后 `wsl --shutdown` 重启 WSL。

### Q4：地址或密码变了怎么办

编辑 `src-tauri/src/main.rs` 的 `CODEBUDDY_URL` 常量与 `src/index.html` 的 `FALLBACK_URL`，重新编译即可。界面上的地址输入框也可临时修改后点“重新连接”。

### Q5：安全提示

内置密码以明文存于仓库中（这是一个仅监听 `127.0.0.1` 的本机服务）。若仓库公开，请知悉该密码等同公开；如需保密，请改用私有仓库或改为运行时输入。

---

## 许可证

MIT License。
