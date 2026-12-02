#!/usr/bin/env bash
# Informal local benchmark: Laravel Rust vs Laravel PHP (Octane + FrankenPHP).
# Same machine, same MySQL, same 200-row dataset, run one app at a time.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="$ROOT/bench/results"
DURATION="${DURATION:-20s}"
CONNECTIONS="${CONNECTIONS:-50}"
WORKERS="${WORKERS:-4}"
mkdir -p "$OUT"

. ~/.cargo/env

wait_for() {
    for _ in $(seq 1 60); do curl -fs "$1" >/dev/null 2>&1 && return 0; sleep 0.5; done
    echo "server at $1 never came up" >&2; return 1
}

rss_mb() {
    # Sum resident memory of a process tree, in MB.
    local pids; pids=$(pgrep -f "$1" | tr '\n' ',' | sed 's/,$//')
    ps -o rss= -p "$pids" | awk '{s+=$1} END {printf "%.0f", s/1024}'
}

hit() {
    local name=$1 url=$2
    oha --no-tui -z 3s -c "$CONNECTIONS" "$url" >/dev/null           # warm-up
    oha --no-tui -z "$DURATION" -c "$CONNECTIONS" --output-format json "$url" > "$OUT/$name.json"
    python3 - "$OUT/$name.json" "$name" <<'PY'
import json, sys
d = json.load(open(sys.argv[1]))
s, p = d["summary"], d["latencyPercentiles"]
codes = d.get("statusCodeDistribution", {})
print(f'{sys.argv[2]:<22} {s["requestsPerSec"]:>9.0f} req/s   p50 {p["p50"]*1000:6.1f} ms   p95 {p["p95"]*1000:6.1f} ms   p99 {p["p99"]*1000:6.1f} ms   status {codes}')
PY
}

echo "== Laravel Rust (release binary, port 8000)"
cd "$ROOT/rust-app"
APP_ENV=production APP_DEBUG=false LOG_LEVEL=warn APP_URL=http://127.0.0.1:8000 ./target/release/rust-app > "$OUT/rust-server.log" 2>&1 &
RUST_PID=$!
wait_for http://127.0.0.1:8000/up
echo "idle memory: $(rss_mb target/release/rust-app) MB"
hit rust-list   http://127.0.0.1:8000/api/tasks
hit rust-show   http://127.0.0.1:8000/api/tasks/1
echo "memory after load: $(rss_mb target/release/rust-app) MB"
kill $RUST_PID; wait $RUST_PID 2>/dev/null || true

echo "== Laravel PHP (Octane + FrankenPHP, $WORKERS workers, port 8001)"
cd "$ROOT/php-app"
export APP_ENV=production APP_DEBUG=false LOG_LEVEL=warning APP_URL=http://127.0.0.1:8001
php artisan optimize >/dev/null
APP_ENV=production APP_DEBUG=false LOG_LEVEL=warning \
    php artisan octane:start --server=frankenphp --port=8001 --workers="$WORKERS" > "$OUT/php-server.log" 2>&1 &
PHP_PID=$!
wait_for http://127.0.0.1:8001/up
echo "idle memory: $(rss_mb frankenphp) MB"
hit php-list    http://127.0.0.1:8001/api/tasks
hit php-show    http://127.0.0.1:8001/api/tasks/1
echo "memory after load: $(rss_mb frankenphp) MB"
kill $PHP_PID; wait $PHP_PID 2>/dev/null || true
pkill -f "frankenphp" || true
php artisan optimize:clear >/dev/null
