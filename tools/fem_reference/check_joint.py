#!/usr/bin/env python3
# BoltJointCheck - tools/fem_reference/check_joint.py
# Check of preload and load factor on a concentric through-bolt joint.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Fable 5.2
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Usage: check_joint.py [output folder]

One bolt clamps two sleeves that are narrower than its head, and the working
load pulls at head and nut: the load introduction under the head, n = 1.
The sections must show the applied preload. The share of the working load
that reaches the bolt is set against the load factor of the program for the
same joint, Phi_K = delta_P / (delta_S + delta_P). The model is not adjusted
to the program: the deviation is the result.

The values of the program stand in cases/sleeve-joint-reference.toml. They
are the output of its example `resilience` for cases/sleeve-joint.bjc.
"""

import math
import pathlib
import sys
import tomllib

import case as cases
import compare
import results
import run

HERE = pathlib.Path(__file__).resolve().parent
CASE = HERE / "cases" / "sleeve-joint.toml"
REFERENCE = HERE / "cases" / "sleeve-joint-reference.toml"
PRELOAD_TOLERANCE_PERCENT = 1.0


def program_values():
    """Resiliences and load factor of the program for the check joint."""
    with open(REFERENCE, "rb") as source:
        return tomllib.load(source)


def main():
    output = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else run.OUTPUT
    case = cases.read_case(CASE)
    found = run.run(CASE, output)
    if found is None:
        return 1
    bolt = found[0]
    fastener = case.joint.bolts[0].fastener
    program = program_values()
    steps = results.read_steps(output / case.name / "job.dat")
    shortening = steps[0][("displacements", "NPRE")][0][1]
    load = case.load.axial
    cylinder = program["clamp_length"] / (fastener.modulus * math.pi / 4.0 * fastener.diameter**2)
    plain = program["parts"] / (cylinder + program["parts"])
    print(compare.head())
    for name, normal in bolt.tightened.items():
        print(compare.line(f"preload in the section {name}", case.preload, normal, "N"))
    total = program["bolt"] + program["parts"]
    share = bolt.added / load
    print(compare.line("delta_S + delta_P", total, shortening / case.preload, "mm/N"))
    print(compare.line("F_SA / F_A against Phi_K of the program", program["load_factor"], share))
    print(compare.line("F_SA / F_A against a bolt of plain shank", plain, share))
    worst = max(abs(compare.deviation(case.preload, normal)) for normal in bolt.tightened.values())
    passed = worst < PRELOAD_TOLERANCE_PERCENT
    print("preload read-out passed" if passed else "preload read-out failed")
    return 0 if passed else 1


if __name__ == "__main__":
    sys.exit(main())
