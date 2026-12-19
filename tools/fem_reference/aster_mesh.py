# BoltJointCheck - tools/fem_reference/aster_mesh.py
# Writes the mesh of a CalculiX reference job in the text format of Code_Aster.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Opus 5.5
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Mesh of the job: the solids, every element face of a surface as a face
element, the springs, one point element per loaded node and the groups.

Both programs number the nodes of the ten-node tetrahedron alike. A section
gets the group of its nodes and the group of the bolt elements on the side
of the elements that own its faces: the internal forces of those elements
at the section nodes add up to the force in the section.
"""

import dataclasses

PER_LINE = 8
# Corners of the four faces of a tetrahedron, as CalculiX numbers them.
CORNERS = ((0, 1, 2), (0, 3, 1), (1, 3, 2), (2, 3, 0))
# Node of the tetrahedron in the middle of an edge.
MIDDLE = {(0, 1): 4, (1, 2): 5, (0, 2): 6, (0, 3): 7, (1, 3): 8, (2, 3): 9}


@dataclasses.dataclass
class Section:
    name: str
    nodes: list
    side: list
    centre: tuple


def face_nodes(element, side):
    corners = [element[at] for at in CORNERS[side - 1]]
    picks = CORNERS[side - 1]
    middles = [element[MIDDLE[tuple(sorted((picks[i], picks[(i + 1) % 3])))]] for i in range(3)]
    return corners + middles


def centroid(deck, element):
    corners = deck.elements[element][1][:4]
    return tuple(sum(deck.nodes[node][axis] for node in corners) / 4.0 for axis in range(3))


def minus(a, b):
    return tuple(a[i] - b[i] for i in range(3))


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def dot(a, b):
    return sum(a[i] * b[i] for i in range(3))


def section(deck, name, bolt):
    """Nodes, side elements and area centre of the section surface `name`."""
    found = deck.surfaces[name]
    nodes = set()
    area = 0.0
    weighted = [0.0, 0.0, 0.0]
    normal = None
    for element, side in found:
        points = face_nodes(deck.elements[element][1], side)
        nodes.update(points)
        a, b, c = (deck.nodes[node] for node in points[:3])
        twice = cross(minus(b, a), minus(c, a))
        normal = normal or twice
        size = 0.5 * dot(twice, twice) ** 0.5
        area += size
        for axis in range(3):
            weighted[axis] += size * (a[axis] + b[axis] + c[axis]) / 3.0
    centre = tuple(value / area for value in weighted)
    owner = centroid(deck, found[0][0])
    sign = 1.0 if dot(minus(owner, centre), normal) > 0.0 else -1.0
    side = [e for e in deck.elsets[bolt] if sign * dot(minus(centroid(deck, e), centre), normal) > 0.0]
    return Section(name, sorted(nodes), side, centre)


def sections(deck):
    found = []
    for name in deck.steps[0].printed_sections:
        bolt = f"BOLT{name[3:-1]}"
        found.append(section(deck, name, bolt))
    return found


def single_nodes(deck, points):
    """Nodes that a load, an equation or a turned support names alone."""
    found = set(points)
    found.update(node for terms in deck.equations for node, _, _ in terms)
    for nset, _, _ in deck.transforms:
        found.update(deck.nsets[nset])
    return sorted(found)


def excluded(deck):
    """Per contact surface its nodes that a support or an equation holds:
    Code_Aster takes them out of the contact, where both would fix the
    same motion twice. An equation holds only its first node, which it
    makes follow the others; a node that only lends its motion to a tie
    keeps its contact, as in CalculiX."""
    held = set()
    for nset, _, _ in deck.boundaries:
        held.update(deck.nsets[nset])
    for nset, _, _ in deck.rigid:
        held.update(deck.nsets[nset])
    held.update(terms[0][0] for terms in deck.equations)
    found = {}
    for _, slave, master in deck.pairs:
        for surface in (slave, master):
            nodes = {n for e, side in deck.surfaces[surface] for n in face_nodes(deck.elements[e][1], side)}
            if nodes & held:
                found[surface] = sorted(nodes & held)
    return found


def area(deck, surface):
    """Area of the faces of `surface`, from their corners."""
    total = 0.0
    for element, side in deck.surfaces[surface]:
        a, b, c = (deck.nodes[n] for n in face_nodes(deck.elements[element][1], side)[:3])
        twice = cross(minus(b, a), minus(c, a))
        total += 0.5 * dot(twice, twice) ** 0.5
    return total


# Code_Aster reads at most this many characters of a line of the mesh file.
WIDTH = 80


def wrapped(line):
    """The line broken at blanks into lines of at most WIDTH characters."""
    pieces = []
    current = ""
    for token in line.split():
        if current and len(current) + 1 + len(token) > WIDTH:
            pieces.append(current)
            current = token
        else:
            current = f"{current} {token}" if current else token
    pieces.append(current)
    return pieces


def block(kind, lines):
    return [kind] + [piece for line in lines for piece in wrapped(line)] + ["FINSF"]


def group(kind, name, members, prefix):
    lines = []
    for start in range(0, len(members), PER_LINE):
        lines.append(" ".join(f"{prefix}{member}" for member in members[start : start + PER_LINE]))
    return block(kind, [name] + lines)


def steadied(deck):
    """Two more nodes per part that a soft spring holds: the node of the part
    farthest from the held one and the node farthest from the line through
    both. Soft springs on them hold the turns of a part as well, which the
    contact of Code_Aster does not before it carries pressure."""
    held = {nodes[0] for kind, nodes in deck.elements.values() if kind == "SPRINGA"}
    found = set()
    for name, _ in deck.solids:
        for corners in pieces(deck, deck.elsets[name]):
            holding = sorted(held & corners)
            if not holding:
                continue
            base = deck.nodes[holding[0]]
            far = max(sorted(corners), key=lambda other: gap(deck.nodes[other], base))
            axis = [deck.nodes[far][k] - base[k] for k in range(3)]
            side = max(sorted(corners), key=lambda other: off_line(deck.nodes[other], base, axis))
            found.update((far, side))
    return sorted(found)


def pieces(deck, elements):
    """Corner nodes of each connected piece of the elements."""
    parent = {}

    def root(node):
        while parent.setdefault(node, node) != node:
            parent[node] = parent[parent[node]]
            node = parent[node]
        return node

    for element in elements:
        corners = deck.elements[element][1][:4]
        for other in corners[1:]:
            parent[root(other)] = root(corners[0])
    groups = {}
    for node in parent:
        groups.setdefault(root(node), set()).add(node)
    return list(groups.values())


def gap(one, two):
    return sum((one[k] - two[k]) ** 2 for k in range(3)) ** 0.5


def off_line(point, base, axis):
    """Distance of the point from the line through base along axis."""
    rel = [point[k] - base[k] for k in range(3)]
    cross = [rel[1] * axis[2] - rel[2] * axis[1], rel[2] * axis[0] - rel[0] * axis[2], rel[0] * axis[1] - rel[1] * axis[0]]
    return sum(c * c for c in cross) ** 0.5


def write(deck, found, path):
    """Mesh file; returns the names of the point groups of the loaded nodes."""
    lines = block("TITRE", ["mesh of a CalculiX reference job"])
    lines += block("COOR_3D", [f"N{node} {x:.12g} {y:.12g} {z:.12g}" for node, (x, y, z) in deck.nodes.items()])
    solids = [f"M{e} " + " ".join(f"N{n}" for n in nodes) for e, (kind, nodes) in deck.elements.items() if kind == "C3D10"]
    lines += block("TETRA10", solids)
    springs = [f"M{e} N{nodes[0]} N{nodes[1]}" for e, (kind, nodes) in deck.elements.items() if kind == "SPRINGA"]
    lines += block("SEG2", springs)
    faces = {}
    members = {}
    for name, found_faces in deck.surfaces.items():
        members[name] = []
        for element, side in found_faces:
            nodes = tuple(face_nodes(deck.elements[element][1], side))
            key = tuple(sorted(nodes))
            if key not in faces:
                faces[key] = (f"F{len(faces) + 1}", nodes)
            members[name].append(faces[key][0])
    lines += block("TRIA6", [label + " " + " ".join(f"N{n}" for n in nodes) for label, nodes in faces.values()])
    points = sorted({node for step in deck.steps for node, _, _ in step.loads} | {n for n, _ in deck.steps[-1].fixed})
    points += [ref for _, ref, _ in deck.rigid if ref not in points]
    rotations = {rot for _, _, rot in deck.rigid}
    points = [node for node in points if node not in rotations]
    steady = steadied(deck)
    lines += block("POI1", [f"P{node} N{node}" for node in points] + [f"S{node} N{node}" for node in steady])
    for name, elements in deck.elsets.items():
        lines += group("GROUP_MA", name, elements, "M")
    for name, labels in members.items():
        lines += group("GROUP_MA", name, labels, "")
    lines += group("GROUP_MA", "POINTS", points, "P")
    if steady:
        lines += group("GROUP_MA", "STEADY", steady, "S")
    for node in points:
        lines += group("GROUP_MA", f"P{node}", [node], "P")
    for node in single_nodes(deck, points):
        lines += group("GROUP_NO", f"G{node}", [node], "N")
    for name, nodes in deck.nsets.items():
        if name != "NALL":
            lines += group("GROUP_NO", name, nodes, "N")
    for slave, nodes in excluded(deck).items():
        lines += group("GROUP_NO", f"X{slave}", nodes, "N")
    for item in found:
        lines += group("GROUP_MA", f"D{item.name[3:]}", item.side, "M")
        lines += group("GROUP_NO", f"N{item.name[3:]}", item.nodes, "N")
    lines.append("FIN")
    with open(path, "w", encoding="utf-8") as target:
        target.write("\n".join(lines) + "\n")
    return points
