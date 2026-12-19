# BoltJointCheck - tools/fem_reference/aster_comm.py
# Writes the Code_Aster command file of a CalculiX reference job.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Opus 5.5
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Command file of the job: the same model, with the contact of one of the
kinds of `aster_contact`.

The first step pulls every pre-tension node with the preload. The second
step holds the shortening reached there, read from the first result, and
applies the working load. The force of a section is the resultant of the
internal forces of the bolt elements on one side at the section nodes.
"""

import math

import aster_contact
import aster_mesh
from aster_text import names, number

AXES = ("DX", "DY", "DZ")
TURNS = ("MX", "MY", "MZ")
FORCES = ("FX", "FY", "FZ")
TINY = 1e-12
SECTIONS_UNIT = 38


def local_axes(transform, point):
    """Radial, tangential and axial direction of a cylindrical system."""
    kind, values = transform
    if kind != "C":
        raise ValueError(f"transformation of type {kind} is not translated")
    a, b = values[:3], values[3:]
    axis = [b[i] - a[i] for i in range(3)]
    length = math.sqrt(sum(v * v for v in axis))
    axis = [v / length for v in axis]
    offset = [point[i] - a[i] for i in range(3)]
    along = sum(offset[i] * axis[i] for i in range(3))
    radial = [offset[i] - along * axis[i] for i in range(3)]
    size = math.sqrt(sum(v * v for v in radial))
    if size < TINY:
        raise ValueError(f"node at {point} lies on the axis of its cylindrical system")
    radial = [v / size for v in radial]
    tangential = [axis[1] * radial[2] - axis[2] * radial[1], axis[2] * radial[0] - axis[0] * radial[2], axis[0] * radial[1] - axis[1] * radial[0]]
    return radial, tangential, axis


def relation(terms):
    """LIAISON_DDL entry of the terms (node, axis index, coefficient)."""
    used = [term for term in terms if abs(term[2]) > TINY]
    groups = names(f"G{node}" for node, _, _ in used)
    axes = names(AXES[axis] for _, axis, _ in used)
    factors = "(" + "".join(f"{number(c)}, " for _, _, c in used) + ")"
    return f"    _F(GROUP_NO={groups}, DDL={axes}, COEF_MULT={factors}, COEF_IMPO=0.0),"


def supports(deck):
    """DDL_IMPO and LIAISON_DDL lines of the supports of the model."""
    transforms = {nset: (kind, values) for nset, kind, values in deck.transforms}
    fixed = []
    tied = []
    for nset, first, last in deck.boundaries:
        dofs = range(first - 1, last)
        if nset not in transforms:
            settings = ", ".join(f"{AXES[dof]}=0.0" for dof in dofs)
            fixed.append(f"    _F(GROUP_NO='{nset}', {settings}),")
            continue
        for node in deck.nsets[nset]:
            directions = local_axes(transforms[nset], deck.nodes[node])
            for dof in dofs:
                tied.append(relation([(node, axis, directions[dof][axis]) for axis in range(3)]))
    return fixed, tied


def point_load(deck, loads):
    """FORCE_NODALE lines; a load on a rotation node turns its reference node."""
    rotations = {rot: ref for _, ref, rot in deck.rigid}
    lines = []
    for node, dof, value in loads:
        if abs(value) < TINY:
            continue
        if node in rotations:
            lines.append(f"    _F(GROUP_NO='G{rotations[node]}', {TURNS[dof - 1]}={number(value)}),")
        else:
            lines.append(f"    _F(GROUP_NO='G{node}', {FORCES[dof - 1]}={number(value)}),")
    return lines


def write(deck, found, points, kind, path):
    first, second = deck.steps
    solids = [name for name, _ in deck.solids]
    faces = sorted({surface for _, slave, master in deck.pairs for surface in (slave, master)})
    pretension = sorted({node for node, _, _ in first.loads})
    discrete = [f"P{node}" for node in points if node in pretension]
    turning = [f"P{ref}" for _, ref, _ in deck.rigid]
    fixed, tied = supports(deck)
    steady = ["STEADY"] if aster_mesh.steadied(deck) else []
    tied += [relation([(node, dof - 1, c) for node, dof, c in terms]) for terms in deck.equations]
    lines = [
        "DEBUT(LANG='EN')",
        "mesh = LIRE_MAILLAGE(FORMAT='ASTER', UNITE=20)",
        f"mesh = MODI_MAILLAGE(reuse=mesh, MAILLAGE=mesh, ORIE_PEAU=_F(GROUP_MA_PEAU={names(faces)}))",
        "model = AFFE_MODELE(MAILLAGE=mesh, AFFE=(",
        f"    _F(GROUP_MA={names(solids + faces)}, PHENOMENE='MECANIQUE', MODELISATION='3D'),",
        f"    _F(GROUP_MA={names([s for s, _ in deck.springs] + discrete + steady)}, PHENOMENE='MECANIQUE', MODELISATION='DIS_T'),",
        f"    _F(GROUP_MA={names(turning)}, PHENOMENE='MECANIQUE', MODELISATION='DIS_TR'),",
        "))",
        "cara = AFFE_CARA_ELEM(MODELE=model, DISCRET=(",
    ]
    lines += [f"    _F(GROUP_MA='{s}', CARA='K_T_D_L', VALE=({number(k)}, 0.0, 0.0), REPERE='LOCAL')," for s, k in deck.springs]
    lines += [f"    _F(GROUP_MA={names(discrete)}, CARA='K_T_D_N', VALE=(0.0, 0.0, 0.0)),"]
    soft = deck.springs[0][1] if deck.springs else 1.0
    lines += [f"    _F(GROUP_MA='STEADY', CARA='K_T_D_N', VALE=({number(soft)}, {number(soft)}, {number(soft)}))," for _ in steady]
    lines += [f"    _F(GROUP_MA={names(turning)}, CARA='K_TR_D_N', VALE=(0.0, 0.0, 0.0, 0.0, 0.0, 0.0)),", "))"]
    for index, (name, (modulus, poisson)) in enumerate(deck.materials.items()):
        lines.append(f"m{index} = DEFI_MATERIAU(ELAS=_F(E={number(modulus)}, NU={number(poisson)}))")
    index_of = {name: index for index, name in enumerate(deck.materials)}
    lines.append("mater = AFFE_MATERIAU(MAILLAGE=mesh, AFFE=(")
    lines += [f"    _F(GROUP_MA='{elset}', MATER=m{index_of[material]})," for elset, material in deck.solids]
    lines.append("))")
    lines += ["fix = AFFE_CHAR_MECA(MODELE=model, DDL_IMPO=("] + fixed
    lines += [f"    _F(GROUP_NO={names(f'G{n}' for n in pretension)}, DY=0.0, DZ=0.0),", "), LIAISON_DDL=("] + tied
    rigid = ", ".join(f"_F(GROUP_NO=('{nset}', 'G{ref}'))" for nset, ref, _ in deck.rigid)
    lines += [f"), LIAISON_SOLIDE=({rigid},))"]
    lines += ["pull = AFFE_CHAR_MECA(MODELE=model, FORCE_NODALE=("] + point_load(deck, first.loads) + ["))"]
    lines += ["work = AFFE_CHAR_MECA(MODELE=model, FORCE_NODALE=("] + point_load(deck, second.loads) + ["))"]
    lines.append(aster_contact.contact(deck, kind))
    lines.append(steps_text(pretension))
    lines += [sections_text(item) for item in found]
    lines.append("FIN()")
    with open(path, "w", encoding="utf-8") as target:
        target.write("\n".join(lines) + "\n")


STEPS = """ramp1 = DEFI_FONCTION(NOM_PARA='INST', VALE=(0.0, 0.0, 1.0, 1.0), PROL_DROITE='CONSTANT')
ramp2 = DEFI_FONCTION(NOM_PARA='INST', VALE=(1.0, 0.0, 2.0, 1.0), PROL_GAUCHE='CONSTANT')
times = DEFI_LIST_REEL(DEBUT=0.0, INTERVALLE=(_F(JUSQU_A=1.0, NOMBRE=1), _F(JUSQU_A=2.0, NOMBRE=1)))
steps = DEFI_LIST_INST(DEFI_LIST=_F(LIST_INST=times),
    ECHEC=_F(EVENEMENT='ERREUR', ACTION='DECOUPE', SUBD_METHODE='MANUEL', SUBD_PAS=4, SUBD_NIVEAU=3))
common = dict(MODELE=model, CHAM_MATER=mater, CARA_ELEM=cara, **extra,
    COMPORTEMENT=_F(RELATION='ELAS', DEFORMATION='PETIT'), NEWTON=_F(REAC_ITER=1),
    CONVERGENCE=_F(ITER_GLOB_MAXI=150, RESI_GLOB_RELA=1e-6), SOLVEUR=_F(METHODE='MUMPS', NPREC=-1))
res = STAT_NON_LINE(EXCIT=(_F(CHARGE=fix), _F(CHARGE=pull, FONC_MULT=ramp1)) + ties,
    INCREMENT=_F(LIST_INST=steps, INST_FIN=1.0), **common)
shifts = {}
for name in %PRETENSION%:
    held = POST_RELEVE_T(ACTION=_F(INTITULE=name, OPERATION='EXTRACTION', RESULTAT=res, NOM_CHAM='DEPL',
        INST=1.0, GROUP_NO=name, NOM_CMP='DX'))
    IMPR_TABLE(TABLE=held, UNITE=%UNIT%, FORMAT='TABLEAU', SEPARATEUR=',', FORMAT_R='E22.14')
    shifts[name] = held.EXTR_TABLE().values()['DX'][0]
hold = AFFE_CHAR_MECA(MODELE=model, DDL_IMPO=[_F(GROUP_NO=name, DX=shifts[name]) for name in %PRETENSION%])
res = STAT_NON_LINE(reuse=res, ETAT_INIT=_F(EVOL_NOLI=res),
    EXCIT=(_F(CHARGE=fix), _F(CHARGE=hold), _F(CHARGE=work, FONC_MULT=ramp2)) + ties,
    INCREMENT=_F(LIST_INST=steps, INST_INIT=1.0, INST_FIN=2.0), **common)
"""


def steps_text(pretension):
    text = STEPS.replace("%PRETENSION%", names(f"G{n}" for n in pretension))
    return text.replace("%UNIT%", str(SECTIONS_UNIT))


def sections_text(item):
    label = item.name[3:]
    centre = ", ".join(number(value) for value in item.centre)
    return (
        f"f{label} = CALC_CHAMP(RESULTAT=res, GROUP_MA='D{label}', FORCE='FORC_NODA')\n"
        f"t{label} = POST_RELEVE_T(ACTION=_F(INTITULE='{item.name}', OPERATION='EXTRACTION', RESULTAT=f{label},\n"
        f"    NOM_CHAM='FORC_NODA', GROUP_NO='N{label}', RESULTANTE=('DX', 'DY', 'DZ'),\n"
        f"    MOMENT=('DRX', 'DRY', 'DRZ'), POINT=({centre})))\n"
        f"IMPR_TABLE(TABLE=t{label}, UNITE={SECTIONS_UNIT}, FORMAT='TABLEAU', SEPARATEUR=',', FORMAT_R='E22.14')"
    )
