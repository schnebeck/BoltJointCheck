# BoltJointCheck - tools/fem_reference/aster_text.py
# Numbers and names as the command files of Code_Aster write them.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Opus 5.5
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Numbers and name lists in the syntax of a Code_Aster command file."""


def number(value):
    """A real number as Code_Aster reads it, always with a point or exponent."""
    return repr(float(value))


def names(items):
    return "(" + "".join(f"'{item}', " for item in items) + ")"
