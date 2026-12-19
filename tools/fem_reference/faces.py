# BoltJointCheck - tools/fem_reference/faces.py
# Outer faces of element groups and their choice by position.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Fable 5.2
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Finds the faces of a group of tetrahedra that no second element of the
group shares, and picks faces by the position of their corner nodes.

Faces are numbered as in CalculiX: 1 = nodes 1-2-3, 2 = 1-4-2, 3 = 2-4-3,
4 = 3-4-1.
"""

import dataclasses
import math

CORNERS = ((0, 1, 2), (0, 3, 1), (1, 3, 2), (2, 3, 0))
MIDS = ((4, 5, 6), (7, 8, 4), (8, 9, 5), (9, 7, 6))
# Distance in mm up to which a node counts as lying on a plane or cylinder.
TOLERANCE = 1.0e-4


@dataclasses.dataclass
class Face:
    element: int
    side: int
    corners: tuple
    mids: tuple

    def nodes(self):
        return self.corners + self.mids


def boundary(mesh, numbers):
    """Faces that belong to exactly one of the elements `numbers`."""
    open_faces = {}
    for number in numbers:
        nodes = mesh.elements[number]
        for side, (corners, mids) in enumerate(zip(CORNERS, MIDS), start=1):
            face = Face(
                number,
                side,
                tuple(nodes[index] for index in corners),
                tuple(nodes[index] for index in mids),
            )
            key = frozenset(face.corners)
            if key in open_faces:
                del open_faces[key]
            else:
                open_faces[key] = face
    return list(open_faces.values())


def at_level(mesh, faces, level):
    def lies(face):
        return all(abs(mesh.nodes[node][1] - level) < TOLERANCE for node in face.corners)

    return [face for face in faces if lies(face)]


def radius(point, x, z):
    return math.hypot(point[0] - x, point[2] - z)


def centre(mesh, face):
    points = [mesh.nodes[node] for node in face.corners]
    return tuple(sum(point[axis] for point in points) / 3.0 for axis in range(3))


def in_ring(mesh, faces, x, z, inner, outer):
    """Faces whose centre lies between two radii about the axis at x, z."""
    return [face for face in faces if inner < radius(centre(mesh, face), x, z) < outer]


def on_cylinder(mesh, faces, x, z, size):
    def lies(face):
        points = (mesh.nodes[node] for node in face.corners)
        return all(abs(radius(point, x, z) - size) < TOLERANCE for point in points)

    return [face for face in faces if lies(face)]


def on_sides(mesh, faces, body):
    """Faces on the four side planes of a rectangular body."""
    planes = (
        (0, body.x - body.size_a / 2),
        (0, body.x + body.size_a / 2),
        (2, body.z - body.size_b / 2),
        (2, body.z + body.size_b / 2),
    )

    def lies(face, axis, value):
        return all(abs(mesh.nodes[node][axis] - value) < TOLERANCE for node in face.corners)

    return [face for face in faces if any(lies(face, axis, value) for axis, value in planes)]


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def difference(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def face_area(mesh, face):
    """Area of a plane face with curved edges.

    The straight triangle plus, for every edge, the parabolic segment between
    the chord and the curve through the mid node: 4/3 of the triangle of the
    two corners and the mid node.
    """
    a, b, c = (mesh.nodes[node] for node in face.corners)
    normal = cross(difference(b, a), difference(c, a))
    length = math.sqrt(sum(value * value for value in normal))
    if length == 0.0:
        return 0.0
    unit = tuple(value / length for value in normal)
    area = length / 2.0
    edges = ((a, b), (b, c), (c, a))
    for (start, end), mid in zip(edges, face.mids):
        bulge = cross(difference(mesh.nodes[mid], start), difference(end, start))
        area += 4.0 / 3.0 * sum(u * v for u, v in zip(unit, bulge)) / 2.0
    return area


def area(mesh, faces):
    return sum(face_area(mesh, face) for face in faces)


def node_set(faces):
    return sorted({node for face in faces for node in face.nodes()})
