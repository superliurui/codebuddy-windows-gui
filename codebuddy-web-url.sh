#!/bin/bash
# /usr/local/bin/codebuddy-web-url.sh —— 放到 WSL 里，并 chmod +x
# 作用：输出 CodeBuddy Web UI 的完整访问 URL（带认证参数，可自动登录）
# 优先使用 ?token=（若 CodeBuddy 启动时生成 token），否则回退到 ?password=

set -e

PORT=7890
SETTINGS=/root/.codebuddy/settings.json
LOG=/var/log/codebuddy-serve.log
TIMEOUT=30

# 1. 获取 WSL 首个 IPv4 地址
IP=$(hostname -I | awk '{print $1}')
if [ -z "$IP" ]; then
    echo "无法获取 WSL IP 地址" >&2
    exit 1
fi

# 2. 尝试从 settings.json 读取密码（CodeBuddy 默认 password 认证，支持 ?password= 自动登录）
PASSWORD=""
if [ -f "$SETTINGS" ]; then
    PASSWORD=$(python3 -c "import json; d=json.load(open('$SETTINGS')); print(d.get('gateway',{}).get('password',''))" 2>/dev/null)
fi

# 3. 尝试从 CodeBuddy 启动日志中提取带 ?token= 的 URL（若存在）
TOKEN_URL=""
if [ -f "$LOG" ]; then
    TOKEN_URL=$(grep -oE 'https?://[^[:space:]]+\?(token|password)=[^[:space:]]+' "$LOG" 2>/dev/null | head -1)
fi

# 4. 构造最终 URL
if [ -n "$TOKEN_URL" ]; then
    # 日志中已有完整带 token 的 URL，但需替换为 WSL IP（监听在 0.0.0.0 或 127.0.0.1）
    FINAL_URL=$(echo "$TOKEN_URL" | sed "s#http://[^:/?#]*:$PORT#http://${IP}:${PORT}#")
elif [ -n "$PASSWORD" ]; then
    FINAL_URL="http://${IP}:${PORT}/?password=${PASSWORD}"
else
    FINAL_URL="http://${IP}:${PORT}"
fi

echo "$FINAL_URL"
