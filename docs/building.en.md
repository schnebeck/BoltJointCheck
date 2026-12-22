# Building, layout and languages

*Deutsche Fassung: [building.md](building.md)*

## Building

Everything builds in a Docker image that holds the Rust toolchain for Linux
and Windows; the host needs Docker only.

```sh
./dev image    # build the toolchain image once
./dev test     # run all tests
./dev linux    # dist/linux/boltjointcheck with install.sh and a desktop entry
./dev win      # dist/windows/boltjointcheck.exe and the installer boltjointcheck-setup.exe
```

On Linux, run `sh install.sh` in `dist/linux` to install the program for your
user; project files then open with a double click. On Windows, `boltjointcheck-setup.exe` installs it without administrator rights.

## Layout

| Path | Contents |
| --- | --- |
| `crates/bjc-core` | joint model, input checks, guideline calculations, result tables |
| `crates/bjc-fem` | FE model of the joint: stack mesher, bolts, contact, supports, results |
| `crates/bjc-app` | user interface (egui), 3D view, PDF report |
| `crates/bjc-l10n` | language files, choice of language, text lookup |
| `locales` | one text file per language |
| `crates/bjc-setup` | Windows installer |
| `samples` | example projects, also the input of the tests |
| `tools/fem_reference` | reference calculations with gmsh, CalculiX and Code_Aster |

The FE kernel builds on two libraries that grew out of BoltJointCheck and stand on
their own:

- [tet-mesher](https://github.com/schnebeck/tet-mesher): constrained
  Delaunay tetrahedral meshing of closed surfaces.
- [fem-contact](https://github.com/schnebeck/fem-contact): linear elastic
  ten-node tetrahedra with frictional contact and a sparse Cholesky solver.

BoltJointCheck uses tet-mesher 0.3.0 and fem-contact 0.6.2.

## Languages

All words the program shows come from `locales/<code>.toml`, one file per
language: `en.toml` for English, `de.toml` for German. BoltJointCheck starts in the
language chosen under **Settings**; until a choice is made it follows the
language of the system, and English where the system language is missing.
The environment variable `BJC_LANGUAGE`, for example
`BJC_LANGUAGE=de boltjointcheck`, overrides both for one run. The Windows installer
reads the same files.

Adding a language takes one file and no code:

1. Copy `locales/en.toml` to `locales/<code>.toml`, with the two-letter
   language code, `fr.toml` for French, say.
2. Set `[language] name` to the name of the language in that language.
3. Write every text anew in the language. Keep the keys, the placeholders
   `{0}`, `{1}` … and the formula symbols as they are; `[format]` sets the
   decimal sign and the date. Sample names can be given in an optional
   `[names]` section, as `de.toml` does.
4. Build. The file is found on its own and appears in the language list.

The tests check that every language has every key, fills the same
placeholders and writes the same formula symbols, and that the report font
holds every character.
