#!/bin/sh
# BoltJointCheck - packaging/linux/install.sh
# Installs the program for the current user: binary, icon and desktop entry,
# so that the desktop shows the program's icon on its window.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Opus 5.5
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Usage: sh install.sh            (from the folder holding boltjointcheck and
#                                  its files .png, .desktop and .xml)
#        sh install.sh --remove
#
# An installed MCalc, the name of the versions 1.x, is removed; its settings
# and project files stay.
set -eu
HERE=$(cd "$(dirname "$0")" && pwd)
BIN="$HOME/.local/bin"
ICONS="$HOME/.local/share/icons/hicolor/256x256/apps"
APPS="$HOME/.local/share/applications"
MIME="$HOME/.local/share/mime"

# Plasma reads menu entries from its service cache and keeps looked-up
# icons, also missing ones, in memory: rebuild the cache and tell the
# running programs to load their icons anew. The databases of menu entries
# and file types tell which program opens a project file.
refresh_desktop() {
    command -v update-desktop-database >/dev/null && update-desktop-database "$APPS" 2>/dev/null || true
    command -v update-mime-database >/dev/null && update-mime-database "$MIME" 2>/dev/null || true
    command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q "$HOME/.local/share/icons/hicolor" 2>/dev/null || true
    command -v kbuildsycoca6 >/dev/null && kbuildsycoca6 >/dev/null 2>&1 || true
    command -v dbus-send >/dev/null && dbus-send --session --type=signal \
        /KIconLoader org.kde.KIconLoader.iconChanged int32:0 2>/dev/null || true
}

# Removes the installed files of the program with the given name.
remove_program() {
    rm -f "$BIN/$1" "$ICONS/$1.png" "$APPS/$1.desktop" "$MIME/packages/$1.xml"
}

if [ "${1:-}" = "--remove" ]; then
    remove_program boltjointcheck
    refresh_desktop
    echo "BoltJointCheck removed."
    exit 0
fi

mkdir -p "$BIN" "$ICONS" "$APPS" "$MIME/packages"
install -m 755 "$HERE/boltjointcheck" "$BIN/boltjointcheck"
install -m 644 "$HERE/boltjointcheck.png" "$ICONS/boltjointcheck.png"
install -m 644 "$HERE/boltjointcheck.xml" "$MIME/packages/boltjointcheck.xml"
sed "s|^Exec=boltjointcheck|Exec=$BIN/boltjointcheck|" "$HERE/boltjointcheck.desktop" > "$APPS/boltjointcheck.desktop"
remove_program mcalc
refresh_desktop
echo "BoltJointCheck installed in $BIN; start it from the application menu."
