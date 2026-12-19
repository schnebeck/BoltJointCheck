# BoltJointCheck - tools/fem_reference/regions.py
# Faces of the model that carry contact, preload, sections, support and load.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Fable 5.2
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Sorts the element faces of the mesh into the regions of the model.

The elements of a bolt are told apart by the height of their centre, since
the pieces of a bolt meet in planes. All faces are found by position, so the
numbering of gmsh plays no part.
"""

import dataclasses

import adjoining
import faces
import mesh as meshing
import stack

# Reach of the contact partner of a bearing face, share of its diameter.
SEAT_REACH = 1.0


@dataclasses.dataclass
class BoltRegion:
    name: str
    elements: list
    # Section name -> faces of the shank in that plane.
    sections: dict
    seat: list
    foot_seat: list
    head_top: list
    foot_bottom: list
    # Surface of the engaged thread where it is tied to the hole wall.
    thread_side: list = dataclasses.field(default_factory=list)


@dataclasses.dataclass
class Regions:
    bolts: list
    # Pairs of faces: lower side of the upper body, upper side of the lower.
    interfaces: list
    head_partner: list
    foot_partner: list
    support: list
    load: list
    # Walls of the tapped holes that the thread surfaces are tied to.
    thread_partner: list = dataclasses.field(default_factory=list)


def piece_elements(mesh, numbers, pieces):
    """Elements of one bolt by piece name."""
    sorted_elements = {name: [] for name in stack.PIECES}
    for number in numbers:
        corners = mesh.elements[number][:4]
        height = sum(mesh.nodes[node][1] for node in corners) / 4.0
        name = pieces.piece_at(height)
        if name is None:
            raise meshing.MeshError(f"element {number} lies outside its bolt")
        sorted_elements[name].append(number)
    empty = [name for name, found in sorted_elements.items() if not found]
    if empty:
        raise meshing.MeshError(f"bolt pieces without elements: {empty}")
    return sorted_elements


def bolt_region(mesh, bolt, numbers, pieces, tapped):
    shank = bolt.fastener.diameter / 2.0
    wide = bolt.fastener.head_diameter + bolt.fastener.nut_diameter
    outer = {
        name: faces.boundary(mesh, found)
        for name, found in piece_elements(mesh, numbers, pieces).items()
    }

    def ring(found):
        return faces.in_ring(mesh, found, bolt.x, bolt.z, shank, wide)

    head_low = faces.at_level(mesh, outer["head"], pieces.seat_plane)
    foot_high = faces.at_level(mesh, outer["foot"], pieces.foot_plane)
    return BoltRegion(
        name=bolt.name,
        elements=list(numbers),
        sections={
            "low": faces.at_level(mesh, outer["shank_b"], pieces.low_plane),
            "mid": faces.at_level(mesh, outer["shank_c"], pieces.mid_plane),
            "high": faces.at_level(mesh, outer["shank_c"], pieces.high_plane),
        },
        seat=ring(head_low),
        foot_seat=[] if tapped else ring(foot_high),
        head_top=faces.at_level(mesh, outer["head"], pieces.pieces[-1].top),
        foot_bottom=faces.at_level(mesh, outer["foot"], pieces.pieces[0].bottom),
        thread_side=faces.on_cylinder(mesh, outer["foot"], bolt.x, bolt.z, shank) if tapped else [],
    )


def body_face(mesh, case, outer, index, name):
    """Faces of a body by the name used in a case."""
    body = case.joint.bodies[index]
    bottom, top = stack.layers(case.joint)[index]
    if name == "top":
        return faces.at_level(mesh, outer, top)
    if name == "bottom":
        return faces.at_level(mesh, outer, bottom)
    place = adjoining.placed(case.joint, index)
    if name == "end" and place:
        return faces.at_level(mesh, outer, place.end)
    if name == "outer" and body.shape == "rectangle":
        return faces.on_sides(mesh, outer, body)
    if name == "outer":
        return faces.on_cylinder(mesh, outer, body.x, body.z, body.size_a / 2.0)
    raise ValueError(f"no face {name} on body {index}")


def partner(mesh, level_faces, bolts, diameter):
    """Faces of a body plane within reach of any bolt axis."""
    found = {}
    for bolt in bolts:
        reach = SEAT_REACH * diameter(bolt.fastener)
        for face in faces.in_ring(mesh, level_faces, bolt.x, bolt.z, -1.0, reach):
            found[(face.element, face.side)] = face
    return list(found.values())


def build(mesh, case, stacks):
    joint = case.joint
    layers = stack.layers(joint)
    outer = [
        faces.boundary(mesh, mesh.groups[f"BODY{index}"])
        for index in range(len(joint.bodies))
    ]
    bolts = [
        bolt_region(mesh, bolt, mesh.groups[f"BOLT{index}"], pieces, joint.tapped)
        for index, (bolt, pieces) in enumerate(zip(joint.bolts, stacks))
    ]
    interfaces = [
        (
            faces.at_level(mesh, outer[index + 1], layers[index][1]),
            faces.at_level(mesh, outer[index], layers[index][1]),
        )
        for index in range(len(joint.bodies) - 1)
    ]
    seats = {pieces.seat_plane for pieces in stacks}
    head_level = [face for level in seats for face in faces.at_level(mesh, outer[-1], level)]
    foot_level = faces.at_level(mesh, outer[0], layers[0][0])
    support = case.support
    load = case.load
    held = []
    loaded = []
    if support:
        held = body_face(mesh, case, outer[support.body], support.body, support.face)
    if load.kind in ("coupling", "pressure"):
        loaded = body_face(mesh, case, outer[load.body], load.body, load.face)
    thread_partner = []
    if joint.tapped and case.contact.thread == "tie":
        for bolt in joint.bolts:
            radius = bolt.fastener.hole_diameter / 2.0
            thread_partner += faces.on_cylinder(mesh, outer[0], bolt.x, bolt.z, radius)
    foot_partner = []
    if not joint.tapped:
        foot_partner = partner(mesh, foot_level, joint.bolts, lambda f: f.nut_diameter)
    return Regions(
        bolts=bolts,
        interfaces=interfaces,
        head_partner=partner(mesh, head_level, joint.bolts, lambda f: f.head_diameter),
        foot_partner=foot_partner,
        thread_partner=thread_partner,
        support=held,
        load=loaded,
    )
