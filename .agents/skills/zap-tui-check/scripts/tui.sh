#!/usr/bin/env bash
# Drive Zap's TUI in tmux with isolated data. See ../SKILL.md.
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)
root=$(cd "$here/../../../.." && pwd -P)
cd "$root"

state="$root/target/tui-check"
home="$state/home"
# One tmux server per checkout, separate from the user's own tmux.
socket="zap-tui-$(printf '%s' "$root" | cksum | cut -d' ' -f1)"

tm() { tmux -L "$socket" -f /dev/null "$@"; }
running() { tm has-session -t zap 2>/dev/null; }
need_running() { running || { echo "Zap is not running. Run: tui.sh start" >&2; exit 1; }; }
screen() { tm capture-pane -p "$@" -t zap:app; }

stop() {
    # The stub server runs inside tmux too, so this ends both.
    tm kill-server 2>/dev/null || true
    rm -rf "$state"
}

wait_for() {
    for _ in $(seq 100); do
        # No pipe to grep -q: under pipefail an early match can look like a failure.
        if [[ "$(screen)" == *"$1"* ]]; then return 0; fi
        sleep 0.1
    done
    return 1
}

start() {
    command -v tmux >/dev/null || { echo "tmux is required" >&2; exit 1; }
    command -v python3 >/dev/null || { echo "python3 is required" >&2; exit 1; }
    cargo build --quiet
    local bin="${CARGO_TARGET_DIR:-$root/target}/debug/zap"

    stop
    mkdir -p "$home/.zap" "$state/bin"

    # Stand-ins for the clipboard tools, so `y` never touches the user's clipboard.
    local tool
    for tool in wl-copy xclip xsel pbcopy; do
        printf '#!/bin/sh\nexec cat > "%s"\n' "$state/clipboard" > "$state/bin/$tool"
        chmod +x "$state/bin/$tool"
    done

    tm new-session -d -s zap -n stub -x "${COLS:-120}" -y "${ROWS:-35}" \
        python3 "$here/stub.py" "$state/port"
    for _ in $(seq 50); do [ -s "$state/port" ] && break; sleep 0.1; done
    [ -s "$state/port" ] || { echo "stub server did not start" >&2; stop; exit 1; }

    cat > "$home/.zap/environment.json" <<JSON
[{"name": "dev", "vars": {"host": "http://127.0.0.1:$(cat "$state/port")", "token": "stub-token"}}]
JSON
    cat > "$home/.zap/request.json" <<'JSON'
{
  "echo-get": {"method": "GET", "url": "{{host}}/echo", "headers": ["Authorization: Bearer {{token}}"], "body": null},
  "echo-post": {"method": "POST", "url": "{{host}}/echo", "headers": ["Content-Type: application/json"], "body": "{\"token\":\"{{token}}\"}"},
  "slow": {"method": "GET", "url": "{{host}}/slow", "headers": [], "body": null},
  "long": {"method": "GET", "url": "{{host}}/long", "headers": [], "body": null},
  "error-500": {"method": "GET", "url": "{{host}}/error", "headers": [], "body": null}
}
JSON

    # Keep a shell open after Zap exits, so its exit code and any panic stay visible.
    # shellcheck disable=SC2016
    tm new-window -t zap -n app -e "HOME=$home" -e "ZAP_HOME=$home/.zap" \
        -e "WAYLAND_DISPLAY=stub" \
        sh -c 'PATH="$2" "$1"; echo "zap exit: $?"; exec sh' \
        sh "$bin" "${CLIPBOARD_PATH:-$state/bin:$PATH}"
    wait_for "echo-get" || { screen; echo "Zap did not draw its request list" >&2; exit 1; }
    screen
}

cmd=${1:-}
shift || true
case "$cmd" in
    start) start ;;
    keys) need_running; tm send-keys -t zap:app "$@"; sleep 0.3; screen ;;
    wait)
        need_running
        if wait_for "${1:?text to wait for}"; then screen
        else screen; echo "not found within 10 s: $1" >&2; exit 1; fi ;;
    screen) need_running; screen ;;
    clipboard) if [ -f "$state/clipboard" ]; then cat "$state/clipboard"; else echo "(nothing copied)"; fi ;;
    colors) need_running; screen -e ;;
    stop) stop ;;
    *) echo "usage: tui.sh start | keys KEY... | wait TEXT | screen | colors | clipboard | stop" >&2; exit 2 ;;
esac
