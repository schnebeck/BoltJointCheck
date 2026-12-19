# BoltJointCheck - tools/fem_reference/results.py
# Reading of the printed results and the table of bolt forces.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Fable 5.2
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Reads job.dat and derives the forces of every bolt.

The bolt force is the force on the node that carries the shortening of the
shank. Some versions of CalculiX print no reaction on that node, which has
no element of its own; the bolt force is then the normal force of the mid
section, which lies in the plane of the shortening. The sections give the
normal force, the shear force and the bending moment about their centre;
the bending moment of the working load alone is the difference of the
moment vectors of the two steps. Where the job wrote its displacements,
the section values are those of the free body (see `exact`); the printed
section sums of CalculiX are not in equilibrium with the solution.
"""

import csv
import dataclasses
import math
import re

import exact
import inp_read

HEAD = re.compile(r"^\s*(displacements|forces|total force|statistics)\b.* set (\S+) and time\s+(\S+)")
STEP = re.compile(r"^\s*S T E P\s+(\d+)")
SECTIONS = ("low", "mid", "high")
MAX_LINES = 20_000_000
# Share of the preload below which a printed node force counts as missing.
MISSING_SHARE = 1.0e-6


@dataclasses.dataclass
class Section:
    centre_moment: tuple
    area: float
    normal: float
    shear: float
    bending: float


@dataclasses.dataclass
class BoltResult:
    name: str
    x: float
    z: float
    preload: float
    loaded: float
    # Section name -> values of the last step.
    sections: dict
    # Section name -> normal force after the first step.
    tightened: dict
    # Section name -> bending moment of the working load alone.
    added_bending: dict

    @property
    def added(self):
        return self.loaded - self.preload


def numbers(line):
    try:
        return [float(field) for field in line.split()]
    except ValueError:
        return None


def read_steps(path):
    """One dictionary per step: (kind, set name) -> rows of numbers.

    Every increment prints its blocks again, so the last one of a step stays.
    Without step headers, as some versions of CalculiX print, the total time
    tells the step: every step of the job lasts one unit of time.
    """
    steps = []
    rows = None
    marked = False
    with open(path, "r", encoding="utf-8", errors="replace") as source:
        for count, line in enumerate(source):
            if count > MAX_LINES:
                raise ValueError(f"more than {MAX_LINES} lines in {path}")
            if STEP.match(line):
                marked = True
                steps.append({})
                rows = None
                continue
            head = HEAD.match(line)
            if head and not marked:
                step = math.ceil(float(head.group(3)) - 1e-6)
                while len(steps) < step:
                    steps.append({})
            if head and steps:
                rows = []
                steps[-1][(head.group(1), head.group(2))] = rows
                continue
            values = numbers(line)
            if values and rows is not None:
                rows.append(values)
    return steps


def section(rows):
    summary = rows[3]
    return Section(tuple(rows[2]), summary[0], summary[1], summary[2], summary[4])


def node_force(step, node):
    for row in step[("forces", "NPRE")]:
        if int(row[0]) == node:
            return row[1]
    raise KeyError(f"no force of node {node}")


def equilibrium(folder):
    """Free-body section values of the job, if it wrote its displacements."""
    frd = folder / "job.frd"
    if not frd.exists():
        return None
    return exact.section_values(inp_read.read(folder / "job.inp", strict=False), frd)


def rebuilt(values, area):
    """Sections of the first and the last step from free-body forces and
    moments, the normal force positive in the tension of the preload."""
    (first_force, first_moment), (last_force, last_moment) = values[0], values[-1]
    sign = 1.0 if first_force[1] >= 0.0 else -1.0

    def made(force, moment):
        return Section(tuple(moment), area, sign * force[1], math.hypot(force[0], force[2]), math.hypot(moment[0], moment[2]))

    return made(first_force, first_moment), made(last_force, last_moment)


def bolt_results(solved, case):
    """Values of every bolt; the first step is the preload, the last the load."""
    steps = read_steps(solved.folder / "job.dat")
    if len(steps) < len(solved.step_names):
        raise ValueError("the result file holds fewer steps than the job")
    first = steps[0]
    last = steps[len(solved.step_names) - 1]
    free = equilibrium(solved.folder)
    results = []
    for index, (bolt, node) in enumerate(zip(case.joint.bolts, solved.numbers.preload)):
        preload = node_force(first, node)
        loaded = node_force(last, node)
        sections = {}
        tightened = {}
        added = {}
        for name in SECTIONS:
            key = ("statistics", f"SEC{index}{name[0].upper()}")
            sections[name] = section(last[key])
            start = section(first[key])
            if free is not None:
                start, sections[name] = rebuilt(free[key[1]], start.area)
            tightened[name] = start.normal
            before = start.centre_moment
            after = sections[name].centre_moment
            added[name] = math.hypot(after[0] - before[0], after[2] - before[2])
        if abs(preload) < MISSING_SHARE * case.preload:
            preload = tightened["mid"]
            loaded = sections["mid"].normal
        results.append(
            BoltResult(
                name=bolt.name,
                x=bolt.x,
                z=bolt.z,
                preload=preload,
                loaded=loaded,
                sections=sections,
                tightened=tightened,
                added_bending=added,
            )
        )
    return results


def table(results):
    """Text table with forces in N and moments in N mm."""
    lines = [
        f"{'bolt':<8}{'F_V':>10}{'F_S':>10}{'F_SA':>10}{'N mid':>10}"
        f"{'M_SA low':>10}{'M_SA mid':>10}{'M_SA high':>10}{'Q mid':>9}"
    ]
    for result in results:
        added = result.added_bending
        mid = result.sections["mid"]
        lines.append(
            f"{result.name:<8}{result.preload:>10.1f}{result.loaded:>10.1f}{result.added:>10.1f}"
            f"{mid.normal:>10.1f}{added['low']:>10.1f}{added['mid']:>10.1f}{added['high']:>10.1f}"
            f"{mid.shear:>9.1f}"
        )
    return "\n".join(lines)


def write_csv(results, path):
    with open(path, "w", encoding="utf-8", newline="") as target:
        writer = csv.writer(target)
        head = ["bolt", "x", "z", "preload", "force_loaded", "force_added"]
        for name in SECTIONS:
            head += [f"normal_{name}", f"shear_{name}", f"bending_{name}", f"bending_added_{name}"]
        writer.writerow(head)
        for result in results:
            row = [result.name, result.x, result.z, result.preload, result.loaded, result.added]
            for name in SECTIONS:
                found = result.sections[name]
                row += [found.normal, found.shear, found.bending, result.added_bending[name]]
            writer.writerow(row)
