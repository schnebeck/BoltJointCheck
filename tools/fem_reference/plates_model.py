# BoltJointCheck - tools/fem_reference/plates_model.py
# Geometry and CalculiX deck of free round plates under the preload of one bolt.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Opus 5.5
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""A quarter of a stack of two round plates with the bolt hole on the axis z.

Head and nut press on their bearing rings from the hole, or from a 45 degree
chamfer at it, to the bearing diameter: as an even pressure, the
distributing coupling, or through a rigid ring, the rigid coupling. Nothing
else holds or loads the plates. The faces of symmetry hold the quarter; one
node of the outer face keeps its height. The resilience is
delta_P = 2 U / F^2 with the strain energy U of the quarter under the
quarter F of the bolt force.
"""

import math

MODULUS = 205000.0
POISSON = 0.3
FORCE = 23520.0 / 4.0
EPS = 1e-4
# Nodes of the six-node faces of a quadratic tetrahedron, face by face.
FACES = ((0, 1, 2, 4, 5, 6), (0, 3, 1, 7, 8, 4), (1, 3, 2, 8, 9, 5), (2, 3, 0, 9, 7, 6))


def geometry(g, size):
    """gmsh script of the quarter: plates `t1` and `t2` of radius `R`, hole
    `rh`, chamfer `rc`, bearing ring `rw`, edge `size` at the rings."""
    t = g["t1"] + g["t2"]
    rh, rc, rw, outer = g["rh"], g.get("rc", 0.0), g["rw"], g["R"]
    lines = ['SetFactory("OpenCASCADE");', "Q = Pi/2;"]
    lines.append(f"Cylinder(1) = {{0,0,0, 0,0,{t}, {outer}, Q}};")
    lines.append(f"Cylinder(2) = {{0,0,0, 0,0,{t}, {rh}, Q}};")
    lines.append("BooleanDifference(3) = { Volume{1}; Delete; }{ Volume{2}; Delete; };")
    body = 3
    if rc > rh:
        c = rc - rh
        lines.append(f"Cone(4) = {{0,0,{t - c}, 0,0,{c}, {rh}, {rc}, Q}};")
        lines.append(f"Cone(5) = {{0,0,0, 0,0,{c}, {rc}, {rh}, Q}};")
        lines.append("BooleanDifference(6) = { Volume{3}; Delete; }{ Volume{4,5}; Delete; };")
        body = 6
    # Cylinders at the bearing diameter, cut to the body, split the faces;
    # cutting them first keeps the hole empty.
    lines.append(f"Cylinder(7) = {{0,0,{t / 2}, 0,0,{t / 2}, {rw}, Q}};")
    lines.append(f"Cylinder(8) = {{0,0,0, 0,0,{t / 2}, {rw}, Q}};")
    lines.append(f"BooleanIntersection(30) = {{ Volume{{7}}; Delete; }}{{ Volume{{{body}}}; }};")
    lines.append(f"BooleanIntersection(31) = {{ Volume{{8}}; Delete; }}{{ Volume{{{body}}}; }};")
    lines.append(f"BooleanFragments{{ Volume{{{body}}}; Delete; }}{{ Volume{{30,31}}; Delete; }}")
    lines.append('Physical Volume("STACK") = Volume{:};')
    near = rw + 1e-3
    lines.append(f"top() = Surface In BoundingBox{{-1,-1,{t - 1e-3}, {near},{near},{t + 1e-3}}};")
    lines.append(f"bot() = Surface In BoundingBox{{-1,-1,-1e-3, {near},{near},1e-3}};")
    lines.append("Field[1] = Distance; Field[1].SurfacesList = {top(), bot()}; Field[1].Sampling = 60;")
    lines.append(f"Field[2] = Threshold; Field[2].InField = 1; Field[2].SizeMin = {size};")
    lines.append(f"Field[2].SizeMax = 6.0; Field[2].DistMin = {2 * size}; Field[2].DistMax = 25.0;")
    lines.append("Background Field = 2;")
    lines.append("Mesh.MeshSizeExtendFromBoundary = 0; Mesh.MeshSizeFromPoints = 0;")
    lines.append("Mesh.MeshSizeFromCurvature = 0; Mesh.ElementOrder = 2;")
    lines.append("Mesh.SecondOrderLinear = 0; Mesh.MshFileVersion = 2.2; Mesh.Optimize = 1;")
    return "\n".join(lines) + "\n"


def faces_where(mesh, test):
    found = []
    for number, nodes in mesh.elements.items():
        for side, local in enumerate(FACES):
            if all(test(mesh.nodes[nodes[i]]) for i in local):
                found.append((number, side + 1))
    return found


def radius(p):
    return math.hypot(p[0], p[1])


def node_set(name, nodes):
    lines = [f"*NSET, NSET={name}"]
    for start in range(0, len(nodes), 12):
        lines.append(", ".join(str(n) for n in nodes[start:start + 12]))
    return lines


def deck(mesh, g, load):
    """CalculiX input of the quarter; `load` is "pressure" or "rigid"."""
    t = g["t1"] + g["t2"]
    inner = max(g["rh"], g.get("rc", 0.0))
    ring = lambda p: inner - EPS <= radius(p) <= g["rw"] + EPS
    top = faces_where(mesh, lambda p: abs(p[2] - t) < EPS and ring(p))
    bottom = faces_where(mesh, lambda p: abs(p[2]) < EPS and ring(p))
    nodes_of = lambda faces: sorted({mesh.elements[e][FACES[s - 1][i]] for e, s in faces for i in range(6)})
    rigid = set(nodes_of(top)) | set(nodes_of(bottom)) if load == "rigid" else set()
    out = ["*NODE, NSET=NALL"]
    out += [f"{n}, {p[0]:.9g}, {p[1]:.9g}, {p[2]:.9g}" for n, p in mesh.nodes.items()]
    out.append("*ELEMENT, TYPE=C3D10, ELSET=EALL")
    out += [f"{e}, " + ", ".join(str(k) for k in nodes) for e, nodes in mesh.elements.items()]
    out += node_set("SYMX", [n for n, p in mesh.nodes.items() if abs(p[0]) < EPS and n not in rigid])
    out += node_set("SYMY", [n for n, p in mesh.nodes.items() if abs(p[1]) < EPS and n not in rigid])
    out += ["*MATERIAL, NAME=STEEL", "*ELASTIC", f"{MODULUS}, {POISSON}"]
    out += ["*SOLID SECTION, ELSET=EALL, MATERIAL=STEEL"]
    extra = max(mesh.nodes) + 1
    out += ["*NODE, NSET=REFS"] + [f"{extra + i}, 0, 0, {t if i < 2 else 0}" for i in range(4)]
    out += ["*STEP", "*STATIC", "*BOUNDARY", "SYMX, 1, 1", "SYMY, 2, 2"]
    if load == "rigid":
        head = node_set("RTOP", nodes_of(top)) + [f"*RIGID BODY, NSET=RTOP, REF NODE={extra}, ROT NODE={extra + 1}"]
        nut = node_set("RBOT", nodes_of(bottom))
        nut.append(f"*RIGID BODY, NSET=RBOT, REF NODE={extra + 2}, ROT NODE={extra + 3}")
        out[out.index("*STEP"):out.index("*STEP")] = head + nut
        out += [f"{extra}, 1, 2", f"{extra + 1}, 1, 3", f"{extra + 2}, 1, 3", f"{extra + 3}, 1, 3"]
        out += ["*CLOAD", f"{extra}, 3, {-FORCE}"]
    else:
        area = math.pi / 4 * (g["rw"] ** 2 - inner**2)
        out.append("*DLOAD")
        out += [f"{e}, P{s}, {FORCE / area:.9g}" for e, s in top + bottom]
        rim = (n for n, p in mesh.nodes.items() if abs(radius(p) - g["R"]) < EPS)
        anchor = min(rim, key=lambda n: abs(mesh.nodes[n][2] - t / 2))
        out += ["*BOUNDARY", f"{anchor}, 3, 3"]
    out += ["*EL PRINT, ELSET=EALL, TOTALS=ONLY", "ELSE", "*END STEP"]
    return "\n".join(out) + "\n"
