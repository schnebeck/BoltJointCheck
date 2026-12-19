#!/usr/bin/env python3
# BoltJointCheck - tools/fem_reference/same_mesh.py
# Solves the kernel's own mesh and model with CalculiX and compares the results.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Fable 5.2
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Usage: same_mesh.py <project file> [output folder] [ends=<force>] [divisions=<count>]
       [segments=<count>] [kernel=keep]

The example `same_mesh` of the kernel meshes the joint, solves its models and
writes each one as CalculiX input with the kernel's result beside it. This
tool starts it, lets CalculiX solve every deck and prints the differences
node by node. For the joint, `state_differs` counts the pairs whose gap in
the CalculiX result has the wrong sign for their state in the kernel;
`beam_*` are the axial force and the larger end bending moment of each bolt
in the load step; with friction, `coulomb_stick` is the largest excess of
the shear stress over Coulomb's limit among the sticking pairs and
`coulomb_slide` the largest departure from that limit among the sliding
ones, both relative to the limit at the mean pressure. The mesh is
kept very light unless the words say otherwise: edges of a sixth of the
longest extent and sixteen corners per hole circle. No run of either solver
may take longer than half an hour; one that does is ended and named, because
the case is then set wrongly. With `kernel=keep` the decks and kernel
results already in the folder are solved again without running the kernel.
Build the example first:

    ./dev run cargo build --release --package bjc-fem --example same_mesh
"""

import math
import pathlib
import sys
import time

import external
import same_mesh_read as read

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
BINARY = ROOT / "target" / "release" / "examples" / "same_mesh"
OUTPUT = ROOT / "dist" / "fem" / "same-mesh"
RUN_LIMIT = 1800
KEEP = "kernel=keep"
LIGHT = {"divisions": "6", "segments": "16"}
GENTLE = ["nice", "-n", "19"]
TIME_LINE = "Total CalculiX Time:"


def largest(values):
    return max((abs(value) for value in values), default=0.0)


def gap(moves, pair):
    return moves[pair.upper][1] - moves[pair.lower][1]


def clamp(moves, pairs, closed):
    return sum(-pair.stiffness * gap(moves, pair) for pair in pairs if closed(pair))


def beam_forces(beam, moves):
    """End forces of a bolt from the motions of its ends, less the held ones."""
    motions = [moves[node][axis - 1] for node, axis in beam.places]
    found = []
    for row in range(12):
        total = sum(beam.matrix[12 * row + column] * motions[column] for column in range(12))
        found.append(total - beam.held[row])
    return found


def bending(values):
    """The larger bending moment of the two ends; the bolt axis is y."""
    return max(math.hypot(values[3], values[5]), math.hypot(values[9], values[11]))


def coulomb(moves, pairs):
    """Worst excess of the shear stress over Coulomb's limit among the
    sticking pairs and worst departure from that limit among the sliding
    ones, both relative to the limit at the mean pressure of the closed
    pairs, so that pairs with hardly any pressure do not dominate."""
    found = []
    for pair in pairs:
        if not pair.closed or not pair.plane:
            continue
        area, per_area, constant_x, constant_z, friction, slips = pair.plane
        if friction <= 0.0:
            continue
        pressure = max(-gap(moves, pair) * pair.stiffness / area, 0.0)
        shear = [
            per_area * (moves[pair.upper][axis] - moves[pair.lower][axis]) + constant
            for axis, constant in ((0, constant_x), (2, constant_z))
        ]
        found.append((math.hypot(*shear) - friction * pressure, friction * pressure, slips))
    if not found:
        return 0.0, 0.0
    scale = sum(limit for _, limit, _ in found) / len(found)
    stick = max((excess for excess, _, slips in found if not slips), default=0.0)
    slide = max((abs(excess) for excess, _, slips in found if slips), default=0.0)
    return max(stick, 0.0) / scale, slide / scale


def compare(kernel, other):
    """Differences of one model as a dictionary of numbers."""
    row = {"nodes": len(kernel.moves)}
    scale = largest(value for move in kernel.moves.values() for value in move)
    worst = 0.0
    for node, move in kernel.moves.items():
        found = other.moves.get(node)
        if found is None:
            raise KeyError(f"node {node} is missing in the CalculiX result")
        worst = max(worst, largest(a - b for a, b in zip(move, found)))
    row.update(move_largest=scale, move_difference=worst, move_relative=worst / scale)
    if kernel.reactions:
        size = largest(kernel.reactions.values())
        apart = largest(
            value - other.reactions.get(place, 0.0) for place, value in kernel.reactions.items()
        )
        row.update(reaction_largest=size, reaction_difference=apart, reaction_relative=apart / size)
    if kernel.pairs:
        closed_there = [gap(other.moves, pair) < 0.0 for pair in kernel.pairs]
        row["clamp_other"] = clamp(other.moves, kernel.pairs, lambda pair: pair.closed)
        row["clamp_kernel"] = clamp(kernel.moves, kernel.pairs, lambda pair: pair.closed)
        row["pairs"] = len(kernel.pairs)
        row["closed_kernel"] = sum(pair.closed for pair in kernel.pairs)
        row["state_differs"] = sum(
            pair.closed != there for pair, there in zip(kernel.pairs, closed_there)
        )
        if any(pair.plane and pair.plane[4] > 0.0 for pair in kernel.pairs):
            for side, moves in (("kernel", kernel.moves), ("other", other.moves)):
                stick, slide = coulomb(moves, kernel.pairs)
                row[f"coulomb_stick_{side}"] = stick
                row[f"coulomb_slide_{side}"] = slide
    for name, beam in kernel.beams.items():
        own = beam_forces(beam, other.moves)
        for side, values in (("kernel", beam.ends), ("other", own)):
            row[f"beam_{name}_axial_{side}"] = values[7]
            row[f"beam_{name}_bending_{side}"] = bending(values)
    for bolt in kernel.bolts:
        stretch = other.moves[bolt.head][1] - other.moves[bolt.foot][1]
        force = bolt.preload + bolt.stiffness * (stretch - bolt.start)
        row[f"bolt_{bolt.name}_kernel"] = bolt.force
        row[f"bolt_{bolt.name}_other"] = force
    return row


def solve_deck(deck):
    """Runs CalculiX on the deck; the result is its time or None.

    CalculiX runs on one thread: its equation solver gives results that
    change from run to run in the fourth digit when it factorises with
    several threads.
    """
    job = deck.with_suffix("")
    arguments = GENTLE + external.command("ccx", threads=1) + ["-i", str(job)]
    log = deck.with_suffix(".log")
    start = time.monotonic()
    code = external.run(f"ccx {deck.stem}", arguments, RUN_LIMIT, log, deck.parent)
    if code == external.TIMED_OUT:
        print(f"  CalculiX needs more than {RUN_LIMIT} s for {deck.name}: the case is set wrongly")
        return None
    if code != 0 or not deck.with_suffix(".dat").exists():
        print(f"  CalculiX gave no result for {deck.name} (code {code}): {external.last_line(log)}")
        return None
    elapsed = time.monotonic() - start
    for line in read.lines_of(log):
        if line.startswith(TIME_LINE):
            elapsed = float(line[len(TIME_LINE):])
    return elapsed


def run_kernel(project, folder, words):
    """Writes the decks and the kernel's results anew; the result is the exit code."""
    for old in folder.glob("*.inp"):
        old.unlink()
    given = {word.split("=")[0] for word in words}
    words = words + [f"{key}={value}" for key, value in LIGHT.items() if key not in given]
    command = GENTLE + [str(BINARY), str(project), str(folder)] + words
    code = external.run("kernel", command, RUN_LIMIT, folder / "kernel.log", folder)
    if code == external.TIMED_OUT:
        print(f"the kernel needs more than {RUN_LIMIT} s: the case is set wrongly")
        return 1
    print((folder / "kernel.log").read_text(encoding="utf-8").strip())
    return code


def main(arguments):
    words = [word for word in arguments if "=" in word]
    plain = [word for word in arguments if "=" not in word]
    if not plain:
        print(__doc__)
        return 2
    project = pathlib.Path(plain[0]).resolve()
    folder = pathlib.Path(plain[1]).resolve() if len(plain) > 1 else OUTPUT / project.stem
    if not BINARY.exists():
        print(f"no {BINARY}; build it as the usage says")
        return 2
    folder.mkdir(parents=True, exist_ok=True)
    if KEEP in words:
        words.remove(KEEP)
    elif run_kernel(project, folder, words) != 0:
        return 1
    rows = []
    for deck in sorted(folder.glob("*.inp")):
        kernel = read.read_record(deck.with_suffix(".kernel"))
        seconds = solve_deck(deck)
        if seconds is None:
            continue
        row = compare(kernel, read.read_dat(deck.with_suffix(".dat")))
        row.update(model=deck.stem, seconds_kernel=kernel.seconds, seconds_other=seconds)
        rows.append(row)
        print(f"{deck.stem}:")
        for key, value in row.items():
            if key != "model":
                shown = f"{value:.6e}" if isinstance(value, float) else str(value)
                print(f"    {key:22s} {shown}")
    keys = ["model"] + sorted({key for row in rows for key in row if key != "model"})
    with open(folder / "comparison.csv", "w", encoding="utf-8") as table:
        table.write(",".join(keys) + "\n")
        for row in rows:
            table.write(",".join(str(row.get(key, "")) for key in keys) + "\n")
    return 0 if rows else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
