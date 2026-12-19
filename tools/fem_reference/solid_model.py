# BoltJointCheck - tools/fem_reference/solid_model.py
# Axisymmetric model of a solid bolt with nut on two plates, with or without washers.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Opus 5.5
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""The section (r, z) of the solid bolt of VDI 2230 Blatt 2, 7.2.2.5, as
the FE kernel builds it: the head a cylinder of the bearing radius `rw`
over the head height `k`, the shank of radius d/2 over `ls` below the
head, the core d_3 below it, and the nut a cylinder of the radius `rw`
over its height `m` into which the core is merged. The bolt is cut in the
middle of the clamp length into an upper and a lower piece.

The plates lie on each other with the hole `rh` and the outer radius `R`:
the nut side plate `tb` from z = 0, the head side plate `ta` above it.
Washers of the radii `wi` to `wo` and the thickness `wh` lie between head
or nut and the plates when `wh` > 0. Head and nut are bonded to what they
bear on (shared nodes); a washer lies on its plate, and the plates on each
other, with separate nodes for contact.
"""

EDGE_FAR = 4.0


def levels(g):
    """Heights of the head bearing, the nut bearing, the lower end of the
    shank and the cut."""
    wh = g.get("wh", 0.0)
    head = g["tb"] + g["ta"] + wh
    nut = -wh
    return head, nut, head - g["ls"], (head + nut) / 2


def bodies(g):
    """Name, family and counter-clockwise outline of every body. Bodies of
    one family share points and lines; head and nut join their support."""
    head, nut, shank, cut = levels(g)
    rc, rs, rw, rh, top = g["rc"], g["d"] / 2, g["rw"], g["rh"], g["tb"] + g["ta"]
    wh = g.get("wh", 0.0)
    inner = g["wi"] if wh > 0 else rh
    radius = rc if cut < shank else rs
    step = [(rc, shank), (rs, shank)]
    upper = [(0.0, cut), (radius, cut)] + (step if cut < shank else [])
    upper += [(rs, head), (inner, head), (rw, head), (rw, head + g["k"]), (0.0, head + g["k"])]
    lower = [(0.0, nut - g["m"]), (rw, nut - g["m"]), (rw, nut), (inner, nut), (rc, nut)]
    lower += ([] if cut < shank else step) + [(radius, cut), (0.0, cut)]
    plate_b = [(rh, 0.0), (rw, 0.0), (g["R"], 0.0), (g["R"], g["tb"]), (rh, g["tb"])]
    plate_a = [(rh, g["tb"]), (g["R"], g["tb"]), (g["R"], top), (rw, top), (rh, top)]
    if wh <= 0:
        return [("UPPER", 1, upper), ("PLATEA", 1, plate_a), ("LOWER", 2, lower), ("PLATEB", 2, plate_b)]
    wi, wo = g["wi"], g["wo"]
    washer_a = [(wi, top), (wo, top), (wo, head), (rw, head), (wi, head)]
    washer_b = [(wi, nut), (rw, nut), (wo, nut), (wo, 0.0), (wi, 0.0)]
    return [
        ("UPPER", 1, upper), ("WASHERA", 1, washer_a), ("LOWER", 2, lower), ("WASHERB", 2, washer_b),
        ("PLATEA", 3, plate_a), ("PLATEB", 4, plate_b),
    ]


def geometry(g, size):
    """gmsh script (built-in kernel) of all bodies, fine near the bearing
    rings, the joint face and the cut."""
    lines = []
    points = {}
    edges = {}
    physical = {}
    count = 0
    for surface, (name, family, outline) in enumerate(bodies(g), start=1):
        ids = []
        for p in outline:
            key = (family, round(p[0], 9), round(p[1], 9))
            if key not in points:
                points[key] = len(points) + 1
                lines.append(f"Point({points[key]}) = {{{p[0]:.9g}, {p[1]:.9g}, 0}};")
            ids.append(points[key])
        curve = []
        for a, b in zip(ids, ids[1:] + ids[:1]):
            if (b, a) in edges:
                curve.append(-edges[(b, a)])
                continue
            count += 1
            edges[(a, b)] = 1000 + count
            lines.append(f"Line({1000 + count}) = {{{a}, {b}}};")
            curve.append(1000 + count)
        lines.append(f"Curve Loop({surface}) = {{{', '.join(str(c) for c in curve)}}};")
        lines.append(f"Plane Surface({surface}) = {{{surface}}};")
        physical[name] = surface
    for name, surface in physical.items():
        lines.append(f'Physical Surface("{name}") = {{{surface}}};')
    head, nut, _, cut = levels(g)
    outer = max(g["rw"], g.get("wo", 0.0)) + 1.0
    boxes = [
        (g["rc"] - 1.0, outer, head - 1.5, head + 1.5, size),
        (g["rc"] - 1.0, outer, nut - 1.5, nut + 1.5, size),
        (g["rh"] - 0.5, outer, g["tb"] - 1.0, g["tb"] + 1.0, 2 * size),
        (0.0, g["d"] / 2 + 0.5, cut - 1.0, cut + 1.0, 2 * size),
        (g["rh"] - 0.5, outer, 0.0, g["tb"] + g["ta"], 4 * size),
    ]
    for number, (x0, x1, y0, y1, inside) in enumerate(boxes, start=1):
        lines.append(f"Field[{number}] = Box; Field[{number}].VIn = {inside}; Field[{number}].VOut = {EDGE_FAR};")
        lines.append(f"Field[{number}].XMin = {x0}; Field[{number}].XMax = {x1};")
        lines.append(f"Field[{number}].YMin = {y0}; Field[{number}].YMax = {y1}; Field[{number}].Thickness = 6;")
    every = ", ".join(str(n) for n in range(1, len(boxes) + 1))
    lines.append(f"Field[{len(boxes) + 1}] = Min; Field[{len(boxes) + 1}].FieldsList = {{{every}}};")
    lines.append(f"Background Field = {len(boxes) + 1};")
    lines.append("Mesh.MeshSizeExtendFromBoundary = 0; Mesh.MeshSizeFromPoints = 0;")
    lines.append("Mesh.ElementOrder = 2; Mesh.SecondOrderLinear = 0; Mesh.MshFileVersion = 2.2;")
    lines.append("Mesh.Algorithm = 6;")
    return "\n".join(lines) + "\n"
