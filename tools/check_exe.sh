#!/usr/bin/env bash
# BoltJointCheck - tools/check_exe.sh
# Checks that the Windows program is one self-contained file: every library it
# imports belongs to Windows itself.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Fable 5.2
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Usage: tools/check_exe.sh <program.exe>

set -euo pipefail

# Libraries that every supported Windows installation holds.
SYSTEM_LIBRARIES="advapi32 bcrypt bcryptprimitives combase comctl32 comdlg32
crypt32 dwmapi dwrite dxgi d3d11 d3d12 d3dcompiler_47 gdi32 imm32 kernel32
msvcrt ntdll ole32 oleaut32 opengl32 propsys setupapi shcore shell32 shlwapi
uiautomationcore user32 userenv uxtheme version winmm ws2_32"

PROGRAM="${1:?usage: check_exe.sh <program.exe>}"
OBJDUMP="x86_64-w64-mingw32-objdump"
command -v "$OBJDUMP" >/dev/null || OBJDUMP="objdump"

imports=$(timeout 60 "$OBJDUMP" -p "$PROGRAM" |
    sed -n 's/^[[:space:]]*DLL Name: //p' | tr 'A-Z' 'a-z' | sort -u)
if [ -z "$imports" ]; then
    echo "check_exe: no import table found in $PROGRAM" >&2
    exit 1
fi

foreign=0
count=0
for library in $imports; do
    count=$((count + 1))
    name="${library%.dll}"
    case "$name" in
        api-ms-win-*) continue ;;
    esac
    if ! grep -qw -- "$name" <<<"$SYSTEM_LIBRARIES"; then
        echo "check_exe: $library does not belong to Windows" >&2
        foreign=$((foreign + 1))
    fi
done

if [ "$foreign" -gt 0 ]; then
    echo "check_exe: $PROGRAM needs $foreign further file(s)" >&2
    exit 1
fi
echo "check_exe: $PROGRAM imports $count libraries, all part of Windows"
