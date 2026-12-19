# BoltJointCheck - docker/Dockerfile
# Toolchain image: Rust for Linux and Windows (MinGW), text checks, headless GUI capture.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Fable 5.2
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later

# Debian 12 keeps the glibc requirement of the Linux binary low.
FROM rust:1.96-bookworm

# mingw-w64: linker and import libraries for x86_64-pc-windows-gnu.
# hunspell + dictionary: spelling check of the localization files.
# xvfb, Mesa, ImageMagick, xdotool: run the GUI without a display and capture it.
RUN apt-get update \
 && apt-get install -y --no-install-recommends \
      mingw-w64 \
      python3 \
      hunspell \
      hunspell-de-de \
      xvfb \
      xauth \
      xdotool \
      imagemagick \
      libgl1 \
      libgl1-mesa-dri \
      libegl1 \
      libgles2 \
      mesa-vulkan-drivers \
      libxkbcommon0 \
      libxkbcommon-x11-0 \
      libx11-xcb1 \
      libxcursor1 \
      libxi6 \
      libxrandr2 \
 && rm -rf /var/lib/apt/lists/*

RUN rustup target add x86_64-pc-windows-gnu \
 && rustup component add clippy rustfmt

WORKDIR /work
