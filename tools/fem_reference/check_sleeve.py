#!/usr/bin/env python3
# BoltJointCheck - tools/fem_reference/check_sleeve.py
# Check of mesh, deck and result reading on a sleeve under axial compression.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Fable 5.2
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Usage: check_sleeve.py [output folder]

A sleeve stands on its lower face and carries an even pressure on the upper
one. Its shortening per force must be the resilience of a sleeve,
VDI 2230 Blatt 1:2015-11, Eq. (49): delta = 4 l / (E pi (D^2 - d^2)).
"""

import math
import pathlib
import sys

import case as cases
import compare
import faces
import pipeline
import project
import results
import run

OUTER = 30.0
BORE = 20.0
LENGTH = 40.0
MODULUS = 210000.0
FORCE = 10000.0
SIZE = 3.0
LIMIT_SECONDS = 300
TOLERANCE_PERCENT = 0.5


def sleeve_case():
    body = project.Body("sleeve", "ring", OUTER, BORE, 0.0, 0.0, LENGTH, MODULUS)
    joint = project.Joint([body], [], [], False, 0.0)
    return cases.Case(
        name="check-sleeve",
        joint=joint,
        support=cases.Support(0, "bottom", "axial"),
        load=cases.LoadEntry(kind="pressure", body=0, face="top", axial=-FORCE),
        mesh=cases.Mesh(size_min=SIZE, size_max=SIZE, node_limit=100000),
    )


def main():
    output = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else run.OUTPUT
    case = sleeve_case()
    solved = pipeline.solve(case, output / case.name, LIMIT_SECONDS)
    if not solved.converged:
        print(f"no result: {solved.reason}")
        return 1
    step = results.read_steps(solved.folder / "job.dat")[0]
    rows = step[("displacements", "NLOAD")]
    shortening = -sum(row[2] for row in rows) / len(rows)
    reaction = step[("total force", "NSUPPORT")][0][1]
    ring = math.pi / 4.0 * (OUTER**2 - BORE**2)
    expected = 4.0 * LENGTH / (MODULUS * math.pi * (OUTER**2 - BORE**2))
    obtained = shortening / FORCE
    print(compare.head())
    loaded = faces.area(solved.mesh, solved.regions.load)
    print(compare.line("area of the loaded face", ring, loaded, "mm^2"))
    print(compare.line("reaction on the lower face", FORCE, reaction, "N"))
    print(compare.line("resilience, Eq. (49)", expected, obtained, "mm/N"))
    passed = abs(compare.deviation(expected, obtained)) < TOLERANCE_PERCENT
    print("passed" if passed else "failed")
    return 0 if passed else 1


if __name__ == "__main__":
    sys.exit(main())
