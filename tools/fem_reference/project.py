# BoltJointCheck - tools/fem_reference/project.py
# Reader of project files: bodies, fastener types, bolts, loads.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Fable 5.2
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Reads a project file into the values the reference model needs.

Axes as in the program: the bolt array lies in the x-z plane, y is the bolt
axis. The first body lies below y = 0, all others are stacked above it.
"""

import dataclasses
import math
import tomllib

COUNT_LIMIT = 200


@dataclasses.dataclass
class Adjoining:
    """Prism that continues the first body down or the last body up.

    size_a is the extent in x of a rectangle or the outer diameter of a
    circle, size_b the extent in z of a rectangle; a wall of zero leaves the
    structure solid.
    """

    size_a: float
    size_b: float
    x: float
    z: float
    height: float
    wall: float


@dataclasses.dataclass
class Body:
    name: str
    shape: str
    size_a: float
    size_b: float
    x: float
    z: float
    thickness: float
    modulus: float
    adjoining: Adjoining | None = None


@dataclasses.dataclass
class Fastener:
    name: str
    diameter: float
    head_kind: str
    head_diameter: float
    hole_diameter: float
    bolt_length: float
    modulus: float
    friction_head: float
    nut_diameter: float
    counterbore_depth: float = 0.0
    counterbore_diameter: float = 0.0


@dataclasses.dataclass
class Bolt:
    name: str
    x: float
    z: float
    fastener: Fastener


@dataclasses.dataclass
class Load:
    point: tuple
    force: tuple
    moment: tuple


@dataclasses.dataclass
class Joint:
    bodies: list
    bolts: list
    loads: list
    tapped: bool
    friction_interface: float


def read_adjoining(table):
    if table is None:
        return None
    return Adjoining(
        size_a=table["size_a"],
        size_b=table.get("size_b", 0.0),
        x=table["x"],
        z=table["z"],
        height=table["height"],
        wall=table.get("wall", 0.0),
    )


def read_body(table):
    return Body(
        name=table["name"],
        shape=table["shape"],
        size_a=table["size_a"],
        size_b=table["size_b"],
        x=table["x"],
        z=table["z"],
        thickness=table["thickness"],
        modulus=table["material"]["modulus"],
        adjoining=read_adjoining(table.get("adjoining")),
    )


def read_fastener(table):
    counterbore = table.get("counterbore", {})
    return Fastener(
        name=table["name"],
        diameter=table["diameter"],
        head_kind=table["head_kind"],
        head_diameter=table["head_diameter"],
        hole_diameter=table["hole_diameter"],
        bolt_length=table["bolt_length"],
        modulus=table["modulus_bolt"],
        friction_head=table["friction_head"],
        nut_diameter=table["nut"]["bearing_diameter"],
        counterbore_depth=counterbore.get("depth", 0.0),
        counterbore_diameter=counterbore.get("diameter", 0.0),
    )


def line_offsets(layout):
    angle = math.radians(layout["angle"])
    count = min(layout["count"], COUNT_LIMIT)
    steps = [index * layout["spacing"] for index in range(count)]
    return [(step * math.cos(angle), step * math.sin(angle)) for step in steps]


def grid_offsets(layout):
    rows = range(min(layout["count_x"], COUNT_LIMIT))
    columns = range(min(layout["count_z"], COUNT_LIMIT))
    return [
        (row * layout["spacing_x"], column * layout["spacing_z"])
        for row in rows
        for column in columns
    ]


def circle_offsets(layout):
    count = min(layout["count"], COUNT_LIMIT)
    step = 360.0 / max(count, 1)
    angles = [math.radians(layout["angle"] + index * step) for index in range(count)]
    radius = layout["diameter"] / 2.0
    return [(radius * math.cos(angle), radius * math.sin(angle)) for angle in angles]


OFFSETS = {"line": line_offsets, "grid": grid_offsets, "circle": circle_offsets}


def pattern_bolts(pattern, fasteners):
    """Bolts of one pattern in the order and with the names of the program."""
    layout = pattern["layout"]
    fastener = fasteners[pattern["fastener"]]
    if layout == "single":
        return [Bolt(pattern["name"], pattern["x"], pattern["z"], fastener)]
    (kind, values), = layout.items()
    offsets = OFFSETS[kind](values)
    return [
        Bolt(
            f"{pattern['name']}-{index + 1}",
            pattern["x"] + offset[0],
            pattern["z"] + offset[1],
            fastener,
        )
        for index, offset in enumerate(offsets)
    ]


def read_joint(path):
    with open(path, "rb") as source:
        joint = tomllib.load(source)["joint"]
    fasteners = [read_fastener(table) for table in joint["fasteners"]]
    bolts = []
    for pattern in joint["patterns"]:
        bolts.extend(pattern_bolts(pattern, fasteners))
    loads = [
        Load(tuple(load["point"]), tuple(load["force"]), tuple(load["moment"]))
        for load in joint.get("loads", [])
    ]
    assembly = joint["assembly"]
    return Joint(
        bodies=[read_body(table) for table in joint["bodies"]],
        bolts=bolts,
        loads=loads,
        tapped=assembly["joint_kind"] == "tapped",
        friction_interface=assembly["friction_interface"],
    )
