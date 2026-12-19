# BoltJointCheck - tools/fem_reference/thread_model.py
# Axisymmetric model of a plate on a base body with a bolt in a cut thread, for the resilience of the whole.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Opus 5.5
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""The section (r, z) of a round plate of thickness `tp` on a round base
body of thickness `tb`, both of radius `R`; the plate has the hole `rh`,
the base body a tapped hole with the thread of ISO 68-1 over the engaged
length `le` below the plate and a blind end below it. The bolt has the
shank of radius d/2 over `ls` from the top of the plate, the core d_3
below it and the external thread over the engaged length. The threads are
rings, not a helix; the flanks of bolt and base body touch with friction,
crests and roots keep a gap.

The head presses on its ring from `rh` to the bearing radius `rw` as an
even pressure; the bolt is pulled at its top face, at the height of the
head bearing, by the same force. Plate and base body are one part. The
resilience between the two loaded faces takes in the plates, the base
body, the thread and the bolt below the head, but not the head.
"""

import math

THREAD_GAP = 0.1
TOOTH_EDGE = 0.06


def profile(d, pitch):
    """Radii of the thread of ISO 68-1: core d_3/2, minor D_1/2, pitch line
    d_2/2, major d/2, and the half width of the bolt tooth at a radius."""
    h = math.sqrt(3) / 2 * pitch
    r3 = (d - 1.22687 * pitch) / 2
    r1 = d / 2 - 5 * h / 8
    r2 = (d - 0.649519 * pitch) / 2
    half = lambda r: pitch / 4 + (r2 - r) * math.tan(math.radians(30))
    return r3, r1, r2, half


def outlines(g):
    """Corner points of bolt and base body, each counter-clockwise, and the
    flank segments of both, which take the contact."""
    d, pitch, le, tb, tp, ls = g["d"], g["P"], g["le"], g["tb"], g["tp"], g["ls"]
    r3, r1, _, half = profile(d, pitch)
    ro = d / 2
    root = ro + THREAD_GAP
    count = round(le / pitch)
    bolt_side = []
    base_side = []
    for k in range(count):
        top = tb - k * pitch
        c = top - pitch / 2
        bolt_side += [(r3, top), (r3, c + half(r3)), (r1, c + half(r1)), (ro, c + half(ro)),
                      (ro, c - half(ro)), (r1, c - half(r1)), (r3, c - half(r3))]
        base_side += [(r1, top), (r1, c + half(r1)), (ro, c + half(ro)), (root, c + half(root)),
                      (root, c - half(root)), (ro, c - half(ro)), (r1, c - half(r1))]
    end = tb - count * pitch
    top = tb + tp
    bolt = [(0.0, end), (r3, end)] + bolt_side[::-1] + [(r3, tb), (r3, top - ls), (ro, top - ls), (ro, top), (0.0, top)]
    bolt = dedupe(bolt)
    blind = end - 3.0
    base = [(0.0, 0.0), (g["R"], 0.0), (g["R"], tb), (g["rh"], tb), (r1, tb)] + base_side + [(r1, end), (r1, blind), (0.0, blind)]
    base = dedupe(base)
    plate = [(g["rh"], tb), (g["R"], tb), (g["R"], top), (g["rw"], top), (g["rh"], top)]
    flanks = []
    for k in range(count):
        c = tb - k * pitch - pitch / 2
        flanks.append(((r1, c + half(r1)), (ro, c + half(ro))))
        flanks.append(((r1, c - half(r1)), (ro, c - half(ro))))
    return bolt, base, plate, flanks, count


def dedupe(points):
    found = []
    for p in points:
        if not found or math.dist(found[-1], p) > 1e-9:
            found.append(p)
    return found


def geometry(g, size):
    """gmsh script (built-in kernel) of the three surfaces; plate and base
    body share the line of their joint face."""
    bolt, base, plate, _, _ = outlines(g)
    lines = []
    known = {}

    def point(p):
        key = (round(p[0], 9), round(p[1], 9))
        if key not in known:
            known[key] = len(known) + 1
            lines.append(f"Point({known[key]}) = {{{p[0]:.9g}, {p[1]:.9g}, 0}};")
        return known[key]

    edges = {}

    def loop(points, shared):
        ids = [point(p) for p in points]
        curve = []
        for a, b in zip(ids, ids[1:] + ids[:1]):
            if shared and (b, a) in edges:
                curve.append(-edges[(b, a)])
                continue
            number = 1000 + len(edges)
            edges[(a, b)] = number
            lines.append(f"Line({number}) = {{{a}, {b}}};")
            curve.append(number)
        return curve

    surfaces = []
    # The bolt gets points of its own: it only touches the base body.
    for number, (points, shared) in enumerate(((base, True), (plate, True)), start=1):
        curve = loop(points, shared)
        lines.append(f"Curve Loop({number}) = {{{', '.join(str(c) for c in curve)}}};")
        lines.append(f"Plane Surface({number}) = {{{number}}};")
        surfaces.append(number)
    known.clear()
    offset = len(lines) + 5000
    first = len(edges)
    ids = []
    for p in bolt:
        offset += 1
        lines.append(f"Point({offset}) = {{{p[0]:.9g}, {p[1]:.9g}, 0}};")
        ids.append(offset)
    curve = []
    for a, b in zip(ids, ids[1:] + ids[:1]):
        number = 1000 + first + len(curve)
        lines.append(f"Line({number}) = {{{a}, {b}}};")
        curve.append(number)
    lines.append(f"Curve Loop(3) = {{{', '.join(str(c) for c in curve)}}};")
    lines.append("Plane Surface(3) = {3};")
    lines.append('Physical Surface("BASE") = {1, 2};')
    lines.append('Physical Surface("BOLT") = {3};')
    r3 = profile(g["d"], g["P"])[0]
    low = g["tb"] - g["le"] - 3.5
    lines.append(f"Field[1] = Box; Field[1].VIn = {size}; Field[1].VOut = 4.0;")
    lines.append(f"Field[1].XMin = {r3 - 0.5}; Field[1].XMax = {g['d'] / 2 + 0.6};")
    lines.append(f"Field[1].YMin = {low}; Field[1].YMax = {g['tb'] + 0.5}; Field[1].Thickness = 8;")
    lines.append(f"Field[2] = Box; Field[2].VIn = {2 * size}; Field[2].VOut = 4.0;")
    lines.append(f"Field[2].XMin = {g['rh'] - 0.5}; Field[2].XMax = {g['rw'] + 0.5};")
    lines.append(f"Field[2].YMin = {g['tb'] + g['tp'] - 1}; Field[2].YMax = {g['tb'] + g['tp'] + 1}; Field[2].Thickness = 6;")
    lines.append("Field[3] = Min; Field[3].FieldsList = {1, 2}; Background Field = 3;")
    lines.append("Mesh.MeshSizeExtendFromBoundary = 0; Mesh.MeshSizeFromPoints = 0;")
    lines.append("Mesh.ElementOrder = 2; Mesh.SecondOrderLinear = 0; Mesh.MshFileVersion = 2.2;")
    lines.append("Mesh.Algorithm = 6;")
    return "\n".join(lines) + "\n"
