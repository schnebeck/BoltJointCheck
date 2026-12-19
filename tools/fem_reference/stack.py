# BoltJointCheck - tools/fem_reference/stack.py
# Heights of the bodies and of the pieces of every bolt.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Fable 5.2
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Derives the model heights from the joint.

A bolt is a stack of six cylinders along y: a foot (the engaged thread of a
tapped joint or the nut of a through joint), four pieces of the shank and the
head. The three planes between the shank pieces are the sections where forces
are read; they keep a distance from foot and head, where the stresses at the
corners are too rough to be summed. The middle plane carries the preload.
"""

import dataclasses

# Head height as a share of the nominal diameter.
HEAD_HEIGHT = {"socket": 1.0}
HEAD_HEIGHT_OTHER = 0.7
# Nut height as a share of the nominal diameter.
NUT_HEIGHT = 0.9
# Free depth of a tapped hole below the bolt end, share of the diameter.
HOLE_RUNOUT = 0.5
# Least material below a blind hole, share of the diameter.
HOLE_FLOOR = 0.25

# Distance of the outer sections from foot and head, share of the diameter,
# and its largest share of the free shank length.
SECTION_OFFSET = 0.5
SECTION_SHARE = 0.25

PIECES = ("foot", "shank_a", "shank_b", "shank_c", "shank_d", "head")


@dataclasses.dataclass
class Piece:
    name: str
    bottom: float
    top: float
    radius: float


@dataclasses.dataclass
class BoltStack:
    """Pieces of one bolt from the foot to the head, and its planes."""

    pieces: list
    foot_plane: float
    low_plane: float
    mid_plane: float
    high_plane: float
    seat_plane: float
    # Depth of the tapped hole below y = 0, zero for a through joint.
    hole_depth: float

    def piece_at(self, height):
        for piece in self.pieces:
            if piece.bottom < height < piece.top:
                return piece.name
        return None


def layers(joint):
    """Lower and upper y of every body, the first one ending at y = 0."""
    result = [(-joint.bodies[0].thickness, 0.0)]
    top = 0.0
    for body in joint.bodies[1:]:
        result.append((top, top + body.thickness))
        top += body.thickness
    return result


def head_height(fastener):
    share = HEAD_HEIGHT.get(fastener.head_kind, HEAD_HEIGHT_OTHER)
    return share * fastener.diameter


def tapped_foot(joint, fastener, seat):
    """Engaged thread and hole depth in the first body."""
    thickness = joint.bodies[0].thickness
    engaged = min(fastener.bolt_length - seat, thickness)
    depth = engaged + HOLE_RUNOUT * fastener.diameter
    if thickness - depth < HOLE_FLOOR * fastener.diameter:
        depth = thickness
    return Piece("foot", -engaged, 0.0, fastener.diameter / 2.0), depth


def bolt_stack(joint, fastener):
    top = layers(joint)[-1][1]
    seat = top - fastener.counterbore_depth
    shank = fastener.diameter / 2.0
    if joint.tapped:
        foot, hole_depth = tapped_foot(joint, fastener, seat)
        foot_plane = 0.0
    else:
        foot_plane = -joint.bodies[0].thickness
        nut_bottom = foot_plane - NUT_HEIGHT * fastener.diameter
        foot = Piece("foot", nut_bottom, foot_plane, fastener.nut_diameter / 2.0)
        hole_depth = 0.0
    mid = (foot_plane + seat) / 2.0
    offset = min(SECTION_OFFSET * fastener.diameter, SECTION_SHARE * (seat - foot_plane))
    low = foot_plane + offset
    high = seat - offset
    head_top = seat + head_height(fastener)
    pieces = [
        foot,
        Piece("shank_a", foot_plane, low, shank),
        Piece("shank_b", low, mid, shank),
        Piece("shank_c", mid, high, shank),
        Piece("shank_d", high, seat, shank),
        Piece("head", seat, head_top, fastener.head_diameter / 2.0),
    ]
    return BoltStack(pieces, foot_plane, low, mid, high, seat, hole_depth)
