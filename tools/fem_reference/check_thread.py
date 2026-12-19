#!/usr/bin/env python3
# BoltJointCheck - tools/fem_reference/check_thread.py
# Resilience of plate, base body, thread and bolt below the head of a tapped bolt, axisymmetric.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Opus 5.5
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Usage: check_thread.py [output folder] [edge length at the thread in mm] [case]...

Steel plates on steel base bodies of D_A = 120 mm with a bolt in a cut
thread of the base body (see `thread_model`): the bodies of
`check_tapped.py` with an M12 x 1.75 ("m12"), the same with a plate of
10 mm ("m12-thin") or 10.5 mm of engaged length ("m12-short"), and an
M20 x 2.5 under a plate of 30 mm on a base body of 60 mm ("m20"). Prints
the resilience between the head ring and the top face of the bolt:
delta_P together with the bolt below the head, its thread and the base
body around it.
"""

import math
import pathlib
import re
import sys

import external
import run
import thread_model

CCX_SECONDS = 1800
MODULUS = 205000.0
POISSON = 0.3
FRICTION = 0.12
PENALTY = 5e6
STICK = 1e5
EPS = 1e-6
SIDES = ((0, 1, 3), (1, 2, 4), (2, 0, 5))
M12 = {"F": 21817.7, "d": 12.0, "P": 1.75, "le": 17.5, "tb": 40.0, "tp": 20.0, "ls": 10.0, "rh": 6.75, "rw": 8.3, "R": 60.0}
CASES = {
    "m12": M12,
    "m12-thin": dict(M12, F=19902.3, tp=10.0, ls=5.0),
    "m12-short": dict(M12, le=10.5),
    "m20": {"F": 72296.9, "d": 20.0, "P": 2.5, "le": 30.0, "tb": 60.0, "tp": 30.0, "ls": 15.0, "rh": 11.0, "rw": 14.1, "R": 60.0},
}
# F is the preload as the FE kernel takes it from the utilisation of the bolt.


def read(path):
    """Nodes (r, z) and six-node triangles with their physical group."""
    text = path.read_text(encoding="utf-8").split("$")
    blocks = {part.split("\n", 1)[0]: part.split("\n")[1:] for part in text}
    names = {int(line.split()[1]): line.split()[2].strip('"') for line in blocks["PhysicalNames"][1:] if line.strip()}
    nodes = {}
    for line in blocks["Nodes"][1:]:
        parts = line.split()
        if len(parts) == 4:
            nodes[int(parts[0])] = (float(parts[1]), float(parts[2]))
    elements = {}
    for line in blocks["Elements"][1:]:
        parts = [int(x) for x in line.split()]
        if len(parts) > 3 and parts[1] == 9:
            tags = parts[2]
            group = names[parts[3]]
            corners = parts[3 + tags:]
            elements[len(elements) + 1] = (group, oriented(nodes, corners))
    return nodes, elements


def oriented(nodes, n):
    (x1, y1), (x2, y2), (x3, y3) = (nodes[i] for i in n[:3])
    if (x2 - x1) * (y3 - y1) - (x3 - x1) * (y2 - y1) > 0:
        return n
    return [n[0], n[2], n[1], n[5], n[4], n[3]]


def sides(nodes, elements, group, test):
    found = []
    for number, (owner, n) in elements.items():
        if owner != group:
            continue
        for side, local in enumerate(SIDES):
            if all(test(nodes[n[i]]) for i in local):
                found.append((number, side + 1, [n[i] for i in local]))
    return found


def on_segment(p, a, b):
    ab = (b[0] - a[0], b[1] - a[1])
    ap = (p[0] - a[0], p[1] - a[1])
    length = math.hypot(*ab)
    across = abs(ab[0] * ap[1] - ab[1] * ap[0]) / length
    along = (ab[0] * ap[0] + ab[1] * ap[1]) / length**2
    return across < 1e-6 and -1e-9 <= along <= 1 + 1e-9


def mean_lift(nodes, faces, lift):
    """Mean axial displacement over the faces, weighted by the ring area."""
    total = weight = 0.0
    for _, _, (a, b, m) in faces:
        ra, rb = nodes[a][0], nodes[b][0]
        for s, w in ((0.0, 1 / 6), (0.5, 4 / 6), (1.0, 1 / 6)):
            r = ra + (rb - ra) * s
            u = {0.0: lift[a], 0.5: lift[m], 1.0: lift[b]}[s]
            total += w * u * r
            weight += w * r
    return total / weight


def deck(nodes, elements, g):
    """CalculiX input with the flanks in contact and the loads of the head
    ring and the top face of the bolt."""
    _, _, _, flanks, _ = thread_model.outlines(g)
    top = g["tb"] + g["tp"]
    ring = sides(nodes, elements, "BASE", lambda p: abs(p[1] - top) < EPS and p[0] <= g["rw"] + EPS)
    lid = sides(nodes, elements, "BOLT", lambda p: abs(p[1] - top) < EPS)
    flank = lambda p: any(on_segment(p, a, b) for a, b in flanks)
    slave = sides(nodes, elements, "BOLT", flank)
    master = sides(nodes, elements, "BASE", flank)
    out = ["*NODE, NSET=NALL"] + [f"{n}, {p[0]:.9g}, {p[1]:.9g}" for n, p in nodes.items()]
    for group in ("BASE", "BOLT"):
        out.append(f"*ELEMENT, TYPE=CAX6, ELSET={group}")
        out += [f"{e}, " + ", ".join(str(k) for k in n) for e, (owner, n) in elements.items() if owner == group]
    out += ["*NSET, NSET=AXIS"] + [str(n) for n, p in nodes.items() if p[0] < EPS]
    out += ["*NSET, NSET=NRING"] + sorted({str(k) for *_, f in ring for k in f})
    out += ["*NSET, NSET=NLID"] + sorted({str(k) for *_, f in lid for k in f})
    out += ["*MATERIAL, NAME=STEEL", "*ELASTIC", f"{MODULUS}, {POISSON}"]
    out += ["*SOLID SECTION, ELSET=BASE, MATERIAL=STEEL", "*SOLID SECTION, ELSET=BOLT, MATERIAL=STEEL"]
    out += ["*SURFACE, NAME=SBOLT, TYPE=ELEMENT"] + [f"{e}, S{s}" for e, s, _ in slave]
    out += ["*SURFACE, NAME=SBASE, TYPE=ELEMENT"] + [f"{e}, S{s}" for e, s, _ in master]
    out += ["*SURFACE INTERACTION, NAME=FLANK", "*SURFACE BEHAVIOR, PRESSURE-OVERCLOSURE=LINEAR", f"{PENALTY:g}"]
    out += ["*FRICTION", f"{FRICTION}, {STICK:g}"]
    out += ["*CONTACT PAIR, INTERACTION=FLANK, TYPE=SURFACE TO SURFACE", "SBOLT, SBASE"]
    rim = (n for n, p in nodes.items() if abs(p[0] - g["R"]) < EPS)
    anchor = min(rim, key=lambda n: abs(nodes[n][1] - g["tb"]))
    out += ["*STEP, INC=200", "*STATIC", "0.1, 1.0", "*BOUNDARY", "AXIS, 1, 1", f"{anchor}, 2, 2"]
    p_ring = g["F"] / (math.pi * (g["rw"] ** 2 - g["rh"] ** 2))
    p_lid = g["F"] / (math.pi * (g["d"] / 2) ** 2)
    out.append("*DLOAD")
    out += [f"{e}, P{s}, {p_ring:.9g}" for e, s, _ in ring] + [f"{e}, P{s}, {-p_lid:.9g}" for e, s, _ in lid]
    out += ["*NODE PRINT, NSET=NRING", "U", "*NODE PRINT, NSET=NLID", "U", "*END STEP"]
    return "\n".join(out) + "\n", ring, lid, len(slave), len(master)


def lifts(path, name):
    text = path.read_text(encoding="utf-8", errors="replace")
    blocks = re.split(r"\n\s*displacements \(vx,vy,vz\) for set ", text)
    found = {}
    for block in blocks[1:]:
        if block.upper().startswith(name):
            found = {}
            for line in block.splitlines()[2:]:
                parts = line.split()
                if len(parts) < 3:
                    break
                found[int(parts[0])] = float(parts[2])
    return found


def solve(output, size, name):
    g = CASES[name]
    folder = output / f"check-thread-{name}"
    folder.mkdir(parents=True, exist_ok=True)
    (folder / "model.geo").write_text(thread_model.geometry(g, size), encoding="utf-8")
    arguments = external.command("gmsh") + ["-2", "model.geo", "-o", "model.msh"]
    if external.run("gmsh", arguments, 600, folder / "gmsh.log", folder) != 0:
        return None
    nodes, elements = read(folder / "model.msh")
    text, ring, lid, slave, master = deck(nodes, elements, g)
    print(f"{name}: {len(nodes)} nodes, {len(elements)} elements, {slave} / {master} flank faces")
    (folder / "thread.inp").write_text(text, encoding="utf-8")
    code = external.run("ccx thread", external.command("ccx") + ["thread"], CCX_SECONDS, folder / "thread.log", folder)
    if code != 0:
        return None
    down = mean_lift(nodes, ring, lifts(folder / "thread.dat", "NRING"))
    up = mean_lift(nodes, lid, lifts(folder / "thread.dat", "NLID"))
    return (up - down) / g["F"]


def main():
    output = pathlib.Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else run.OUTPUT
    size = float(sys.argv[2]) if len(sys.argv) > 2 else 0.06
    names = sys.argv[3:] or list(CASES)
    rows = [(name, solve(output, size, name)) for name in names]
    print("resilience below the head in 1e-6 mm/N")
    for name, value in rows:
        print(f"{name} | {'none' if value is None else f'{value * 1e6:.4f}'}")
    return 0 if all(value is not None for _, value in rows) else 1


if __name__ == "__main__":
    sys.exit(main())
