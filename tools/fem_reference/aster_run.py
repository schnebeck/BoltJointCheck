# BoltJointCheck - tools/fem_reference/aster_run.py
# Solves a CalculiX reference job once more with Code_Aster and compares.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Opus 5.5
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Usage: aster_run.py <job folder> <output folder> <contact kind>

Reads job.inp of a solved reference job, writes the same model for
Code_Aster, solves it in the container image of Code_Aster and writes
aster.csv with the bolt values. Beside bolts.csv of the job it prints the
bolt force and the bending moments M_SA of the working load in the low, mid
and high section of every bolt, as both programs give them. The kinds of
contact are those of `aster_contact`.
"""

import csv
import math
import os
import pathlib
import subprocess
import sys

import aster_comm
import aster_contact
import aster_mesh
import inp_read

IMAGE = "simvia/code_aster:stable"
# The image sets up the environment of Code_Aster in a script of its own.
RUN = "source /opt/activate.sh && run_aster /w/job.export"
THREADS = 8
LIMIT = 7200
SECTIONS = ("L", "M", "H")
NAMES = {"L": "low", "M": "mid", "H": "high"}
EXPORT = """P time_limit {limit}
P memory_limit 32000
P ncpus {threads}
P mpi_nbcpu 1
F comm /w/job.comm D 1
F mail /w/job.mail D 20
F mess /w/job.mess R 6
F libr /w/tables.txt R {unit}
"""


def tables(path):
    """Rows of every printed table as dictionaries of text."""
    rows = []
    head = None
    with open(path, "r", encoding="utf-8", errors="replace") as source:
        for line in source:
            text = line.strip()
            if not text or text.startswith("#"):
                head = None if not text else head
                continue
            cells = [cell.strip() for cell in text.split(",")]
            if "INTITULE" in cells:
                head = cells
                continue
            if head and len(cells) == len(head):
                rows.append(dict(zip(head, cells)))
    return rows


def at_time(rows, name, time):
    found = [row for row in rows if row["INTITULE"] == name and abs(float(row["INST"]) - time) < 1e-6]
    if not found:
        raise KeyError(f"no row of {name} at time {time}")
    return found[-1]


def bolt_values(rows, count):
    """Per bolt: normal force of both steps and bending of the working load."""
    values = []
    for bolt in range(count):
        entry = {}
        for part in SECTIONS:
            first = at_time(rows, f"SEC{bolt}{part}", 1.0)
            last = at_time(rows, f"SEC{bolt}{part}", 2.0)
            moment = [float(last[f"MOMENT_{a}"]) - float(first[f"MOMENT_{a}"]) for a in "XZ"]
            entry[f"tightened_{part}"] = abs(float(first["RESULT_Y"]))
            entry[f"normal_{part}"] = abs(float(last["RESULT_Y"]))
            entry[f"bending_added_{part}"] = math.hypot(*moment)
        values.append(entry)
    return values


def solve(job, output, kind):
    output.mkdir(parents=True, exist_ok=True)
    deck = inp_read.read(job / "job.inp")
    found = aster_mesh.sections(deck)
    points = aster_mesh.write(deck, found, output / "job.mail")
    aster_comm.write(deck, found, points, kind, output / "job.comm")
    (output / "job.export").write_text(EXPORT.format(limit=LIMIT, threads=THREADS, unit=aster_comm.SECTIONS_UNIT))
    (output / "tables.txt").unlink(missing_ok=True)
    command = [
        "timeout", "-k", "10", str(LIMIT + 300), "docker", "run", "--rm", "--init",
        f"--user={os.getuid()}:{os.getgid()}", "--env=HOME=/tmp", f"--env=OMP_NUM_THREADS={THREADS}",
        f"--volume={output.resolve()}:/w", "--workdir=/w", IMAGE, "bash", "-c", RUN,
    ]
    print(f"  Code_Aster solves {job / 'job.inp'} with contact {kind}", flush=True)
    with open(output / "run.log", "w", encoding="utf-8") as log:
        done = subprocess.run(command, stdout=log, stderr=subprocess.STDOUT, check=False)
    if done.returncode != 0 or not (output / "tables.txt").exists():
        raise RuntimeError(f"Code_Aster ended with code {done.returncode}, see {output / 'job.mess'}")
    return bolt_values(tables(output / "tables.txt"), len(found) // len(SECTIONS))


def compare(job, values, output):
    with open(job / "bolts.csv", "r", encoding="utf-8") as source:
        reference = list(csv.DictReader(source))
    keys = [f"{kind}_{part}" for part in SECTIONS for kind in ("normal", "bending_added")]
    with open(output / "aster.csv", "w", encoding="utf-8", newline="") as target:
        writer = csv.writer(target)
        writer.writerow(["bolt"] + keys + ["tightened_M"])
        for row, entry in zip(reference, values):
            writer.writerow([row["bolt"]] + [entry[key] for key in keys] + [entry["tightened_M"]])
    print(f"{'bolt':<6}{'N mid':>18}" + "".join(f"{'M_SA ' + NAMES[p]:>18}" for p in SECTIONS))
    print(f"{'':<6}" + f"{'CalculiX / Aster':>18}" * 4)
    for row, entry in zip(reference, values):
        cells = [f"{float(row['normal_mid']):8.1f} {entry['normal_M']:8.1f} "]
        for part in SECTIONS:
            name = NAMES[part]
            cells.append(f"{float(row['bending_added_' + name]):8.1f} {entry['bending_added_' + part]:8.1f} ")
        print(f"{row['bolt']:<6}" + "".join(f"{cell:>18}" for cell in cells))


def main():
    arguments = sys.argv[1:]
    if len(arguments) < 2:
        print(__doc__)
        return 2
    kind = arguments[2] if len(arguments) > 2 else "penalty"
    if kind not in aster_contact.KINDS:
        print(__doc__)
        return 2
    job = pathlib.Path(arguments[0])
    output = pathlib.Path(arguments[1])
    values = solve(job, output, kind)
    compare(job, values, output)
    return 0


if __name__ == "__main__":
    sys.exit(main())
