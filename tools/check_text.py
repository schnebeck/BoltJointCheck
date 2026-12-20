#!/usr/bin/env python3
# BoltJointCheck - tools/check_text.py
# Text check: ASCII in program files, spelling of umlauts in localization files.
#
# Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# Generator: Claude Fable 5.2
#
# SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fails when a program file holds non-ASCII text or a localization file
writes a word without umlaut although the system dictionary knows it with one.
Languages without umlauts need no dictionary; their files pass that check.
Localization files and documents join a number and its unit by a narrow
no-break space; an ordinary space there is a finding, except in code.
"""

import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
SKIPPED_DIRS = {"target", ".cache", ".git", "dist", "norms", "LICENSES"}
PROGRAM_SUFFIXES = {".rs", ".py", ".sh", ".toml"}
PROGRAM_NAMES = {"dev", "Dockerfile"}
# Dictionaries of the languages that write umlauts.
DICTIONARIES = {"de": "de_DE"}
REPLACEMENTS = (("ae", "\u00e4"), ("oe", "\u00f6"), ("ue", "\u00fc"), ("ss", "\u00df"))
UNITS = (
    "%|\u00b0C|K|N mm|mm\u00b2|mm\u00b3|mm|[\u00b5\u03bc]m|m|kN|MN|N|MPa|GPa|Nm|s|min|GB|MB|kg|Hz"
)
NARROW_SPACE = "\u202f"
# A number or the place of one, spaces and the unit.
LOOSE_UNIT = re.compile(rf"(\d|\{{\d\}})[ \u00a0\u2009]({UNITS})(?![\w])")
CODE = re.compile(r"^```.*?^```|`[^`\n]*`", flags=re.DOTALL | re.MULTILINE)
FLAG = "l10n:"
FLAG_LINES = 3
COMMENT_STARTS = ("#", "//")
MAX_FILES = 5000
HUNSPELL_TIMEOUT = 60


def project_files():
    """Yield the files of the project, bounded by MAX_FILES."""
    count = 0
    for path in sorted(ROOT.rglob("*")):
        if SKIPPED_DIRS.intersection(path.relative_to(ROOT).parts):
            continue
        if not path.is_file():
            continue
        count += 1
        if count > MAX_FILES:
            sys.exit(f"more than {MAX_FILES} files, check the skipped directories")
        yield path


def locale_language(path):
    """Language of a localization file, None for every other file."""
    if path.parent.name == "locales":
        return path.stem
    return None


def is_program(path):
    return path.suffix in PROGRAM_SUFFIXES or path.name in PROGRAM_NAMES


def has_language_flag(lines):
    """A program file may hold user words when one of its first lines says so."""
    return any(FLAG in line for line in lines[:FLAG_LINES])


def non_ascii_lines(path):
    """Line numbers with non-ASCII text that the file is not allowed to hold.

    A flagged file may carry it in strings, never in comment lines.
    """
    lines = path.read_text(encoding="utf-8").splitlines()
    flagged = has_language_flag(lines)
    found = []
    for number, line in enumerate(lines, 1):
        is_comment = line.lstrip().startswith(COMMENT_STARTS)
        if not line.isascii() and (is_comment or not flagged):
            found.append(number)
    return found


def unknown_words(words, dictionary):
    """Return the subset of words the system dictionary does not know."""
    if not words:
        return set()
    result = subprocess.run(
        ["hunspell", "-d", dictionary, "-i", "utf-8", "-l"],
        input="\n".join(sorted(words)),
        capture_output=True,
        text=True,
        encoding="utf-8",
        timeout=HUNSPELL_TIMEOUT,
        check=True,
    )
    return set(result.stdout.split())


def umlaut_variants(word):
    """Spellings of the word with one transliteration replaced by its umlaut."""
    variants = set()
    for plain, umlaut in REPLACEMENTS:
        for match in re.finditer(plain, word, flags=re.IGNORECASE):
            replacement = umlaut.upper() if match.group()[0].isupper() else umlaut
            variants.add(word[: match.start()] + replacement + word[match.end() :])
    return variants


def transliterated_words(path, dictionary):
    """Words the dictionary rejects as written but accepts with an umlaut."""
    text = path.read_text(encoding="utf-8")
    words = set(re.findall(r"[^\W\d_]{4,}", text))
    suspects = unknown_words(words, dictionary)
    variants = {word: umlaut_variants(word) for word in suspects}
    candidates = set().union(*variants.values()) if variants else set()
    known = candidates - unknown_words(candidates, dictionary)
    return {word: sorted(v & known) for word, v in variants.items() if v & known}


def loose_units(path):
    """Line numbers where an ordinary space stands between number and unit."""
    text = path.read_text(encoding="utf-8")
    plain = CODE.sub(lambda code: re.sub(r"[^\n]", "`", code.group()), text)
    lines = plain.splitlines()
    return [number for number, line in enumerate(lines, 1) if LOOSE_UNIT.search(line)]


def main():
    failures = []
    checked = 0
    for path in project_files():
        relative = path.relative_to(ROOT)
        language = locale_language(path)
        if language is not None or path.suffix == ".md":
            for number in loose_units(path):
                failures.append(f"{relative}:{number}: ordinary space before a unit")
        if language is not None:
            dictionary = DICTIONARIES.get(language)
            if dictionary is not None:
                for word, better in transliterated_words(path, dictionary).items():
                    failures.append(f"{relative}: '{word}' should be {better}")
            checked += 1
        elif is_program(path):
            for number in non_ascii_lines(path):
                failures.append(f"{relative}:{number}: non-ASCII text in a program file")
            checked += 1
    for failure in failures:
        print(failure)
    print(f"text check: {checked} files, {len(failures)} findings")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
