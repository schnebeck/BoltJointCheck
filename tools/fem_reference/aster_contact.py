# BoltJointCheck - tools/fem_reference/aster_contact.py
# Writes the contact of a CalculiX reference job for Code_Aster.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Opus 5.5
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Contact of the pairs of a CalculiX job in the syntax of Code_Aster.

The kinds are "penalty" (pressure and stick law with the slopes of the
CalculiX job, at the nodes of the faces), "gauss" (the same at the Gauss
points), "adaptive" (the penalty of the pressure set by Code_Aster from
the largest penetration, with its treatment of cycling contact states), "discrete" (penalty from the nodes of the slave face to the
master face, as CalculiX pairs them), "exact" (augmented Lagrange
multipliers, no penetration and no elastic slip), "smooth" (no friction)
and "bonded" (the faces glued together).
"""

import aster_mesh
from aster_text import number

KINDS = ("penalty", "gauss", "adaptive", "discrete", "exact", "smooth", "bonded")
# Share of the negative part of the slip matrix in the tangent of the
# discrete penalty friction: 0 converges only linearly, 1 diverges far
# from the equilibrium; Code_Aster recommends 0.5 (U4.44.11, 3.5.1.2).
SLIP_SHARE = 0.5
# Slip threshold in N/mm^2 at the start of the continuous formulation:
# without it every point starts sliding, and the parts that only friction
# holds across the bolt axis move freely in the first iterations
# (U4.44.11, 3.5.2.1). CalculiX starts sticking as well.
STICKING = 1000.0


def owner(deck, surface):
    """Element set of the solid that carries the faces of `surface`."""
    element = deck.surfaces[surface][0][0]
    for name, members in deck.elsets.items():
        if element in members:
            return name
    raise KeyError(f"no element set holds the faces of {surface}")


def bonded(deck):
    ties = [
        f"    _F(GROUP_MA_MAIT='{owner(deck, master)}', GROUP_MA_ESCL='{slave}', TYPE_RACCORD='MASSIF'),"
        for _, slave, master in deck.pairs
    ]
    head = "tie = AFFE_CHAR_MECA(MODELE=model, LIAISON_MAIL=(\n"
    return head + "\n".join(ties) + "\n))\nextra = dict()\nties = (_F(CHARGE=tie),)\n"


def contact(deck, kind):
    """Contact of one of the kinds of the module. The smaller face of a
    pair is the slave, as Code_Aster asks; the points start closed where
    the faces touch or overlap."""
    if kind == "bonded":
        return bonded(deck)
    if kind == "discrete":
        return discrete(deck)
    zones = []
    left_out = aster_mesh.excluded(deck)
    for name, slave, master in deck.pairs:
        law = deck.interactions[name]
        if aster_mesh.area(deck, slave) > aster_mesh.area(deck, master):
            slave, master = master, slave
        if kind == "exact":
            method = f"COULOMB={number(law.friction)}, ALGO_CONT='STANDARD', ALGO_FROT='STANDARD'"
        else:
            method = f"ALGO_CONT='PENALISATION', COEF_PENA_CONT={number(law.slope)}"
        if kind == "adaptive":
            method = "ALGO_CONT='PENALISATION', ADAPTATION='TOUT'"
        if kind in ("penalty", "gauss", "adaptive"):
            method += f", COULOMB={number(law.friction)}, ALGO_FROT='PENALISATION', COEF_PENA_FROT={number(law.stick)}"
        if kind != "smooth":
            method += f", SEUIL_INIT={number(STICKING)}"
        if kind == "gauss":
            method += ", INTEGRATION='GAUSS'"
        if slave in left_out:
            method += f", SANS_GROUP_NO='X{slave}'"
        zones.append(f"    _F(GROUP_MA_MAIT='{master}', GROUP_MA_ESCL='{slave}', {method}),")
    loop = "POINT_FIXE" if kind == "gauss" else "NEWTON"
    friction = "SANS" if kind == "smooth" else "COULOMB"
    # The contact acts on the initial configuration, as in CalculiX without
    # geometric nonlinearity: small sliding, no update of the pairing.
    resolution = f"ALGO_RESO_CONT='{loop}', ALGO_RESO_GEOM='POINT_FIXE', REAC_GEOM='SANS'"
    if friction == "COULOMB":
        resolution += f", ALGO_RESO_FROT='{loop}'"
    head = (
        f"contact = DEFI_CONTACT(MODELE=model, FORMULATION='CONTINUE', FROTTEMENT='{friction}',\n"
        f"    {resolution}, ZONE=(\n"
    )
    return head + "\n".join(zones) + "\n))\nextra = dict(CONTACT=contact)\nties = ()\n"


def discrete(deck):
    """Penalty contact with Coulomb friction in the discrete formulation."""
    zones = []
    left_out = aster_mesh.excluded(deck)
    for name, slave, master in deck.pairs:
        law = deck.interactions[name]
        if aster_mesh.area(deck, slave) > aster_mesh.area(deck, master):
            slave, master = master, slave
        method = (
            f"ALGO_CONT='PENALISATION', E_N={number(law.slope)}, "
            f"ALGO_FROT='PENALISATION', E_T={number(law.stick)}, COULOMB={number(law.friction)}, "
            f"COEF_MATR_FROT={number(SLIP_SHARE)}"
        )
        if slave in left_out:
            method += f", SANS_GROUP_NO='X{slave}'"
        zones.append(f"    _F(GROUP_MA_MAIT='{master}', GROUP_MA_ESCL='{slave}', {method}),")
    head = (
        "contact = DEFI_CONTACT(MODELE=model, FORMULATION='DISCRETE', FROTTEMENT='COULOMB',\n"
        "    REAC_GEOM='SANS', ZONE=(\n"
    )
    return head + "\n".join(zones) + "\n))\nextra = dict(CONTACT=contact)\nties = ()\n"
