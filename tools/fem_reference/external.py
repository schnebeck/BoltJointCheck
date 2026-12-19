# BoltJointCheck - tools/fem_reference/external.py
# Calls of gmsh and CalculiX with a time limit and progress lines.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Fable 5.2
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Finds the two programs and runs them one at a time.

The programs of the FreeCAD Flatpak are used when it is installed, otherwise
those on the search path. BJC_FEM_GMSH and BJC_FEM_CCX name other
commands. Every call runs under `timeout`, reports the elapsed time while it
waits and ends when the limit is reached.
"""

import os
import shlex
import shutil
import subprocess
import time

FLATPAK_APP = "org.freecad.FreeCAD"
PROBE_SECONDS = 30
POLL_SECONDS = 2.0
REPORT_SECONDS = 30.0
KILL_AFTER_SECONDS = 10
TIMED_OUT = 124


def flatpak_installed():
    if shutil.which("flatpak") is None:
        return False
    probe = subprocess.run(
        ["flatpak", "info", FLATPAK_APP],
        capture_output=True,
        timeout=PROBE_SECONDS,
        check=False,
    )
    return probe.returncode == 0


def command(name, threads=None):
    """Command line that starts `name`, which is "gmsh" or "ccx", with
    `threads` threads or as many as the machine has."""
    given = os.environ.get(f"BJC_FEM_{name.upper()}")
    if given:
        return shlex.split(given)
    if flatpak_installed():
        threads = threads or os.cpu_count() or 1
        return [
            "flatpak",
            "run",
            f"--env=OMP_NUM_THREADS={threads}",
            f"--env=CCX_NPROC_EQUATION_SOLVER={threads}",
            f"--command={name}",
            FLATPAK_APP,
        ]
    if shutil.which(name):
        return [name]
    raise RuntimeError(f"no {name}: install the FreeCAD Flatpak or set BJC_FEM_{name.upper()}")


def last_line(path):
    try:
        with open(path, "r", encoding="utf-8", errors="replace") as source:
            lines = source.read().splitlines()
    except OSError:
        return ""
    return lines[-1].strip() if lines else ""


def run(label, arguments, limit, log_path, folder, watch=None):
    """Runs a program in `folder` and returns its exit code; 124 means the
    limit hit.

    The output goes to `log_path`, files the program writes beside its job
    land in `folder`. Every half minute a line tells the elapsed time and the
    last line of the file `watch`.
    """
    wrapped = ["timeout", "-k", str(KILL_AFTER_SECONDS), str(int(limit))] + arguments
    start = time.monotonic()
    reported = start
    with open(log_path, "w", encoding="utf-8") as log:
        process = subprocess.Popen(wrapped, stdout=log, stderr=subprocess.STDOUT, cwd=folder)
        deadline = start + limit + 2 * KILL_AFTER_SECONDS + PROBE_SECONDS
        while process.poll() is None:
            time.sleep(POLL_SECONDS)
            now = time.monotonic()
            if now - reported >= REPORT_SECONDS:
                state = last_line(watch) if watch else ""
                print(f"  {label}: {now - start:5.0f} s  {state}", flush=True)
                reported = now
            if now > deadline:
                process.kill()
                process.wait(timeout=PROBE_SECONDS)
                return TIMED_OUT
    elapsed = time.monotonic() - start
    print(f"  {label}: ended after {elapsed:.0f} s with code {process.returncode}", flush=True)
    return process.returncode
