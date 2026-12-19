# BoltJointCheck - tools/fem_reference/same_mesh_read.py
# Readers for the comparison of the kernel with CalculiX on the same mesh.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Fable 5.2
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Reads the kernel's record of a model and the printed results of CalculiX.

Both come back as a `Result` with the node numbers of the deck. CalculiX
prints seven significant digits; that is the resolution of the comparison.
"""

import dataclasses
import re

MAX_LINES = 5_000_000
BLOCK = re.compile(r"^\s*(displacements|forces)\s+\(.*\)\s+for set\s+(\S+)\s+and time")


@dataclasses.dataclass
class Pair:
    lower: int
    upper: int
    stiffness: float
    closed: bool
    # For a closed pair with friction: its area, the spring per area in the
    # plane, the constant part of its shear stress in x and z, its
    # coefficient of friction and whether it slides.
    plane: tuple = ()


@dataclasses.dataclass
class Bolt:
    name: str
    foot: int
    head: int
    preload: float
    stiffness: float
    start: float
    force: float


@dataclasses.dataclass
class Beam:
    """A bolt with its whole stiffness in the second step."""

    places: list = dataclasses.field(default_factory=list)
    matrix: list = dataclasses.field(default_factory=list)
    held: list = dataclasses.field(default_factory=list)
    ends: list = dataclasses.field(default_factory=list)


@dataclasses.dataclass
class Result:
    moves: dict = dataclasses.field(default_factory=dict)
    reactions: dict = dataclasses.field(default_factory=dict)
    pairs: list = dataclasses.field(default_factory=list)
    bolts: list = dataclasses.field(default_factory=list)
    beams: dict = dataclasses.field(default_factory=dict)
    seconds: float = 0.0


def lines_of(path):
    with open(path, "r", encoding="utf-8", errors="replace") as source:
        for count, line in enumerate(source):
            if count > MAX_LINES:
                raise ValueError(f"more than {MAX_LINES} lines in {path}")
            yield line


def read_record(path):
    """The kernel's result as the example `same_mesh` wrote it."""
    result = Result()
    for line in lines_of(path):
        fields = line.strip().split(",")
        kind = fields[0]
        if kind == "move":
            result.moves[int(fields[1])] = tuple(float(value) for value in fields[2:5])
        elif kind == "reaction":
            result.reactions[(int(fields[1]), int(fields[2]))] = float(fields[3])
        elif kind == "pair":
            stiffness = float(fields[3])
            pair = Pair(int(fields[1]), int(fields[2]), stiffness, fields[4] == "1")
            if len(fields) > 5:
                numbers = [float(value) for value in fields[5:10]]
                pair.plane = (*numbers, fields[10] == "1")
            result.pairs.append(pair)
        elif kind == "bolt":
            numbers = [float(value) for value in fields[4:8]]
            result.bolts.append(Bolt(fields[1], int(fields[2]), int(fields[3]), *numbers))
        elif kind in ("places", "matrix", "held", "ends"):
            beam = result.beams.setdefault(fields[1], Beam())
            if kind == "places":
                numbers = [int(value) for value in fields[2:]]
                beam.places = list(zip(numbers[0::2], numbers[1::2]))
            else:
                setattr(beam, kind, [float(value) for value in fields[2:]])
        elif kind == "seconds":
            result.seconds = float(fields[1])
    return result


def read_dat(path):
    """Displacements and reaction forces of the last increment in job.dat."""
    result = Result()
    target = None
    for line in lines_of(path):
        head = BLOCK.match(line)
        if head:
            target = {}
            if head.group(1) == "displacements":
                result.moves = target
            else:
                result.reactions = target
            continue
        fields = line.split()
        # CalculiX marks values in the local system of a node with "L".
        if fields[-1:] == ["L"]:
            fields = fields[:-1]
        if target is None or len(fields) != 4:
            continue
        try:
            node = int(fields[0])
            values = tuple(float(value) for value in fields[1:])
        except ValueError:
            continue
        target[node] = values
    if result.reactions:
        by_axis = {}
        for node, values in result.reactions.items():
            for axis in range(3):
                by_axis[(node, axis + 1)] = values[axis]
        result.reactions = by_axis
    return result
