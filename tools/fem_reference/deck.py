# BoltJointCheck - tools/fem_reference/deck.py
# Model part of the CalculiX input: mesh, materials, contact, preload, support.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Fable 5.2
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Writes everything of the input file that holds for all steps.

Contact is the face-to-face penalty contact with a linear pressure law and
friction. Every bolt is cut in the mid plane of its shank and joined again
by equations that leave the shortening by the preload free.
Every part hangs on nine weak springs to the ground, so that no part is free
before its contact closes; their forces stay far below one newton.
"""

import dataclasses

import faces
import tie

# Stiffness of one stabilising spring in N/mm and its length in mm.
SOFT_STIFFNESS = 1.0
SOFT_LENGTH = 10.0
TIE_TOLERANCE = 0.01
# Distance in mm up to which a node under a tied head finds its partner: the
# rims of head and bearing face are polygons of their own and lie apart by
# a few hundredths where they cross.
SEAT_REACH = 0.1
PER_LINE = 10


@dataclasses.dataclass
class Numbers:
    """Node numbers the deck adds to those of the mesh."""

    preload: list
    reference: int | None
    rotation: int | None


class Deck:
    def __init__(self, mesh):
        self.lines = []
        self.mesh = mesh
        self.next_node = max(mesh.nodes) + 1
        self.next_element = max(mesh.elements) + 1

    def add(self, *lines):
        self.lines.extend(lines)

    def node(self, point, node_set):
        number = self.next_node
        self.next_node += 1
        place = ", ".join(f"{value:.9g}" for value in point)
        self.add(f"*NODE, NSET={node_set}", f"{number}, {place}")
        return number

    def listed(self, head, numbers):
        self.add(head)
        numbers = list(numbers)
        for start in range(0, len(numbers), PER_LINE):
            self.add(", ".join(str(number) for number in numbers[start : start + PER_LINE]))

    def surface(self, name, found):
        if not found:
            raise ValueError(f"no faces for the surface {name}")
        self.add(f"*SURFACE, NAME={name}, TYPE=ELEMENT")
        self.lines.extend(f"{face.element}, S{face.side}" for face in found)


def mesh_part(deck, mesh):
    deck.add("*NODE, NSET=NALL")
    for number, (x, y, z) in mesh.nodes.items():
        deck.add(f"{number}, {x:.12g}, {y:.12g}, {z:.12g}")
    for name, numbers in mesh.groups.items():
        deck.add(f"*ELEMENT, TYPE=C3D10, ELSET={name}")
        for number in numbers:
            deck.add(f"{number}, " + ", ".join(str(node) for node in mesh.elements[number]))


def materials(deck, case):
    def solid(group, modulus):
        deck.add(
            f"*MATERIAL, NAME=M{group}",
            "*ELASTIC",
            f"{modulus:.9g}, {case.poisson:.9g}",
            f"*SOLID SECTION, ELSET={group}, MATERIAL=M{group}",
        )

    for index, body in enumerate(case.joint.bodies):
        solid(f"BODY{index}", body.modulus)
    for index, bolt in enumerate(case.joint.bolts):
        solid(f"BOLT{index}", bolt.fastener.modulus)


def interaction(deck, name, contact, friction):
    """Penalty contact with the normal stiffness of the case and a stick
    stiffness of its share of it."""
    stiffness = contact.stiffness
    deck.add(
        f"*SURFACE INTERACTION, NAME={name}",
        "*SURFACE BEHAVIOR, PRESSURE-OVERCLOSURE=LINEAR",
        f"{stiffness:.9g}",
    )
    if friction > 0.0:
        deck.add("*FRICTION", f"{friction:.9g}, {contact.stick_share * stiffness:.9g}")


def pair(deck, name, case, friction, slave, partner, tied=False):
    deck.surface(f"{name}S", slave)
    deck.surface(f"{name}M", partner)
    if tied:
        tie.equations(deck, deck.mesh, slave, partner, SEAT_REACH)
        return
    interaction(deck, f"C{name}", case.contact, friction)
    deck.add(f"*CONTACT PAIR, INTERACTION=C{name}, TYPE=SURFACE TO SURFACE", f"{name}S, {name}M")


def contacts(deck, case, regions):
    for index, (upper, lower) in enumerate(regions.interfaces):
        pair(deck, f"IF{index}", case, case.joint.friction_interface, upper, lower)
    tied = case.contact.head == "tie"
    seats = {}
    feet = {}
    for bolt, region in zip(case.joint.bolts, regions.bolts):
        seats.setdefault(bolt.fastener.friction_head, []).extend(region.seat)
        feet.setdefault(bolt.fastener.friction_head, []).extend(region.foot_seat)
    for index, (friction, found) in enumerate(seats.items()):
        pair(deck, f"SEAT{index}", case, friction, found, regions.head_partner, tied)
    for index, (friction, found) in enumerate(feet.items()):
        if found:
            pair(deck, f"FOOT{index}", case, friction, found, regions.foot_partner, tied)
    if regions.thread_partner:
        sides = [face for region in regions.bolts for face in region.thread_side]
        reach = max(bolt.fastener.hole_diameter - bolt.fastener.diameter for bolt in case.joint.bolts)
        tie.equations(deck, deck.mesh, sides, regions.thread_partner, reach + TIE_TOLERANCE)


def preload_sections(deck, case, regions, stacks, cuts):
    """One node per bolt whose first value is the shortening of the shank.

    Lower node = upper node + shortening along y; x and z stay equal.
    """
    numbers = []
    for index, (bolt, region, pieces) in enumerate(zip(case.joint.bolts, regions.bolts, stacks)):
        number = deck.node((bolt.x, pieces.mid_plane, bolt.z), "NPRE")
        deck.add("*EQUATION")
        for upper, lower in cuts[index]:
            deck.add("3", f"{lower}, 2, 1.0, {upper}, 2, -1.0, {number}, 1, -1.0")
            deck.add("2", f"{lower}, 1, 1.0, {upper}, 1, -1.0")
            deck.add("2", f"{lower}, 3, 1.0, {upper}, 3, -1.0")
        for name, found in region.sections.items():
            deck.surface(f"SEC{index}{name[0].upper()}", found)
        numbers.append(number)
    return numbers


def springs(deck, mesh):
    """Three nodes of every part on springs along x, y and z."""
    ground = []
    elements = []
    for numbers in mesh.groups.values():
        nodes = {node for number in numbers for node in mesh.elements[number][:4]}
        chosen = {
            min(nodes, key=lambda node: mesh.nodes[node][0]),
            max(nodes, key=lambda node: mesh.nodes[node][0]),
            max(nodes, key=lambda node: mesh.nodes[node][2]),
        }
        for node in sorted(chosen):
            for axis in range(3):
                point = list(mesh.nodes[node])
                point[axis] += SOFT_LENGTH
                ground.append(deck.node(point, "NGROUND"))
                elements.append((node, ground[-1]))
    deck.add("*ELEMENT, TYPE=SPRINGA, ELSET=SOFT")
    for first, second in elements:
        deck.add(f"{deck.next_element}, {first}, {second}")
        deck.next_element += 1
    deck.add("*SPRING, ELSET=SOFT", "", f"{SOFT_STIFFNESS:.6e}", "*BOUNDARY", "NGROUND, 1, 3")


def support_and_coupling(deck, case, regions):
    reference = None
    rotation = None
    if regions.support:
        deck.listed("*NSET, NSET=NSUPPORT", faces.node_set(regions.support))
        if case.support.kind == "free":
            # Cylindrical axes about the body's centre line along y:
            # 1 radial, 2 circumferential, 3 axial; the radius stays free.
            body = case.joint.bodies[case.support.body]
            axis = f"{body.x:.9g}, 0, {body.z:.9g}, {body.x:.9g}, 1, {body.z:.9g}"
            deck.add("*TRANSFORM, NSET=NSUPPORT, TYPE=C", axis)
            deck.add("*BOUNDARY", "NSUPPORT, 2, 3")
        else:
            last = 3 if case.support.kind == "fixed" else 2
            first = 1 if case.support.kind == "fixed" else 2
            deck.add("*BOUNDARY", f"NSUPPORT, {first}, {last}")
    if regions.load:
        deck.listed("*NSET, NSET=NLOAD", faces.node_set(regions.load))
    if case.load.kind == "coupling":
        point = case.joint.loads[0].point if case.joint.loads else (0.0, 0.0, 0.0)
        reference = deck.node(point, "NPROBE")
        rotation = deck.node(point, "NPROBE")
        deck.add(f"*RIGID BODY, NSET=NLOAD, REF NODE={reference}, ROT NODE={rotation}")
    return reference, rotation


def model(mesh, case, regions, stacks, cuts):
    """Lines of the model part and the node numbers it adds."""
    deck = Deck(mesh)
    mesh_part(deck, mesh)
    materials(deck, case)
    contacts(deck, case, regions)
    preload = preload_sections(deck, case, regions, stacks, cuts)
    springs(deck, mesh)
    reference, rotation = support_and_coupling(deck, case, regions)
    return deck.lines, Numbers(preload, reference, rotation)
