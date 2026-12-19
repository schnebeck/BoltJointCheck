# BoltJointCheck - tools/fem_reference/pipeline.py
# One case from the geometry to the solved job.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Fable 5.2
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Builds, meshes and solves a case in its own folder.

Files of a case: model.geo, model.msh, job.inp, job.dat, job.frd and the
logs of gmsh and CalculiX. Both programs run in the folder of the case, so
their side files land there too. The result file job.frd opens in FreeCAD.
"""

import dataclasses
import pathlib
import time

import cut
import deck
import external
import geo
import mesh as meshing
import regions as regioning
import steps

CCX_SECONDS = 1500
TIME_LIMIT = "time limit reached"
FAILURE_MARKS = ("*ERROR", "best solution and residuals are in the frd file")


@dataclasses.dataclass
class Solved:
    folder: pathlib.Path
    mesh: meshing.Mesh
    regions: regioning.Regions
    stacks: list
    numbers: deck.Numbers
    step_names: list
    converged: bool
    reason: str
    seconds: float


def failure(code, log_path):
    """Reason why the job did not end properly, empty when it did."""
    if code == external.TIMED_OUT:
        return TIME_LIMIT
    with open(log_path, "r", encoding="utf-8", errors="replace") as source:
        log = source.read()
    for mark in FAILURE_MARKS:
        if mark in log:
            line = next(line for line in log.splitlines() if mark in line)
            return line.strip()
    if code != 0:
        return f"CalculiX ended with code {code}"
    return ""


def solve(case, folder, limit=CCX_SECONDS):
    folder = pathlib.Path(folder).resolve()
    folder.mkdir(parents=True, exist_ok=True)
    start = time.monotonic()
    stacks = geo.write(case, folder / "model.geo")
    meshing.generate(folder / "model.geo", folder / "model.msh", folder / "gmsh.log")
    mesh = meshing.read(folder / "model.msh", case.mesh.node_limit)
    print(f"  mesh: {len(mesh.nodes)} nodes, {len(mesh.elements)} elements", flush=True)
    cuts = cut.split(mesh, stacks)
    regions = regioning.build(mesh, case, stacks)
    model_lines, numbers = deck.model(mesh, case, regions, stacks, cuts)
    step_lines, step_names = steps.write(mesh, case, regions, numbers)
    with open(folder / "job.inp", "w", encoding="utf-8") as target:
        target.write("\n".join(model_lines + step_lines) + "\n")
    for stale in ("job.dat", "job.sta", "job.frd", "job.cvg"):
        (folder / stale).unlink(missing_ok=True)
    arguments = external.command("ccx") + ["-i", str(folder / "job")]
    code = external.run("ccx", arguments, limit, folder / "ccx.log", folder, folder / "job.sta")
    reason = failure(code, folder / "ccx.log")
    return Solved(
        folder=folder,
        mesh=mesh,
        regions=regions,
        stacks=stacks,
        numbers=numbers,
        step_names=step_names,
        converged=reason == "",
        reason=reason,
        seconds=time.monotonic() - start,
    )
