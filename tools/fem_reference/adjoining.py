# BoltJointCheck - tools/fem_reference/adjoining.py
# Adjoining structure of the first or the last body as a solid of gmsh.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Opus 5.5
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Places the adjoining structure of a body as the project defines it.

A structure continues the first body downwards or the last body upwards.
Its outline has the kind of its body: a rectangle on a rectangular body, a
circle on a disc or a ring. With a wall it is hollow; the opening ends at
the face of the body, so the body stays closed there.
"""

import dataclasses

import stack


@dataclasses.dataclass
class Placed:
    """Heights of a structure: the face it stands on and its free end."""

    joined: float
    end: float

    @property
    def low(self):
        return min(self.joined, self.end)

    @property
    def high(self):
        return max(self.joined, self.end)

    @property
    def below(self):
        return self.end < self.joined


def placed(joint, index):
    """Heights of the structure of the body `index`, none without one."""
    part = joint.bodies[index].adjoining
    if part is None:
        return None
    bottom, top = stack.layers(joint)[index]
    if index == 0:
        return Placed(joined=bottom, end=bottom - part.height)
    if index == len(joint.bodies) - 1:
        return Placed(joined=top, end=top + part.height)
    return None


def prism(script, shape, outline, bottom, top):
    """Rectangular or circular prism along y; `outline` is (x, z, a, b)."""
    x, z, size_a, size_b = outline
    if shape == "rectangle":
        return script.rectangle(x, z, size_a, size_b, bottom, top)
    return script.cylinder(x, z, bottom, top, size_a / 2)


def write(script, body, place, solid, margin):
    """Joins the structure to the body solid `solid`.

    Returns the joined solid and the cutting tools of its opening.
    """
    part = body.adjoining
    outline = (part.x, part.z, part.size_a, part.size_b)
    outer = prism(script, body.shape, outline, place.low, place.high)
    joined = script.combine("BooleanUnion", script.tag(), [solid], [outer])
    if part.wall <= 0.0:
        return joined, []
    inner = (part.x, part.z, part.size_a - 2 * part.wall, part.size_b - 2 * part.wall)
    if place.below:
        low, high = place.end - margin, place.joined
    else:
        low, high = place.joined, place.end + margin
    return joined, [prism(script, body.shape, inner, low, high)]
