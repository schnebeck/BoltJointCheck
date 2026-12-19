#!/usr/bin/env bash
# BoltJointCheck - tools/screenshot.sh
# Starts the GUI on a virtual display and saves captures to dist/.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Fable 5.2
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Usage: tools/screenshot.sh [project.bjc] [x y [sx sy notches]]
# With a project file the program opens it at the start.
# With coordinates the pointer clicks there and a second capture follows.
# With a second position the wheel turns down there by the given number of
# notches and a third capture follows.

set -euo pipefail

SIZE="1500x950"
STARTUP_SECONDS=6
SETTLE_SECONDS=2
OUT_DIR="dist"
BINARY="target/debug/boltjointcheck"

INSIDE_FLAG="--inside-display"

capture() {
    timeout 20 import -window root "$OUT_DIR/$1"
    echo "saved $OUT_DIR/$1"
}

session() {
    # Software rendering: the container has no GPU.
    export LIBGL_ALWAYS_SOFTWARE=1
    "$BINARY" ${SHOT_PROJECT:+"$SHOT_PROJECT"} &
    local app_pid=$!
    sleep "$STARTUP_SECONDS"
    if ! kill -0 "$app_pid" 2>/dev/null; then
        echo "application ended during startup" >&2
        return 1
    fi
    capture shot.png
    if [ "$#" -ge 2 ]; then
        timeout 10 xdotool mousemove "$1" "$2" click 1
        sleep "$SETTLE_SECONDS"
        capture shot-click.png
    fi
    if [ "$#" -eq 5 ]; then
        timeout 20 xdotool mousemove "$3" "$4" click --repeat "$5" --delay 80 5
        sleep "$SETTLE_SECONDS"
        capture shot-scroll.png
    fi
    kill "$app_pid"
    wait "$app_pid" 2>/dev/null || true
}

# The script calls itself once more inside the virtual display.
if [ "${1:-}" = "$INSIDE_FLAG" ]; then
    shift
    session "$@"
    exit
fi

if [[ "${1:-}" == *.bjc ]]; then
    export SHOT_PROJECT="$1"
    shift
fi

mkdir -p "$OUT_DIR"
timeout 90 xvfb-run --auto-servernum --server-args="-screen 0 ${SIZE}x24" \
    "$0" "$INSIDE_FLAG" "$@"
