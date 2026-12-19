# BoltJointCheck - tools/fem_reference/geo.py
# Geometry of the reference model as a gmsh script.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Fable 5.2
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Writes bodies and bolts as solids of the OpenCASCADE kernel of gmsh.

Every body is one volume with its holes and its adjoining structure. Every
bolt is a stack of cylinders that share their faces, so the mesh has element
faces in the section planes.
The engaged thread of a tapped joint shares its faces with the first body
too, which bonds the thread; with the thread tie of the case the first body
keeps the clearance hole and the thread is tied across the gap (see
`deck`). All other parts touch without common nodes.
"""

import adjoining
import stack

# Overshoot of a cutting cylinder beyond the faces it passes through, in mm.
MARGIN = 1.0
BOLT_TAG = 1000
PIECE_TAGS = 10
SCRATCH_TAG = 100000
# Radius of the fine zone around a bolt axis, share of the head diameter.
FINE_RADIUS = 0.6
# Growth of the element size per mm of distance outside the fine zone.
GROWTH = 0.5


class Script:
    def __init__(self):
        self.lines = ['SetFactory("OpenCASCADE");']
        self.scratch = SCRATCH_TAG

    def tag(self):
        self.scratch += 1
        return self.scratch

    def cylinder(self, x, z, bottom, top, radius, tag=None):
        tag = tag or self.tag()
        height = top - bottom
        values = f"{x:.9g}, {bottom:.9g}, {z:.9g}, 0, {height:.9g}, 0, {radius:.9g}"
        self.lines.append(f"Cylinder({tag}) = {{{values}}};")
        return tag

    def rectangle(self, x, z, size_a, size_b, bottom, top):
        tag = self.tag()
        corner = f"{x - size_a / 2:.9g}, {bottom:.9g}, {z - size_b / 2:.9g}"
        extent = f"{size_a:.9g}, {top - bottom:.9g}, {size_b:.9g}"
        self.lines.append(f"Box({tag}) = {{{corner}, {extent}}};")
        return tag

    def combine(self, operation, tag, objects, tools):
        objects = ", ".join(str(item) for item in objects)
        tools = ", ".join(str(item) for item in tools)
        self.lines.append(
            f"{operation}({tag}) = {{ Volume{{{objects}}}; Delete; }}"
            f"{{ Volume{{{tools}}}; Delete; }};"
        )
        return tag


def body_tag(index):
    return index + 1


def piece_tag(bolt_index, piece_index):
    return BOLT_TAG + PIECE_TAGS * bolt_index + piece_index


def outline(script, case, index, bottom, top):
    """Solid of a body with its structure, and the cylinders that cut its bore."""
    body = case.joint.bodies[index]
    place = adjoining.placed(case.joint, index)
    low = bottom if place and place.below else bottom - MARGIN
    high = top if place and not place.below else top + MARGIN
    tools = []
    if body.shape == "rectangle":
        solid = script.rectangle(body.x, body.z, body.size_a, body.size_b, bottom, top)
    else:
        solid = script.cylinder(body.x, body.z, bottom, top, body.size_a / 2)
    if body.shape == "ring":
        tools.append(script.cylinder(body.x, body.z, low, high, body.size_b / 2))
    if place:
        solid, opening = adjoining.write(script, body, place, solid, MARGIN)
        tools += opening
    return solid, tools


def hole_tools(script, case, index, bottom, top, stacks):
    """Cylinders that cut the bolt holes of one body."""
    joint = case.joint
    last = index == len(joint.bodies) - 1
    tools = []
    for bolt, pieces in zip(joint.bolts, stacks):
        fastener = bolt.fastener
        radius = fastener.hole_diameter / 2
        low = bottom - MARGIN
        if index == 0 and joint.tapped:
            if case.contact.thread != "tie":
                radius = fastener.diameter / 2
            blind = pieces.hole_depth < joint.bodies[0].thickness
            closed = blind or joint.bodies[0].adjoining is not None
            if closed and not case.contact.through:
                low = -pieces.hole_depth
        tools.append(script.cylinder(bolt.x, bolt.z, low, top + MARGIN, radius))
        if last and fastener.counterbore_depth > 0.0:
            wide = fastener.counterbore_diameter / 2
            tools.append(script.cylinder(bolt.x, bolt.z, pieces.seat_plane, top + MARGIN, wide))
    return tools


def bodies(script, case, stacks):
    """Writes every body and returns the tags of their volumes."""
    volumes = []
    for index, (bottom, top) in enumerate(stack.layers(case.joint)):
        solid, tools = outline(script, case, index, bottom, top)
        tools += hole_tools(script, case, index, bottom, top, stacks)
        if tools:
            solid = script.combine("BooleanDifference", body_tag(index), [solid], tools)
        script.lines.append(f'Physical Volume("BODY{index}", {body_tag(index)}) = {{{solid}}};')
        volumes.append(solid)
    return volumes


def bolts(script, case, stacks, first_body):
    shared = [first_body] if case.joint.tapped and case.contact.thread != "tie" else []
    for bolt_index, (bolt, pieces) in enumerate(zip(case.joint.bolts, stacks)):
        tags = []
        for piece_index, piece in enumerate(pieces.pieces):
            tag = piece_tag(bolt_index, piece_index)
            script.cylinder(bolt.x, bolt.z, piece.bottom, piece.top, piece.radius, tag)
            tags.append(tag)
        shared += tags
        listed = ", ".join(str(tag) for tag in tags)
        group = BOLT_TAG + bolt_index
        script.lines.append(f'Physical Volume("BOLT{bolt_index}", {group}) = {{{listed}}};')
    if len(shared) > 1:
        listed = ", ".join(str(tag) for tag in shared)
        script.lines.append(f"BooleanFragments{{ Volume{{{listed}}}; Delete; }}{{}}")


def size_field(script, case, stacks):
    """Fine elements around every bolt axis, growing to the coarse size."""
    mesh = case.mesh
    points = []
    for bolt, pieces in zip(case.joint.bolts, stacks):
        bottom = pieces.pieces[0].bottom
        top = pieces.pieces[-1].top
        count = max(2, int((top - bottom) / mesh.size_min) + 1)
        for step in range(count + 1):
            height = bottom + (top - bottom) * step / count
            tag = script.tag()
            script.lines.append(f"Point({tag}) = {{{bolt.x:.9g}, {height:.9g}, {bolt.z:.9g}}};")
            points.append(tag)
    if not points:
        return
    widest = max(bolt.fastener.head_diameter for bolt in case.joint.bolts)
    near = FINE_RADIUS * widest
    far = near + (mesh.size_max - mesh.size_min) / GROWTH
    listed = ", ".join(str(tag) for tag in points)
    script.lines += [
        "Field[1] = Distance;",
        f"Field[1].PointsList = {{{listed}}};",
        "Field[2] = Threshold;",
        "Field[2].InField = 1;",
        f"Field[2].SizeMin = {mesh.size_min:.9g};",
        f"Field[2].SizeMax = {mesh.size_max:.9g};",
        f"Field[2].DistMin = {near:.9g};",
        f"Field[2].DistMax = {far:.9g};",
        "Background Field = 2;",
    ]


def write(case, path):
    """Writes the script and returns the stack of every bolt."""
    stacks = [stack.bolt_stack(case.joint, bolt.fastener) for bolt in case.joint.bolts]
    script = Script()
    volumes = bodies(script, case, stacks)
    bolts(script, case, stacks, volumes[0])
    size_field(script, case, stacks)
    script.lines += [
        "Mesh.MeshSizeExtendFromBoundary = 0;",
        "Mesh.MeshSizeFromPoints = 0;",
        "Mesh.MeshSizeFromCurvature = 0;",
        f"Mesh.MeshSizeMax = {case.mesh.size_max:.9g};",
        "Mesh.ElementOrder = 2;",
        "Mesh.MshFileVersion = 2.2;",
    ]
    if case.mesh.straight_edges:
        script.lines.append("Mesh.SecondOrderLinear = 1;")
    with open(path, "w", encoding="utf-8") as target:
        target.write("\n".join(script.lines) + "\n")
    return stacks
