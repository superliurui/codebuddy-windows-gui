# start-wsl-codebuddy.ps1 —— Windows PowerShell：部署并启动 CodeBuddy Windows GUI
# 功能：
#   1. 保活 WSL Ubuntu 实例
#   2. 将 codebuddy-web-url.sh 拷入 WSL 的 /usr/local/bin/ 并赋权（自动获取带 ?password= 的 CodeBuddy URL）
#   3. 启动 Tauri GUI（双击即用的单文件免安装版 .exe）
param(
    [string]$Distro = "Ubuntu-24.04",
    [string]$ScriptName = "codebuddy-web-url.sh",
    [string]$GuiExe = "$env:USERPROFILE\AppData\Local\Programs\CodeBuddy Windows GUI\CodeBuddy.Windows.GUI.exe"
)

$ScriptPath = Join-Path $PSScriptRoot $ScriptName

Write-Host "保活 WSL 实例 ($Distro) ..." -ForegroundColor Cyan
start "" /min wsl.exe -d $Distro -e sleep inf

Write-Host "部署 CodeBuddy URL 提取脚本到 WSL ..." -ForegroundColor Cyan
if (Test-Path $ScriptPath) {
    # 将脚本内容写入 WSL /usr/local/bin/$ScriptName
    $content = Get-Content $ScriptPath -Raw
    wsl.exe -d $Distro -e bash -c "cat > /usr/local/bin/$ScriptName <<'EOF'
$content
EOF"
    wsl.exe -d $Distro -e chmod +x /usr/local/bin/$ScriptName
    Write-Host "已部署 $ScriptName 到 WSL /usr/local/bin/" -ForegroundColor Green
} else {
    Write-Warning "未找到脚本 $ScriptPath，将跳过部署。请手动将 codebuddy-web-url.sh 拷入 WSL /usr/local/bin/ 并 chmod +x"
}

Write-Host "启动 CodeBuddy Windows GUI ..." -ForegroundColor Cyan
if (Test-Path $GuiExe) {
    start "" $GuiExe
} else {
    Write-Warning "未找到 Tauri GUI: $GuiExe"
    Write-Host "请先按 BUILD-WINDOWS.md 编译出单文件 .exe，或从 GitHub Releases 下载 CodeBuddy.Windows.GUI.exe"
    pause
}
