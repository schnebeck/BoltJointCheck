# BoltJointCheck - tools/fem_reference/case.py
# Case of a reference calculation: project, preload, support, load, mesh.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Fable 5.2
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""A case names a project file and everything the project does not hold:
where the joint is supported, where the loads enter and how fine the mesh is.
"""

import dataclasses
import pathlib
import tomllib

import project


@dataclasses.dataclass
class Support:
    """Nodes of one body face that are held.

    Faces of a body here and in LoadEntry: "bottom", "top", "outer" and
    "end", the free end of its adjoining structure.
    """

    body: int
    face: str
    # "fixed" holds all directions, "axial" only the bolt direction y,
    # "free" a circular lateral face axially and circumferentially.
    kind: str = "fixed"


@dataclasses.dataclass
class LoadEntry:
    """Way the working load enters the model.

    "coupling": the loads of the project act on a rigid coupling of one body
    face, multiplied by `scale`.
    "bolt_ends": the force `axial` pulls at the head and at the nut of every
    bolt, which is the load introduction under the head.
    "pressure": the force `axial` acts evenly on one body face along y.
    "none": no working load.
    """

    kind: str = "none"
    body: int = 0
    face: str = "bottom"
    scale: float = 1.0
    axial: float = 0.0


@dataclasses.dataclass
class Mesh:
    size_min: float = 1.5
    size_max: float = 8.0
    node_limit: int = 100000
    # Straight edges place the mid nodes on the chords; thin walls then
    # keep a positive Jacobian in every element.
    straight_edges: bool = False


@dataclasses.dataclass
class Contact:
    # Normal stiffness of the contact in N/mm^3.
    stiffness: float = 2.0e6
    # "contact" lets the head slide with friction, "tie" bonds it.
    head: str = "contact"
    # Stick stiffness of the friction as a share of the normal stiffness.
    stick_share: float = 0.1
    # "bonded" fills the tapped hole to the nominal diameter and joins the
    # engaged thread to the first body by common nodes; "tie" keeps the
    # clearance hole d_h there and ties the thread surface across the gap
    # to the hole wall.
    thread: str = "bonded"
    # The tapped hole runs through the first body, as in the kernel, in
    # place of ending below the engaged thread where the body has a floor.
    through: bool = False


@dataclasses.dataclass
class Case:
    name: str
    joint: project.Joint
    preload: float = 0.0
    support: Support | None = None
    load: LoadEntry = dataclasses.field(default_factory=LoadEntry)
    mesh: Mesh = dataclasses.field(default_factory=Mesh)
    contact: Contact = dataclasses.field(default_factory=Contact)
    poisson: float = 0.3


KEYS = {"project", "preload", "support", "load", "adjoining", "mesh", "contact", "poisson"}


def optional(kind, table):
    return kind(**table) if table is not None else None


def without_structures(joint):
    bodies = [dataclasses.replace(body, adjoining=None) for body in joint.bodies]
    return dataclasses.replace(joint, bodies=bodies)


def read_case(path):
    """Case of the file `path`. The adjoining structures of the project
    belong to the model unless the case sets `adjoining = false`.
    """
    path = pathlib.Path(path)
    with open(path, "rb") as source:
        table = tomllib.load(source)
    unknown = sorted(set(table) - KEYS)
    if unknown:
        raise ValueError(f"unknown keys in {path}: {unknown}")
    joint = project.read_joint(path.parent / table["project"])
    if not table.get("adjoining", True):
        joint = without_structures(joint)
    return Case(
        name=path.stem,
        joint=joint,
        preload=table.get("preload", 0.0),
        support=optional(Support, table.get("support")),
        load=LoadEntry(**table.get("load", {})),
        mesh=Mesh(**table.get("mesh", {})),
        contact=Contact(**table.get("contact", {})),
        poisson=table.get("poisson", 0.3),
    )
