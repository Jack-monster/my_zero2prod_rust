#!/bin/bash
set -euo pipefail

for dependency in docker psql sqlx; do
  if ! command -v "$dependency" >/dev/null 2>&1; then
    printf '缺少依赖：%s\n' "$dependency" >&2
    exit 1
  fi
done

DB_USER="${POSTGRES_USER:-postgres}"
DB_PASSWORD="${POSTGRES_PASSWORD:-password}"
DB_NAME="${POSTGRES_DB:-newsletter}"
DB_PORT="${POSTGRES_PORT:-5432}"
DB_HOST="${POSTGRES_HOST:-localhost}"
CONTAINER_NAME="postgres_newsletter"
PROJECT_ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"

if running="$(docker container inspect --format '{{.State.Running}}' "$CONTAINER_NAME" 2>/dev/null)"; then
  if [[ "$running" != true ]]; then
    docker start "$CONTAINER_NAME" >/dev/null
  fi
else
  export POSTGRES_USER="$DB_USER" POSTGRES_PASSWORD="$DB_PASSWORD" POSTGRES_DB="$DB_NAME"
  docker run --detach --name "$CONTAINER_NAME" \
    --env POSTGRES_USER --env POSTGRES_PASSWORD --env POSTGRES_DB \
    --publish "${DB_PORT}:5432" postgres postgres -N 1000 >/dev/null
fi

printf '正在等待 PostgreSQL（%s:%s）…\n' "$DB_HOST" "$DB_PORT"
attempt=1
until connection_error="$(PGPASSWORD="$DB_PASSWORD" PGCONNECT_TIMEOUT=2 \
  psql -X -w -h "$DB_HOST" -p "$DB_PORT" -U "$DB_USER" -d postgres -c 'SELECT 1' 2>&1)"; do
  if (( attempt >= 30 )); then
    printf 'PostgreSQL（%s:%s）连接失败：\n%s\n' "$DB_HOST" "$DB_PORT" "$connection_error" >&2
    exit 1
  fi
  attempt=$((attempt + 1))
  sleep 1
done

urlencode() {
  local LC_ALL=C value="$1" char index byte
  for ((index = 0; index < ${#value}; index++)); do
    char="${value:index:1}"
    case "$char" in
      [a-zA-Z0-9.~_-]) printf '%s' "$char" ;;
      *)
        printf -v byte '%d' "'$char"
        printf '%%%02X' "$((byte & 255))"
        ;;
    esac
  done
}

url_host="$DB_HOST"
if [[ "$url_host" == *:* && "$url_host" != \[*\] ]]; then
  url_host="[$url_host]"
fi
export DATABASE_URL="postgres://$(urlencode "$DB_USER"):$(urlencode "$DB_PASSWORD")@${url_host}:${DB_PORT}/$(urlencode "$DB_NAME")"
sqlx database create

if [[ -d "$PROJECT_ROOT/migrations" ]]; then
  sqlx migrate run --source "$PROJECT_ROOT/migrations"
fi

printf '数据库 %s 已就绪（%s:%s）。\n' "$DB_NAME" "$DB_HOST" "$DB_PORT"
