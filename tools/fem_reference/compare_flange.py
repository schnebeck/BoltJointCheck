#!/usr/bin/env python3
# BoltJointCheck - tools/fem_reference/compare_flange.py
# Flange cases against the values of rigid body mechanics.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Fable 5.2
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Usage: compare_flange.py [--solve] [output folder]

Prints for every flange case the additional bolt force and bending moment per
bolt beside the reference values. Without --solve the tables of solved cases
are read from the output folder; with it every case is solved first, one
after the other. The values of all solved cases are written together as
flange-summary.csv into the output folder.
"""

import csv
import pathlib
import sys
import tomllib

import run
import results

HERE = pathlib.Path(__file__).resolve().parent
CASES = (
    "flange-ring-coarse",
    "flange-ring-fine",
    "flange-tube-coarse",
    "flange-tube-fine",
)
REFERENCE = HERE / "cases" / "flange-reference.toml"
SUMMARY = "flange-summary.csv"
SUMMARY_HEAD = (
    "variant",
    "mesh",
    "bolt",
    "preload",
    "force_loaded",
    "force_added",
    "bending_added_low",
    "bending_added_mid",
    "bending_added_high",
    "bending_added_largest",
)


def read_table(path):
    """Rows of a bolt table by bolt name."""
    with open(path, "r", encoding="utf-8", newline="") as source:
        return {row["bolt"]: row for row in csv.DictReader(source)}


def case_lines(name, rows, reference):
    rigid = reference["rigid_body"]
    lines = [
        f"case {name}: forces in N, moments in N mm",
        f"{'bolt':<6}{'F_SA':>9}{'F_A rigid':>11}{'Phi F_A':>9}"
        f"{'M_SA low':>10}{'mid':>8}{'high':>8}",
    ]
    for index, bolt in enumerate(reference["bolts"]):
        row = rows[bolt]
        axial = rigid["axial"][index]
        bending = [float(row[f"bending_added_{section}"]) for section in results.SECTIONS]
        lines.append(
            f"{bolt:<6}{float(row['force_added']):>9.1f}"
            f"{axial:>11.0f}{rigid['load_factor'] * max(axial, 0.0):>9.0f}"
            f"{bending[0]:>10.1f}{bending[1]:>8.1f}{bending[2]:>8.1f}"
        )
    return lines


def summary_rows(name, rows, reference):
    """Rows of one case; its name reads flange-<variant>-<mesh>."""
    _, variant, mesh = name.split("-")
    for bolt in reference["bolts"]:
        row = rows[bolt]
        bending = [float(row[f"bending_added_{section}"]) for section in results.SECTIONS]
        forces = [float(row[key]) for key in ("preload", "force_loaded", "force_added")]
        yield [variant, mesh, bolt] + forces + bending + [max(bending)]


def write_summary(path, rows):
    with open(path, "w", encoding="utf-8", newline="") as target:
        writer = csv.writer(target)
        writer.writerow(SUMMARY_HEAD)
        writer.writerows(rows)


def main():
    arguments = [argument for argument in sys.argv[1:] if argument != "--solve"]
    solve = "--solve" in sys.argv[1:]
    output = pathlib.Path(arguments[0]) if arguments else run.OUTPUT
    with open(REFERENCE, "rb") as source:
        reference = tomllib.load(source)
    missing = 0
    summary = []
    for name in CASES:
        if solve:
            run.run(HERE / "cases" / f"{name}.toml", output)
        table = output / name / "bolts.csv"
        if not table.exists():
            print(f"case {name}: no table {table}")
            missing += 1
            continue
        rows = read_table(table)
        summary += summary_rows(name, rows, reference)
        print("\n".join(case_lines(name, rows, reference)))
        print()
    write_summary(output / SUMMARY, summary)
    print(f"written: {output / SUMMARY}")
    return 1 if missing else 0


if __name__ == "__main__":
    sys.exit(main())
