#!/usr/bin/env python3
# BoltJointCheck - tools/fem_reference/check_tapped.py
# Plate resilience of a plate on a base body under one tapped bolt, for comparison with the FE kernel.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Opus 5.5
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Usage: check_tapped.py [output folder] [edge length at the rings in mm]

A steel plate of 20 mm on a steel base body of 40 mm, both round with
D_A = 120 mm, under an M12 bolt in a hole of 13.5 mm through both, with
d_W = 16.6 mm and 17.5 mm of engaged length (see `tapped_model`). Prints
delta_P under even pressure on the head ring and even shear on the wall
of the engaged length, the definition of the distributing coupling.
"""

import pathlib
import sys

import external
import mesh as meshes
import run
import tapped_model
from check_plates import energy, mesh_volume

CCX_SECONDS = 1800
NODE_LIMIT = 3_000_000
VOLUME_PERCENT = 0.5
CASES = (("D_A 120, l_e 17.5", {"tb": 40.0, "tp": 20.0, "le": 17.5, "rh": 6.75, "rw": 8.3, "R": 60.0}),)


def main():
    output = pathlib.Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else run.OUTPUT
    size = float(sys.argv[2]) if len(sys.argv) > 2 else 0.5
    passed = True
    rows = []
    for index, (label, g) in enumerate(CASES):
        folder = output / f"check-tapped-{index}"
        folder.mkdir(parents=True, exist_ok=True)
        script = folder / "model.geo"
        script.write_text(tapped_model.geometry(g, size), encoding="utf-8")
        meshes.generate(script, folder / "model.msh", folder / "gmsh.log")
        mesh = meshes.read(folder / "model.msh", NODE_LIMIT)
        expected, meshed = tapped_model.volume(g), mesh_volume(mesh)
        off = 100 * (meshed / expected - 1)
        print(f"{label}: {len(mesh.nodes)} nodes, volume {meshed:.1f} of {expected:.1f} mm^3 ({off:+.2f} %)")
        if abs(off) > VOLUME_PERCENT:
            passed = False
            continue
        text, ring, wall = tapped_model.deck(mesh, g)
        print(f"  {ring} faces on the head ring, {wall} on the wall")
        (folder / "wall.inp").write_text(text, encoding="utf-8")
        code = external.run("ccx wall", external.command("ccx") + ["wall"], CCX_SECONDS, folder / "wall.log", folder)
        found = energy(folder / "wall.dat") if code == 0 else None
        rows.append((label, None if found is None else found / (2 * tapped_model.FORCE**2)))
    print("delta_P in 1e-6 mm/N | wall")
    for label, value in rows:
        print(f"{label} | {'none' if value is None else f'{value * 1e6:.3f}'}")
    print("passed" if passed else "failed: the mesh does not have the volume of the body")
    return 0 if passed else 1


if __name__ == "__main__":
    sys.exit(main())
