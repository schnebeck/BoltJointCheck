#!/usr/bin/env python3
# BoltJointCheck - tools/fem_reference/check_plates.py
# Plate resilience of free plates under one bolt, for comparison with the FE kernel.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Opus 5.5
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Usage: check_plates.py [output folder] [edge length at the rings in mm]

Two steel plates, 15 and 20 mm thick, round with the outer diameter D_A,
under an M12 bolt in a hole of 13.5 mm with d_W = 16.6 mm (see
`plates_model`). Prints delta_P for the distributing (pressure) and the
rigid coupling, for D_A = 120 and 40 mm and for D_A = 120 mm with a chamfer
of d_ha = 15 mm. Before every calculation the volume of the mesh is checked
against the volume of the body: a hole that the mesher filled, or a ring
that reaches into it, shows there first.
"""

import math
import pathlib
import re
import sys

import external
import mesh as meshes
import plates_model
import run

CCX_SECONDS = 1800
NODE_LIMIT = 3_000_000
VOLUME_PERCENT = 0.5
BASE = {"t1": 20.0, "t2": 15.0, "rh": 6.75, "rw": 8.3}
CASES = (
    ("D_A 120", dict(BASE, R=60.0)),
    ("D_A 40", dict(BASE, R=20.0)),
    ("D_A 120, d_ha 15", dict(BASE, R=60.0, rc=7.5)),
)


def body_volume(g):
    t = g["t1"] + g["t2"]
    whole = math.pi / 4 * (g["R"] ** 2 - g["rh"] ** 2) * t
    c = max(g.get("rc", 0.0) - g["rh"], 0.0)
    # Two 45 degree chamfers: rings of the cross section c^2 / 2 at the
    # radius rh + c / 3.
    chamfers = 2 * (c * c / 2) * (math.pi / 2) * (g["rh"] + c / 3)
    return whole - chamfers


def mesh_volume(mesh):
    total = 0.0
    for nodes in mesh.elements.values():
        a, b, c, d = (mesh.nodes[n] for n in nodes[:4])
        u = [b[i] - a[i] for i in range(3)]
        v = [c[i] - a[i] for i in range(3)]
        w = [d[i] - a[i] for i in range(3)]
        cross = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]
        total += abs(sum(cross[i] * w[i] for i in range(3))) / 6
    return total


def energy(path):
    text = path.read_text(encoding="utf-8", errors="replace")
    found = re.findall(r"total internal energy.*?\n\s*([-+0-9.Ee]+)", text)
    return float(found[-1]) if found else None


def solve(folder, mesh, g, load):
    (folder / f"{load}.inp").write_text(plates_model.deck(mesh, g, load), encoding="utf-8")
    arguments = external.command("ccx") + [load]
    code = external.run(f"ccx {load}", arguments, CCX_SECONDS, folder / f"{load}.log", folder)
    found = energy(folder / f"{load}.dat") if code == 0 else None
    return None if found is None else found / (2 * plates_model.FORCE**2)


def main():
    output = pathlib.Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else run.OUTPUT
    size = float(sys.argv[2]) if len(sys.argv) > 2 else 0.5
    rows = []
    passed = True
    for index, (label, g) in enumerate(CASES):
        folder = output / f"check-plates-{index}"
        folder.mkdir(parents=True, exist_ok=True)
        script = folder / "model.geo"
        script.write_text(plates_model.geometry(g, size), encoding="utf-8")
        meshes.generate(script, folder / "model.msh", folder / "gmsh.log")
        mesh = meshes.read(folder / "model.msh", NODE_LIMIT)
        expected, meshed = body_volume(g), mesh_volume(mesh)
        off = 100 * (meshed / expected - 1)
        print(f"{label}: {len(mesh.nodes)} nodes, volume {meshed:.1f} of {expected:.1f} mm^3 ({off:+.2f} %)")
        if abs(off) > VOLUME_PERCENT:
            passed = False
            continue
        values = [solve(folder, mesh, g, load) for load in ("pressure", "rigid")]
        rows.append((label, values))
    print("delta_P in 1e-6 mm/N | distributing | rigid")
    for label, values in rows:
        shown = ["none" if v is None else f"{v * 1e6:.3f}" for v in values]
        print(f"{label} | {shown[0]} | {shown[1]}")
    print("passed" if passed else "failed: the mesh does not have the volume of the body")
    return 0 if passed else 1


if __name__ == "__main__":
    sys.exit(main())
