#!/usr/bin/env python3
# BoltJointCheck - tools/fem_reference/run.py
# Reference calculation of one case with gmsh and CalculiX.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Fable 5.2
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Usage: run.py <case file> [output folder] [--limit <seconds>]

Builds the solid model of the case, solves it and prints the forces of every
bolt. The table is written beside the job as bolts.csv. When CalculiX gives
up because the contact does not converge, the case is solved once more with
bonded heads, and the output says so. A job that reaches the time limit of
CalculiX, 25 minutes unless --limit names another one, ends without a result.
"""

import dataclasses
import pathlib
import sys

import case as cases
import pipeline
import results

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
OUTPUT = ROOT / "dist" / "fem"
LIMIT_FLAG = "--limit"


def solve_with_fallback(case, folder, limit):
    """Solved job and the case it was solved with."""
    solved = pipeline.solve(case, folder, limit)
    if solved.converged or case.contact.head == "tie" or not case.joint.bolts:
        return solved, case
    if solved.reason == pipeline.TIME_LIMIT:
        return solved, case
    print(f"  no result with sliding heads: {solved.reason}", flush=True)
    print("  solving with bonded heads", flush=True)
    bonded = dataclasses.replace(case, contact=dataclasses.replace(case.contact, head="tie"))
    return pipeline.solve(bonded, folder, limit), bonded


def run(case_path, output, limit=pipeline.CCX_SECONDS):
    case = cases.read_case(case_path)
    folder = pathlib.Path(output) / case.name
    (folder / "bolts.csv").unlink(missing_ok=True)
    joint = case.joint
    print(f"case {case.name}: {len(joint.bodies)} bodies, {len(joint.bolts)} bolts", flush=True)
    solved, used = solve_with_fallback(case, folder, limit)
    print(f"  heads: {used.contact.head}, total time {solved.seconds:.0f} s", flush=True)
    if not solved.converged:
        print(f"  no result: {solved.reason}")
        return None
    found = results.bolt_results(solved, used)
    results.write_csv(found, folder / "bolts.csv")
    print(results.table(found))
    print(f"  written: {folder / 'bolts.csv'}")
    return found


def main():
    arguments = sys.argv[1:]
    limit = pipeline.CCX_SECONDS
    if LIMIT_FLAG in arguments:
        at = arguments.index(LIMIT_FLAG)
        limit = float(arguments[at + 1])
        del arguments[at : at + 2]
    if not arguments:
        print(__doc__)
        return 2
    output = arguments[1] if len(arguments) > 1 else OUTPUT
    return 0 if run(arguments[0], output, limit) is not None else 1


if __name__ == "__main__":
    sys.exit(main())
