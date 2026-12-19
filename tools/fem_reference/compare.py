# BoltJointCheck - tools/fem_reference/compare.py
# Lines that set an expected value against the obtained one.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Fable 5.2
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Formats comparisons for the check scripts."""


def deviation(expected, obtained):
    """Deviation of the obtained value in percent of the expected one."""
    if expected == 0.0:
        return float("nan")
    return 100.0 * (obtained - expected) / abs(expected)


def line(label, expected, obtained, unit=""):
    share = deviation(expected, obtained)
    return f"{label:<44}{expected:>14.6g}{obtained:>14.6g}{share:>+9.2f} %  {unit}"


def head():
    return f"{'quantity':<44}{'expected':>14}{'obtained':>14}{'deviation':>11}"
