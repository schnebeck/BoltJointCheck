# BoltJointCheck - tools/fem_reference/inp_read.py
# Reads the CalculiX input of a reference job into plain data.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Opus 5.5
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Reads the keywords that the reference tool writes, and nothing else.

A keyword the reader does not know ends the reading with an error, so a
translation into another solver never drops a part of the model unseen.
Reading only the mesh, its sets and materials, as for the section forces,
the reader passes over such keywords with `strict` off.
"""

import dataclasses

MAX_LINES = 5_000_000
OUTPUT_KEYWORDS = {"*NODE FILE", "*EL FILE", "*NODE PRINT", "*STATIC", "*END STEP"}


@dataclasses.dataclass
class Interaction:
    slope: float = 0.0
    friction: float = 0.0
    stick: float = 0.0


@dataclasses.dataclass
class Step:
    loads: list = dataclasses.field(default_factory=list)
    fixed: list = dataclasses.field(default_factory=list)
    printed_sections: list = dataclasses.field(default_factory=list)


@dataclasses.dataclass
class Deck:
    nodes: dict = dataclasses.field(default_factory=dict)
    elements: dict = dataclasses.field(default_factory=dict)
    elsets: dict = dataclasses.field(default_factory=dict)
    nsets: dict = dataclasses.field(default_factory=dict)
    surfaces: dict = dataclasses.field(default_factory=dict)
    materials: dict = dataclasses.field(default_factory=dict)
    solids: list = dataclasses.field(default_factory=list)
    interactions: dict = dataclasses.field(default_factory=dict)
    pairs: list = dataclasses.field(default_factory=list)
    equations: list = dataclasses.field(default_factory=list)
    springs: list = dataclasses.field(default_factory=list)
    boundaries: list = dataclasses.field(default_factory=list)
    transforms: list = dataclasses.field(default_factory=list)
    rigid: list = dataclasses.field(default_factory=list)
    steps: list = dataclasses.field(default_factory=list)


def blocks(path):
    """(keyword, parameters, data lines) of every keyword in the file."""
    keyword = None
    parameters = {}
    data = []
    with open(path, "r", encoding="utf-8") as source:
        for count, raw in enumerate(source):
            if count > MAX_LINES:
                raise ValueError(f"more than {MAX_LINES} lines in {path}")
            line = raw.strip()
            if line.startswith("**"):
                continue
            if line.startswith("*"):
                if keyword:
                    yield keyword, parameters, data
                fields = [field.strip() for field in line.split(",")]
                keyword = fields[0].upper()
                parameters = {}
                for field in fields[1:]:
                    name, _, value = field.partition("=")
                    parameters[name.strip().upper()] = value.strip()
                data = []
                continue
            if keyword:
                data.append(line)
    if keyword:
        yield keyword, parameters, data


def fields(line):
    return [field.strip() for field in line.split(",") if field.strip()]


def equation_terms(data):
    """Lists of (node, dof, coefficient), one list per equation."""
    found = []
    at = 0
    while at < len(data):
        count = int(fields(data[at])[0])
        at += 1
        values = []
        while len(values) < 3 * count:
            if at >= len(data):
                raise ValueError("an equation ends early")
            values += fields(data[at])
            at += 1
        found.append([(int(values[3 * i]), int(values[3 * i + 1]), float(values[3 * i + 2])) for i in range(count)])
    return found


def read(path, strict=True):
    deck = Deck()
    material = None
    interaction = None
    step = None
    for keyword, parameters, data in blocks(path):
        rows = [fields(line) for line in data if fields(line)]
        if keyword == "*NODE":
            members = deck.nsets.setdefault(parameters.get("NSET", "NALL"), [])
            for row in rows:
                deck.nodes[int(row[0])] = tuple(float(value) for value in row[1:4])
                members.append(int(row[0]))
        elif keyword == "*ELEMENT":
            members = deck.elsets.setdefault(parameters["ELSET"], [])
            kind = parameters["TYPE"]
            for row in rows:
                deck.elements[int(row[0])] = (kind, [int(value) for value in row[1:]])
                members.append(int(row[0]))
        elif keyword == "*NSET":
            members = deck.nsets.setdefault(parameters["NSET"], [])
            members += [int(value) for row in rows for value in row]
        elif keyword == "*SURFACE":
            if parameters.get("TYPE", "ELEMENT") != "ELEMENT":
                raise ValueError(f"surface {parameters['NAME']} is not made of element faces")
            deck.surfaces[parameters["NAME"]] = [(int(row[0]), int(row[1][1:])) for row in rows]
        elif keyword == "*MATERIAL":
            material = parameters["NAME"]
        elif keyword == "*ELASTIC":
            deck.materials[material] = (float(rows[0][0]), float(rows[0][1]))
        elif keyword == "*SOLID SECTION":
            deck.solids.append((parameters["ELSET"], parameters["MATERIAL"]))
        elif keyword == "*SURFACE INTERACTION":
            interaction = deck.interactions.setdefault(parameters["NAME"], Interaction())
        elif keyword == "*SURFACE BEHAVIOR":
            if parameters.get("PRESSURE-OVERCLOSURE") != "LINEAR":
                raise ValueError("only the linear pressure law is translated")
            interaction.slope = float(rows[0][0])
        elif keyword == "*FRICTION":
            interaction.friction = float(rows[0][0])
            interaction.stick = float(rows[0][1])
        elif keyword == "*CONTACT PAIR":
            if parameters.get("TYPE") != "SURFACE TO SURFACE":
                raise ValueError("only face-to-face contact is translated")
            for row in rows:
                deck.pairs.append((parameters["INTERACTION"], row[0], row[1]))
        elif keyword == "*EQUATION":
            deck.equations += equation_terms(data)
        elif keyword == "*SPRING":
            deck.springs.append((parameters["ELSET"], float(rows[-1][0])))
        elif keyword == "*TRANSFORM":
            deck.transforms.append((parameters["NSET"], parameters.get("TYPE", "R"), [float(v) for v in rows[0]]))
        elif keyword == "*RIGID BODY":
            deck.rigid.append((parameters["NSET"], int(parameters["REF NODE"]), int(parameters["ROT NODE"])))
        elif keyword == "*STEP":
            step = Step()
            deck.steps.append(step)
        elif keyword == "*BOUNDARY" and step is None:
            deck.boundaries += [(row[0], int(row[1]), int(row[2] if len(row) > 2 else row[1])) for row in rows]
        elif keyword == "*BOUNDARY" and "FIXED" in parameters:
            step.fixed += [(int(row[0]), int(row[1])) for row in rows]
        elif keyword == "*CLOAD":
            step.loads += [(int(row[0]), int(row[1]), float(row[2])) for row in rows]
        elif keyword == "*SECTION PRINT":
            step.printed_sections.append(parameters["SURFACE"])
        elif strict and keyword not in OUTPUT_KEYWORDS:
            raise ValueError(f"keyword {keyword} is not translated")
    return deck
