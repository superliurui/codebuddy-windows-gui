# start-wsl-codebuddy.ps1 —— Windows PowerShell：保活 WSL 并启动 CodeBuddy Windows GUI
# GUI 已内置固定地址 http://127.0.0.1:7890/?password=... ，无需部署任何 WSL 脚本。
param(
    [string]$Distro = "Ubuntu-24.04",
    [string]$GuiExe = "$env:USERPROFILE\AppData\Local\Programs\CodeBuddy Windows GUI\CodeBuddy.Windows.GUI.exe"
)

Write-Host "保活 WSL 实例 ($Distro) ..." -ForegroundColor Cyan
start "" /min wsl.exe -d $Distro -e sleep inf

Write-Host "启动 CodeBuddy Windows GUI ..." -ForegroundColor Cyan
if (Test-Path $GuiExe) {
    start "" $GuiExe
} else {
    Write-Warning "未找到 Tauri GUI: $GuiExe"
    Write-Host "请从 GitHub Releases 下载单文件版 CodeBuddy.Windows.GUI.exe 后放到上述路径，或修改 -GuiExe 参数"
    pause
}
