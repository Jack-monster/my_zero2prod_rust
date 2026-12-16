#!/usr/bin/env bash
# 在服务器上执行：登录镜像仓库 → 拉取最新镜像 → 重启服务 → 健康检查
# 一次性 GHCR 令牌从标准输入读入，不出现在命令行参数里，避免被 ps 抓取
set -euo pipefail

cd "$(dirname "$0")"

GHCR_USER="${GHCR_USER:?缺少 GHCR_USER}"

TOKEN_FILE="$(mktemp)"
trap 'rm -f "$TOKEN_FILE"' EXIT
cat > "$TOKEN_FILE"

echo "==> 登录 GHCR"
docker login ghcr.io -u "$GHCR_USER" --password-stdin < "$TOKEN_FILE" >/dev/null

echo "==> 拉取最新镜像"
docker compose pull

echo "==> 重启服务"
docker compose up -d --remove-orphans

# 令牌只用于本次拉取，用完即退，避免过期令牌残留在 ~/.docker/config.json
docker logout ghcr.io >/dev/null 2>&1 || true
# 清理被替换下来的旧镜像层，服务器磁盘只有 50G
docker image prune -f >/dev/null 2>&1 || true

echo "==> 等待服务就绪"
for i in $(seq 1 30); do
  if curl -fsS http://127.0.0.1:8000/health_check >/dev/null 2>&1; then
    echo "==> 健康检查通过"
    docker compose ps
    exit 0
  fi
  sleep 2
done

echo "==> 健康检查超时，最近日志如下" >&2
docker compose ps >&2
docker compose logs --tail 50 >&2
exit 1
