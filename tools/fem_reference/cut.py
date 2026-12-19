# BoltJointCheck - tools/fem_reference/cut.py
# Cut through every bolt shank where the preload acts.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Fable 5.2
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Separates the lower half of every bolt shank from the upper one.

All elements of the lower half that touch the mid plane, be it with a face,
an edge or a single node, get copies of their nodes in that plane. The pairs
of old and copied nodes are joined again by equations that leave one common
shift along the bolt axis free: the shortening by the preload.
"""

import faces

# Piece of the shank that ends at the mid plane from below.
LOWER_PIECE = "shank_b"


def split(mesh, stacks):
    """Cuts all bolts; returns for every bolt its pairs (upper, lower node)."""
    next_node = max(mesh.nodes) + 1
    cuts = []
    for index, pieces in enumerate(stacks):
        copies = {}
        for number in mesh.groups[f"BOLT{index}"]:
            nodes = mesh.elements[number]
            height = sum(mesh.nodes[node][1] for node in nodes[:4]) / 4.0
            if pieces.piece_at(height) != LOWER_PIECE:
                continue
            changed = list(nodes)
            for position, node in enumerate(nodes):
                if abs(mesh.nodes[node][1] - pieces.mid_plane) >= faces.TOLERANCE:
                    continue
                if node not in copies:
                    copies[node] = next_node
                    mesh.nodes[next_node] = mesh.nodes[node]
                    next_node += 1
                changed[position] = copies[node]
            mesh.elements[number] = tuple(changed)
        cuts.append(sorted(copies.items()))
    return cuts
