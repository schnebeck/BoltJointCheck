# BoltJointCheck - tools/fem_reference/mesh.py
# Meshing with gmsh and reading of the mesh.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Fable 5.2
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Runs gmsh on the script and reads the quadratic tetrahedra.

The mesh file is the text format 2.2. The nodes of a tetrahedron are kept in
the order of CalculiX: gmsh lists the mid nodes of the edges 3-4 and 2-4 the
other way round.
"""

import dataclasses

import external

GMSH_SECONDS = 600
TETRAHEDRON_10 = 11
NODES_PER_ELEMENT = 10
MAX_LINES = 20_000_000
DISTORTION_MARK = "jac. < 0"


@dataclasses.dataclass
class Mesh:
    # Node number -> (x, y, z).
    nodes: dict
    # Element number -> ten node numbers in the order of CalculiX.
    elements: dict
    # Group name -> element numbers, in the order of the file.
    groups: dict


class MeshError(Exception):
    pass


def generate(script_path, mesh_path, log_path):
    arguments = external.command("gmsh") + ["-3", str(script_path), "-o", str(mesh_path)]
    code = external.run("gmsh", arguments, GMSH_SECONDS, log_path, mesh_path.parent)
    if code != 0:
        raise MeshError(f"gmsh ended with code {code}, see {log_path}")
    for line in distortion_lines(log_path):
        print(f"  gmsh: {line}", flush=True)


def distortion_lines(log_path):
    """Lines of the log that count curved elements turned inside out."""
    with open(log_path, "r", encoding="utf-8", errors="replace") as source:
        lines = source.read().splitlines()
    return [line.strip() for line in lines if DISTORTION_MARK in line and "(0 elements" not in line]


def sections(path):
    """Yields the name and the lines of every section of the file."""
    name = None
    lines = []
    with open(path, "r", encoding="utf-8") as source:
        for count, line in enumerate(source):
            if count > MAX_LINES:
                raise MeshError(f"more than {MAX_LINES} lines in {path}")
            line = line.strip()
            if line.startswith("$End"):
                yield name, lines
                name = None
            elif line.startswith("$"):
                name = line[1:]
                lines = []
            elif name:
                lines.append(line)


def group_names(lines):
    names = {}
    for line in lines[1:]:
        _, tag, name = line.split(maxsplit=2)
        names[int(tag)] = name.strip('"')
    return names


def read(path, node_limit):
    names = {}
    points = {}
    elements = {}
    groups = {}
    for name, lines in sections(path):
        if name == "PhysicalNames":
            names = group_names(lines)
        elif name == "Nodes":
            for line in lines[1:]:
                number, x, y, z = line.split()
                points[int(number)] = (float(x), float(y), float(z))
        elif name == "Elements":
            for line in lines[1:]:
                fields = [int(field) for field in line.split()]
                if fields[1] != TETRAHEDRON_10:
                    continue
                nodes = fields[-NODES_PER_ELEMENT:]
                nodes[8], nodes[9] = nodes[9], nodes[8]
                number = len(elements) + 1
                elements[number] = tuple(nodes)
                groups.setdefault(names[fields[3]], []).append(number)
    used = {node for nodes in elements.values() for node in nodes}
    if len(used) > node_limit:
        raise MeshError(f"{len(used)} nodes are more than the limit of {node_limit}")
    if not elements:
        raise MeshError(f"no tetrahedra in {path}")
    nodes = {number: points[number] for number in sorted(used)}
    return Mesh(nodes, elements, groups)
