# BoltJointCheck - tools/fem_reference/tie.py
# Ties every node of one surface to the nearest point of another.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Opus 5.5
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Writes one `*EQUATION` per direction for each node of the bound surface.

The node follows the point of the partner surface nearest to it, found on
the flat triangle of the corners of each partner face and kept inside it.
The point moves with the six nodes of its face through the quadratic shape
functions. A node on the rim of the bound surface finds its point on the
rim of the partner, so no node is left free where the two rims do not
match exactly, as the projection of CalculiX `*TIE` leaves it.
"""

import math

# Weights below this share of the largest are left out of an equation.
SMALL = 1.0e-9


def nearest_on_triangle(point, a, b, c):
    """Barycentric coordinates of the point of the triangle nearest to
    `point`, by projection and, outside, by the nearest edge."""
    ab = [b[i] - a[i] for i in range(3)]
    ac = [c[i] - a[i] for i in range(3)]
    ap = [point[i] - a[i] for i in range(3)]
    d00 = sum(ab[i] * ab[i] for i in range(3))
    d01 = sum(ab[i] * ac[i] for i in range(3))
    d11 = sum(ac[i] * ac[i] for i in range(3))
    d20 = sum(ap[i] * ab[i] for i in range(3))
    d21 = sum(ap[i] * ac[i] for i in range(3))
    det = d00 * d11 - d01 * d01
    v = (d11 * d20 - d01 * d21) / det
    w = (d00 * d21 - d01 * d20) / det
    if v >= 0.0 and w >= 0.0 and v + w <= 1.0:
        return (1.0 - v - w, v, w)
    best = None
    corners = (a, b, c)
    for first, second in ((0, 1), (1, 2), (2, 0)):
        p, q = corners[first], corners[second]
        pq = [q[i] - p[i] for i in range(3)]
        length = sum(value * value for value in pq)
        t = sum((point[i] - p[i]) * pq[i] for i in range(3)) / length
        t = min(1.0, max(0.0, t))
        spot = [p[i] + t * pq[i] for i in range(3)]
        gap = math.dist(point, spot)
        if best is None or gap < best[0]:
            share = [0.0, 0.0, 0.0]
            share[first] = 1.0 - t
            share[second] = t
            best = (gap, tuple(share))
    return best[1]


def shape(share):
    """Quadratic shape functions of the six face nodes, corners first, the
    mid-side node k between corners k and k + 1."""
    l0, l1, l2 = share
    return (
        l0 * (2.0 * l0 - 1.0),
        l1 * (2.0 * l1 - 1.0),
        l2 * (2.0 * l2 - 1.0),
        4.0 * l0 * l1,
        4.0 * l1 * l2,
        4.0 * l2 * l0,
    )


def buckets(mesh, faces, size):
    cells = {}
    for face in faces:
        points = [mesh.nodes[node] for node in face.corners]
        low = [min(p[i] for p in points) for i in range(3)]
        high = [max(p[i] for p in points) for i in range(3)]
        span = [range(int(math.floor(low[i] / size)), int(math.floor(high[i] / size)) + 1) for i in range(3)]
        for i in span[0]:
            for j in span[1]:
                for k in span[2]:
                    cells.setdefault((i, j, k), []).append(face)
    return cells


def nearest(mesh, cells, size, point, reach):
    home = [int(math.floor(point[i] / size)) for i in range(3)]
    steps = int(math.ceil(reach / size))
    best = None
    seen = set()
    for i in range(home[0] - steps, home[0] + steps + 1):
        for j in range(home[1] - steps, home[1] + steps + 1):
            for k in range(home[2] - steps, home[2] + steps + 1):
                for face in cells.get((i, j, k), ()):
                    if id(face) in seen:
                        continue
                    seen.add(id(face))
                    corners = [mesh.nodes[node] for node in face.corners]
                    share = nearest_on_triangle(point, *corners)
                    spot = [sum(share[n] * corners[n][i] for n in range(3)) for i in range(3)]
                    gap = math.dist(point, spot)
                    if best is None or gap < best[0]:
                        best = (gap, face, share)
    return best


def equations(deck, mesh, bound, partner, reach):
    """Ties the nodes of the faces `bound` to the faces `partner` within
    `reach` mm; returns the numbers of tied nodes and of nodes left free
    because no partner face lies within reach."""
    size = max(math.dist(mesh.nodes[f.corners[0]], mesh.nodes[f.corners[1]]) for f in partner)
    cells = buckets(mesh, partner, size)
    partner_nodes = {node for face in partner for node in face.nodes()}
    tied = 0
    free = 0
    lines = ["*EQUATION"]
    for node in sorted({node for face in bound for node in face.nodes()}):
        if node in partner_nodes:
            continue
        found = nearest(mesh, cells, size, mesh.nodes[node], reach)
        if found is None or found[0] > reach:
            free += 1
            continue
        weights = shape(found[2])
        largest = max(abs(value) for value in weights)
        terms = [(n, value) for n, value in zip(found[1].nodes(), weights) if abs(value) > SMALL * largest]
        for direction in (1, 2, 3):
            lines.append(str(len(terms) + 1))
            parts = [f"{node}, {direction}, 1.0"]
            parts += [f"{n}, {direction}, {-value:.12g}" for n, value in terms]
            for start in range(0, len(parts), 4):
                lines.append(", ".join(parts[start : start + 4]))
        tied += 1
    if tied:
        deck.add(*lines)
    return tied, free
