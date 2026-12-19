#!/usr/bin/env python3
# BoltJointCheck - tools/fem_reference/check_solid.py
# Resilience of solid bolt and plates together under the preload, axisymmetric.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Opus 5.5
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Usage: check_solid.py [output folder] [edge length at the bearings in mm] [case]...

The solid bolt M12 with nut of `solid_model` in the plates of
`check_plates.py` (15 and 20 mm, D_A = 120 mm, hole 13.5 mm):

- "plates" as in `cases/solid-plates.bjc`,
- "washers" the same with washers ISO 7089 under head and nut, as in
  `cases/solid-washers.bjc`,
- "rigid" the plates of "plates" with a ten thousand times higher
  modulus, which leave the bolt alone.

The cut faces of the bolt are pulled together by an even traction. The
two plates are tied to each other; washers touch the plates with
friction. The outer face of the nut side plate is held, and the outer
face of the head side plate moves as one rigid ring, as
`[joint.fem.support]` and `[joint.fem.load]` of both case files have it.
Prints the approach of the cut faces over the force, the sum
delta_S + delta_P that the FE kernel reports for a solid bolt, and the
approach of the two bearing rings on the plates or washers, its delta_P.
"""

import math
import pathlib
import sys

import check_thread
import external
import run
import solid_model

CCX_SECONDS = 1800
FRICTION = 0.12
PENALTY = 5e6
STICK = 1e5
EPS = 1e-6
M12 = {"F": 21817.7, "d": 12.0, "rc": 4.9265, "rw": 8.3, "rh": 6.75, "k": 7.5, "m": 10.8, "ls": 25.0,
       "ta": 20.0, "tb": 15.0, "R": 60.0}
CASES = {
    "plates": M12,
    "washers": dict(M12, wh=2.5, wi=6.5, wo=12.0),
    "rigid": dict(M12, Ep=205e7),
}


def faces(nodes, elements, group, height, low, high):
    return check_thread.sides(
        nodes, elements, group, lambda p: abs(p[1] - height) < EPS and low - EPS <= p[0] <= high + EPS)


def pair(out, name, slave, master, tied):
    """A tie or a contact pair with friction between the two faces."""
    out += [f"*SURFACE, NAME=S{name}, TYPE=ELEMENT"] + [f"{e}, S{s}" for e, s, _ in slave]
    out += [f"*SURFACE, NAME=M{name}, TYPE=ELEMENT"] + [f"{e}, S{s}" for e, s, _ in master]
    if tied:
        out += [f"*TIE, NAME=T{name}", f"S{name}, M{name}"]
    else:
        out += ["*CONTACT PAIR, INTERACTION=TOUCH, TYPE=SURFACE TO SURFACE", f"S{name}, M{name}"]


def deck(nodes, elements, g):
    """CalculiX input with the contacts of plates and washers and the
    traction on the cut faces."""
    head, nut, shank, cut = solid_model.levels(g)
    radius = g["rc"] if cut < shank else g["d"] / 2
    top = g["tb"] + g["ta"]
    groups = sorted({owner for owner, _ in elements.values()})
    out = ["*NODE, NSET=NALL"] + [f"{n}, {p[0]:.9g}, {p[1]:.9g}" for n, p in nodes.items()]
    for group in groups:
        out.append(f"*ELEMENT, TYPE=CAX6, ELSET={group}")
        out += [f"{e}, " + ", ".join(str(k) for k in n) for e, (owner, n) in elements.items() if owner == group]
    down = faces(nodes, elements, "UPPER", cut, 0.0, radius)
    up = faces(nodes, elements, "LOWER", cut, 0.0, radius)
    out += ["*NSET, NSET=AXIS"] + [str(n) for n, p in nodes.items() if p[0] < EPS]
    out += ["*NSET, NSET=NDOWN"] + sorted({str(k) for *_, f in down for k in f})
    out += ["*NSET, NSET=NUP"] + sorted({str(k) for *_, f in up for k in f})
    out += ["*MATERIAL, NAME=STEEL", "*ELASTIC", f"{g.get('Eb', check_thread.MODULUS)}, {check_thread.POISSON}"]
    out += ["*MATERIAL, NAME=PLATE", "*ELASTIC", f"{g.get('Ep', check_thread.MODULUS)}, {check_thread.POISSON}"]
    out += [f"*SOLID SECTION, ELSET={group}, MATERIAL={'PLATE' if group.startswith('PLATE') else 'STEEL'}" for group in groups]
    out += ["*SURFACE INTERACTION, NAME=TOUCH", "*SURFACE BEHAVIOR, PRESSURE-OVERCLOSURE=LINEAR", f"{PENALTY:g}"]
    out += ["*FRICTION", f"{FRICTION}, {STICK:g}"]
    contacts = 0
    pairs = [("JOINT", "PLATEA", "PLATEB", g["tb"], g["rh"], g["R"])]
    if g.get("wh", 0.0) > 0:
        pairs += [("HEAD", "WASHERA", "PLATEA", top, g["wi"], g["wo"]), ("NUT", "WASHERB", "PLATEB", 0.0, g["wi"], g["wo"])]
    for name, slave, master, height, low, high in pairs:
        found = faces(nodes, elements, slave, height, low, high)
        pair(out, name, found, faces(nodes, elements, master, height, g["rh"], g["R"]), name == "JOINT")
        contacts += len(found)
    rim = [n for n, p in nodes.items() if abs(p[0] - g["R"]) < EPS and -EPS <= p[1] <= g["tb"] + EPS]
    out += ["*NSET, NSET=RIM"] + [str(n) for n in rim]
    # The load face: the rim of the head side plate moves as one rigid ring.
    load = [n for n, p in nodes.items() if abs(p[0] - g["R"]) < EPS and g["tb"] + EPS < p[1] <= top + EPS]
    out += ["*NSET, NSET=LOAD"] + [str(n) for n in load]
    out += ["*EQUATION"]
    for n in load[1:]:
        out += ["2", f"{n}, 2, 1.0, {load[0]}, 2, -1.0"]
    out += ["*STEP, INC=200", "*STATIC", "0.1, 1.0", "*BOUNDARY", "AXIS, 1, 1", "RIM, 1, 2", "LOAD, 1, 1"]
    traction = g["F"] / (math.pi * radius**2)
    out.append("*DLOAD")
    out += [f"{e}, P{s}, {-traction:.9g}" for e, s, _ in down + up]
    wh = g.get("wh", 0.0)
    head_ring = faces(nodes, elements, "WASHERA" if wh > 0 else "PLATEA", top + wh, g["rh"], g["rw"])
    nut_ring = faces(nodes, elements, "WASHERB" if wh > 0 else "PLATEB", -wh, g["rh"], g["rw"])
    out += ["*NSET, NSET=NHEAD"] + sorted({str(k) for *_, f in head_ring for k in f})
    out += ["*NSET, NSET=NNUT"] + sorted({str(k) for *_, f in nut_ring for k in f})
    out += ["*NODE PRINT, NSET=NDOWN", "U", "*NODE PRINT, NSET=NUP", "U"]
    out += ["*NODE PRINT, NSET=NHEAD", "U", "*NODE PRINT, NSET=NNUT", "U", "*END STEP"]
    return "\n".join(out) + "\n", down, up, contacts, head_ring, nut_ring


def solve(output, size, name):
    g = CASES[name]
    folder = output / f"check-solid-{name}"
    folder.mkdir(parents=True, exist_ok=True)
    (folder / "model.geo").write_text(solid_model.geometry(g, size), encoding="utf-8")
    arguments = external.command("gmsh") + ["-2", "model.geo", "-o", "model.msh"]
    if external.run("gmsh", arguments, 600, folder / "gmsh.log", folder) != 0:
        return None
    nodes, elements = check_thread.read(folder / "model.msh")
    text, down, up, contacts, head_ring, nut_ring = deck(nodes, elements, g)
    print(f"{name}: {len(nodes)} nodes, {len(elements)} elements, {contacts} contact faces")
    (folder / "solid.inp").write_text(text, encoding="utf-8")
    code = external.run("ccx solid", external.command("ccx") + ["solid"], CCX_SECONDS, folder / "solid.log", folder)
    if code != 0:
        return None
    sinking = check_thread.mean_lift(nodes, down, check_thread.lifts(folder / "solid.dat", "NDOWN"))
    rising = check_thread.mean_lift(nodes, up, check_thread.lifts(folder / "solid.dat", "NUP"))
    pressed = check_thread.mean_lift(nodes, head_ring, check_thread.lifts(folder / "solid.dat", "NHEAD"))
    lifted = check_thread.mean_lift(nodes, nut_ring, check_thread.lifts(folder / "solid.dat", "NNUT"))
    print(f"{name}: plates between the bearing rings {(lifted - pressed) / g['F'] * 1e6:.4f} 1e-6 mm/N")
    return (rising - sinking) / g["F"]


def main():
    output = pathlib.Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else run.OUTPUT
    size = float(sys.argv[2]) if len(sys.argv) > 2 else 0.1
    names = sys.argv[3:] or list(CASES)
    rows = [(name, solve(output, size, name)) for name in names]
    print("delta_S + delta_P in 1e-6 mm/N")
    for name, value in rows:
        print(f"{name} | {'none' if value is None else f'{value * 1e6:.4f}'}")
    return 0 if all(value is not None for _, value in rows) else 1


if __name__ == "__main__":
    sys.exit(main())
