# BoltJointCheck - tools/fem_reference/exact.py
# Section forces of the bolts in equilibrium with the solution.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Opus 5.5
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Forces and moments in the sections of the bolts from the displacements.

CalculiX integrates the stresses it extrapolates to the nodes over a
printed section. That sum is not in equilibrium with the solution: the
through bolt of the sleeve check (cases/sleeve-joint.toml) reads 20068,
19999 and 20063 N in its three sections under a preload of 20000 N, and
bending moments deviate more. Here the
section values are those of the free body: the elements on one side of the
section press on its nodes with the forces K_e u_e, whose sum is the force
through the section and whose moment about the section centre the moment.
After the preload step the normal force equals the preload to 0.2 N. The
C3D10 stiffness uses the four point rule of CalculiX.
"""

import math

import aster_mesh

A, B = 0.5854101966249685, 0.1381966011250105
POINTS = ((B, B, B), (A, B, B), (B, A, B), (B, B, A))
MIDS = ((0, 1), (1, 2), (2, 0), (0, 3), (1, 3), (2, 3))
CORNER_SLOPES = ((-1.0, -1.0, -1.0), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0))
MAX_LINES = 50_000_000


def slopes(r, s, t):
    """Derivatives of the ten shape functions by r, s and t."""
    weights = (1.0 - r - s - t, r, s, t)
    found = [[(4.0 * weights[i] - 1.0) * c for c in CORNER_SLOPES[i]] for i in range(4)]
    for i, j in MIDS:
        found.append([4.0 * (weights[i] * CORNER_SLOPES[j][k] + weights[j] * CORNER_SLOPES[i][k]) for k in range(3)])
    return found


SLOPES = [slopes(*point) for point in POINTS]


def inverse(m):
    """Inverse and determinant of a 3 x 3 matrix."""
    det = (m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
           - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
           + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]))
    cof = [[m[(j + 1) % 3][(i + 1) % 3] * m[(j + 2) % 3][(i + 2) % 3]
            - m[(j + 1) % 3][(i + 2) % 3] * m[(j + 2) % 3][(i + 1) % 3] for j in range(3)] for i in range(3)]
    return [[cof[i][j] / det for j in range(3)] for i in range(3)], det


def nodal_forces(coords, motion, modulus, poisson):
    """K_e u_e of one C3D10 element as ten force vectors."""
    lame = modulus * poisson / ((1 + poisson) * (1 - 2 * poisson))
    shear = modulus / (2 * (1 + poisson))
    forces = [[0.0, 0.0, 0.0] for _ in range(10)]
    for local in SLOPES:
        jac = [[sum(local[n][a] * coords[n][b] for n in range(10)) for b in range(3)] for a in range(3)]
        inv, det = inverse(jac)
        grads = [[sum(inv[b][a] * local[n][a] for a in range(3)) for b in range(3)] for n in range(10)]
        strain = [[sum(grads[n][j] * motion[n][i] for n in range(10)) for j in range(3)] for i in range(3)]
        trace = strain[0][0] + strain[1][1] + strain[2][2]
        stress = [[shear * (strain[i][j] + strain[j][i]) + (lame * trace if i == j else 0.0)
                   for j in range(3)] for i in range(3)]
        weight = det / 24.0
        for n in range(10):
            for i in range(3):
                forces[n][i] += weight * sum(stress[i][j] * grads[n][j] for j in range(3))
    return forces


def displacements(path):
    """The last displacement block of every step, as {node: (ux, uy, uz)}."""
    steps = {}
    step = None
    reading = None
    with open(path, encoding="utf-8", errors="replace") as source:
        for count, line in enumerate(source):
            if count > MAX_LINES:
                raise ValueError(f"more than {MAX_LINES} lines in {path}")
            if line.startswith("  100CL"):
                step = math.ceil(float(line[12:25]) - 1e-6)
                reading = None
            elif line.startswith(" -4  DISP"):
                reading = {}
                steps[step] = reading
            elif line.startswith(" -4"):
                reading = None
            elif reading is not None and line.startswith(" -1"):
                reading[int(line[3:13])] = (float(line[13:25]), float(line[25:37]), float(line[37:49]))
    return [steps[key] for key in sorted(steps)]


def section_values(deck, frd):
    """Per printed section the force and moment vectors of every step."""
    material = {}
    for elset, name in deck.solids:
        for element in deck.elsets[elset]:
            material[element] = deck.materials[name]
    steps = displacements(frd)
    found = {}
    for item in aster_mesh.sections(deck):
        nodes = set(item.nodes)
        touching = [e for e in item.side if nodes.intersection(deck.elements[e][1])]
        values = []
        for motion in steps:
            force = [0.0, 0.0, 0.0]
            moment = [0.0, 0.0, 0.0]
            for element in touching:
                conn = deck.elements[element][1]
                coords = [deck.nodes[n] for n in conn]
                moved = [motion.get(n, (0.0, 0.0, 0.0)) for n in conn]
                for n, f in zip(conn, nodal_forces(coords, moved, *material[element])):
                    if n in nodes:
                        arm = [deck.nodes[n][k] - item.centre[k] for k in range(3)]
                        for k in range(3):
                            force[k] += f[k]
                        moment[0] += arm[1] * f[2] - arm[2] * f[1]
                        moment[1] += arm[2] * f[0] - arm[0] * f[2]
                        moment[2] += arm[0] * f[1] - arm[1] * f[0]
            values.append((force, moment))
        found[item.name] = values
    return found
