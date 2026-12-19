# BoltJointCheck - tools/fem_reference/tapped_model.py
# Geometry and CalculiX deck of a plate on a base body under the preload of one tapped bolt.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Opus 5.5
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""A quarter of a round plate of thickness `tp` on a round base body of
thickness `tb`, both of radius `R`, with the bolt hole of radius `rh`
through both on the axis z. The base body takes the bolt over the length
`le` below the plate.

The head presses on its ring from the hole to the bearing radius `rw` as
an even pressure, and the engaged length pulls the wall of the hole
upwards by an even shear. The plate resilience of the FE kernel with the
distributing coupling has this definition; the bolt itself is not part of
the model (see `thread_model` for one with the bolt in a cut thread).

Nothing else holds or loads the bodies. The faces of symmetry hold the
quarter; one node of the outer face keeps its height. The resilience is
2 U / F^2 with the strain energy U of the quarter under the quarter F.
"""

import math

from plates_model import EPS, FACES, MODULUS, POISSON, faces_where, node_set, radius

FORCE = 23520.0 / 4.0


def geometry(g, size):
    """gmsh script of the quarter with edges of `size` at the rings."""
    tb, tp, le = g["tb"], g["tp"], g["le"]
    rh, rw, outer = g["rh"], g["rw"], g["R"]
    top = tb + tp
    lines = ['SetFactory("OpenCASCADE");', "Q = Pi/2;"]
    slabs = ((1, 0.0, tb - le), (2, tb - le, le), (3, tb, tp))
    for number, low, height in slabs:
        lines.append(f"Cylinder({10 + number}) = {{0,0,{low}, 0,0,{height}, {outer}, Q}};")
        lines.append(f"Cylinder({20 + number}) = {{0,0,{low}, 0,0,{height}, {rh}, Q}};")
        lines.append(f"BooleanDifference({number}) = {{ Volume{{{10 + number}}}; Delete; }}{{ Volume{{{20 + number}}}; Delete; }};")
    lines.append(f"Cylinder(31) = {{0,0,{tb + tp / 2}, 0,0,{tp / 2}, {rw}, Q}};")
    lines.append("BooleanIntersection(32) = { Volume{31}; Delete; }{ Volume{3}; };")
    lines.append("BooleanFragments{ Volume{1,2,3}; Delete; }{ Volume{32}; Delete; }")
    lines.append('Physical Volume("BODY") = Volume{:};')
    near = rw + 1e-3
    lines.append(f"ring() = Surface In BoundingBox{{-1,-1,{top - 1e-3}, {near},{near},{top + 1e-3}}};")
    lines.append(f"wall() = Surface In BoundingBox{{-{rh + 1e-3},-{rh + 1e-3},{tb - le - 1e-3}, {rh + 1e-3},{rh + 1e-3},{tb + 1e-3}}};")
    lines.append("Field[1] = Distance; Field[1].SurfacesList = {ring(), wall()}; Field[1].Sampling = 60;")
    lines.append(f"Field[2] = Threshold; Field[2].InField = 1; Field[2].SizeMin = {size};")
    lines.append(f"Field[2].SizeMax = 6.0; Field[2].DistMin = {2 * size}; Field[2].DistMax = 25.0;")
    lines.append("Background Field = 2;")
    lines.append("Mesh.MeshSizeExtendFromBoundary = 0; Mesh.MeshSizeFromPoints = 0;")
    lines.append("Mesh.MeshSizeFromCurvature = 0; Mesh.ElementOrder = 2;")
    lines.append("Mesh.SecondOrderLinear = 0; Mesh.MshFileVersion = 2.2; Mesh.Optimize = 1;")
    return "\n".join(lines) + "\n"


def volume(g):
    """Volume of the quarter."""
    return math.pi / 4 * (g["R"] ** 2 - g["rh"] ** 2) * (g["tb"] + g["tp"])


def face_area(mesh, element, side):
    a, b, c = (mesh.nodes[mesh.elements[element][FACES[side - 1][i]]] for i in range(3))
    u = [b[i] - a[i] for i in range(3)]
    v = [c[i] - a[i] for i in range(3)]
    cross = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]
    return math.sqrt(sum(x * x for x in cross)) / 2


def even_loads(mesh, faces, total):
    """Nodal forces of an even traction of `total` over `faces`: a six-node
    triangle carries its share on the three mid nodes, a third each."""
    areas = [face_area(mesh, e, s) for e, s in faces]
    whole = sum(areas)
    loads = {}
    for (element, side), area in zip(faces, areas):
        for i in (3, 4, 5):
            node = mesh.elements[element][FACES[side - 1][i]]
            loads[node] = loads.get(node, 0.0) + total * area / whole / 3
    return loads


def deck(mesh, g):
    """CalculiX input of the quarter under the pressure on the head ring and
    the shear on the wall."""
    tb, tp, le = g["tb"], g["tp"], g["le"]
    top = tb + tp
    ring = faces_where(mesh, lambda p: abs(p[2] - top) < EPS and radius(p) <= g["rw"] + EPS)
    on_wall = lambda p: abs(radius(p) - g["rh"]) < 1e-3 and tb - le - EPS <= p[2] <= tb + EPS
    wall = faces_where(mesh, on_wall)
    out = ["*NODE, NSET=NALL"]
    out += [f"{n}, {p[0]:.9g}, {p[1]:.9g}, {p[2]:.9g}" for n, p in mesh.nodes.items()]
    out.append("*ELEMENT, TYPE=C3D10, ELSET=EALL")
    out += [f"{e}, " + ", ".join(str(k) for k in nodes) for e, nodes in mesh.elements.items()]
    out += node_set("SYMX", [n for n, p in mesh.nodes.items() if abs(p[0]) < EPS])
    out += node_set("SYMY", [n for n, p in mesh.nodes.items() if abs(p[1]) < EPS])
    out += ["*MATERIAL, NAME=STEEL", "*ELASTIC", f"{MODULUS}, {POISSON}"]
    out += ["*SOLID SECTION, ELSET=EALL, MATERIAL=STEEL"]
    out += ["*STEP", "*STATIC", "*BOUNDARY", "SYMX, 1, 1", "SYMY, 2, 2"]
    rim = (n for n, p in mesh.nodes.items() if abs(radius(p) - g["R"]) < EPS)
    anchor = min(rim, key=lambda n: abs(mesh.nodes[n][2] - tb))
    out += [f"{anchor}, 3, 3"]
    area = math.pi / 4 * (g["rw"] ** 2 - g["rh"] ** 2)
    out.append("*DLOAD")
    out += [f"{e}, P{s}, {FORCE / area:.9g}" for e, s in ring]
    out.append("*CLOAD")
    out += [f"{node}, 3, {force:.9g}" for node, force in sorted(even_loads(mesh, wall, FORCE).items())]
    out += ["*EL PRINT, ELSET=EALL, TOTALS=ONLY", "ELSE", "*END STEP"]
    return "\n".join(out) + "\n", len(ring), len(wall)
