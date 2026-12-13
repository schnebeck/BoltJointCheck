#!/bin/sh
# MCalc - packaging/linux/install.sh
# Installs the program for the current user: binary, icon and desktop entry,
# so that the desktop shows the program's icon on its window.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Opus 5.5
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Usage: sh install.sh            (from the folder holding mcalc, mcalc.png
#                                  and mcalc.desktop)
#        sh install.sh --remove
set -eu
HERE=$(cd "$(dirname "$0")" && pwd)
BIN="$HOME/.local/bin"
ICONS="$HOME/.local/share/icons/hicolor/256x256/apps"
APPS="$HOME/.local/share/applications"

# Plasma reads menu entries from its service cache and keeps looked-up
# icons, also missing ones, in memory: rebuild the cache and tell the
# running programs to load their icons anew.
refresh_desktop() {
    command -v kbuildsycoca6 >/dev/null && kbuildsycoca6 >/dev/null 2>&1 || true
    command -v dbus-send >/dev/null && dbus-send --session --type=signal \
        /KIconLoader org.kde.KIconLoader.iconChanged int32:0 2>/dev/null || true
}

if [ "${1:-}" = "--remove" ]; then
    rm -f "$BIN/mcalc" "$ICONS/mcalc.png" "$APPS/mcalc.desktop"
    refresh_desktop
    echo "MCalc removed."
    exit 0
fi

mkdir -p "$BIN" "$ICONS" "$APPS"
install -m 755 "$HERE/mcalc" "$BIN/mcalc"
install -m 644 "$HERE/mcalc.png" "$ICONS/mcalc.png"
sed "s|^Exec=mcalc|Exec=$BIN/mcalc|" "$HERE/mcalc.desktop" > "$APPS/mcalc.desktop"
command -v update-desktop-database >/dev/null && update-desktop-database "$APPS" 2>/dev/null || true
command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q "$HOME/.local/share/icons/hicolor" 2>/dev/null || true
refresh_desktop
echo "MCalc installed in $BIN; start it from the application menu."
