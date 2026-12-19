# BoltJointCheck - tools/fem_reference/steps.py
# Step part of the CalculiX input: preload, working load, printed values.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Fable 5.2
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Writes the steps of a case.

The first step tightens every bolt with the preload as a force on its
pre-tension node. The second step holds the shortening reached there and
applies the working load, so the reaction on the pre-tension node is the
bolt force under load.
"""

import faces

MAX_INCREMENTS = 100
FIRST_INCREMENT = 1.0
SMALLEST_INCREMENT = 1.0e-4


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def resultant(loads, scale):
    """Force and moment of all loads at the point of the first one."""
    force = [0.0, 0.0, 0.0]
    moment = [0.0, 0.0, 0.0]
    origin = loads[0].point if loads else (0.0, 0.0, 0.0)
    for load in loads:
        lever = tuple(load.point[axis] - origin[axis] for axis in range(3))
        transfer = cross(lever, load.force)
        for axis in range(3):
            force[axis] += scale * load.force[axis]
            moment[axis] += scale * (load.moment[axis] + transfer[axis])
    return force, moment


def outward_sign(mesh, face):
    """+1 when the face looks along +y, -1 when it looks along -y."""
    corners = mesh.elements[face.element][:4]
    inside = sum(mesh.nodes[node][1] for node in corners) / 4.0
    return 1.0 if faces.centre(mesh, face)[1] > inside else -1.0


def pull(mesh, found, force):
    """Lines that spread a force along y evenly over plane faces."""
    area = faces.area(mesh, found)
    lines = []
    for face in found:
        pressure = -force * outward_sign(mesh, face) / area
        lines.append(f"{face.element}, P{face.side}, {pressure:.9g}")
    return lines


def working_load(mesh, case, regions, numbers):
    """Loads of the second step; the force of the first step is taken off."""
    load = case.load
    lines = ["*CLOAD, OP=NEW"]
    if load.kind == "coupling":
        force, moment = resultant(case.joint.loads, load.scale)
        for axis in range(3):
            lines.append(f"{numbers.reference}, {axis + 1}, {force[axis]:.9g}")
            lines.append(f"{numbers.rotation}, {axis + 1}, {moment[axis]:.9g}")
    if load.kind == "pressure":
        lines.append("*DLOAD, OP=NEW")
        lines += pull(mesh, regions.load, load.axial)
    if load.kind == "bolt_ends":
        lines.append("*DLOAD, OP=NEW")
        for region in regions.bolts:
            lines += pull(mesh, region.head_top, load.axial)
            lines += pull(mesh, region.foot_bottom, -load.axial)
    return lines


def prints(case, regions, numbers):
    lines = ["*NODE FILE", "U", "*EL FILE", "S"]
    if numbers.preload:
        lines += ["*NODE PRINT, NSET=NPRE", "U, RF"]
    if regions.support:
        lines += ["*NODE PRINT, NSET=NSUPPORT, TOTALS=ONLY", "RF"]
    if case.load.kind == "coupling":
        lines += ["*NODE PRINT, NSET=NPROBE", "U"]
    if case.load.kind == "pressure":
        lines += ["*NODE PRINT, NSET=NLOAD", "U"]
    for index, region in enumerate(regions.bolts):
        for name in region.sections:
            surface = f"SEC{index}{name[0].upper()}"
            lines += [f"*SECTION PRINT, SURFACE={surface}, NAME={surface}", "SOF, SOM, SOAREA"]
    return lines


def step(body, printed):
    head = [
        f"*STEP, INC={MAX_INCREMENTS}",
        "*STATIC",
        f"{FIRST_INCREMENT}, 1.0, {SMALLEST_INCREMENT}, 1.0",
    ]
    return head + body + printed + ["*END STEP"]


def write(mesh, case, regions, numbers):
    """Lines of all steps and the names of the steps in their order."""
    printed = prints(case, regions, numbers)
    loaded = case.load.kind != "none"
    lines = []
    names = []
    if numbers.preload and case.preload > 0.0:
        tighten = ["*CLOAD"] + [f"{node}, 1, {case.preload:.9g}" for node in numbers.preload]
        lines += step(tighten, printed)
        names.append("preload")
        hold = ["*BOUNDARY, FIXED"] + [f"{node}, 1, 1" for node in numbers.preload]
    else:
        hold = ["*BOUNDARY"] + [f"{node}, 1, 1" for node in numbers.preload]
    if loaded:
        body = hold if numbers.preload else []
        lines += step(body + working_load(mesh, case, regions, numbers), printed)
        names.append("load")
    return lines, names
