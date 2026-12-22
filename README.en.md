# BoltJointCheck

*Deutsche Fassung: [README.md](README.md)*

BoltJointCheck is a desktop program for multi-bolt joints. You describe the clamped
parts, the bolts and the loads in tables. The program draws the joint in 3D
and works out how the loads spread over the bolts. It then checks every bolt
against VDI 2230. A finite element model with contact in the interface
answers the cases that the closed formulas of the guideline cannot handle.

It runs on Linux and Windows as a single program file. It speaks English
and German: the user interface, the results and the PDF report follow the
language chosen under **Settings**, and formula symbols are written as in
VDI 2230 in either language.

To get from a blank window to a result you can rely on, follow the guide
[docs/howto.en.md](docs/howto.en.md). It works through examples that ship
with the program as sample projects.

Ready-built programs are attached to the
[releases](https://github.com/schnebeck/BoltJointCheck/releases): `boltjointcheck` for Linux,
`boltjointcheck.exe` as a single file for Windows and the installer
`boltjointcheck-setup.exe`. To build from source, see
[Getting started](#getting-started).

![Circular flange with eight bolts under bending: input tables on the left, the 3D view with the bolt forces and the results on the right](docs/screenshots/en/flange-circle.png)

The left half of the window holds the input, one table each for the parts,
materials, bolts and loads. One sentence above each table says what belongs
there; “Show more” or the small (i) beside the title opens the rest. A bar on
top numbers the steps from the bodies to the calculation. Steps with errors or
warnings are coloured and counted, and a click takes you there. The right half draws the
joint as you type. Once you press “Check and calculate the joint” below
the view, the bolts are coloured by their axial load F_A and the results
appear below the view, headed by a green “Verification fulfilled” or a red
“Verification not fulfilled” that names the failing checks. Every check with
its value, the required value and the reserve comes right after that. Shown here is the sample `flange-circle.bjc`, where
the bending moment pulls on one side of the bolt circle and relieves the
other.

![Two plates with four bolts under an oblique, off-centre force](docs/screenshots/en/bolt-pattern.png)

In the sample `bolt-pattern.bjc` an oblique force acts beside the bolt
pattern. The view shows the load arrow; the table lists the axial and
transverse force of every bolt and names the most loaded ones.

![Joint diagram of the M12 bolt: the smallest preload with residual and required clamp load on the left, the largest with the bolt load on the right](docs/screenshots/en/joint-diagram.png)

Each bolt type also gets a joint diagram; this one belongs to the same
sample. Its left half asks whether the joint still holds when the preload
turns out as small as it can get: the load takes 23.6 kN down to 17.3 kN, and
11.7 kN would do to prevent slipping. Its right half asks what the bolt has to
bear at the highest preload allowed: 44.4 kN, load included.

After a finite element run the switch “FE mesh” replaces the model by the
mesh the run used, with the edges of its elements. It can be coloured by
part, by the displacement, by the von Mises stress, or by the pressure or
the state of the interfaces (sticking, sliding, open), under the preload or
under the working load, which includes what the preload does, and the
deformation can be magnified. The choice “load only” shows the displacement
the working load adds to the preloaded state, as colour and as magnified
deformation. The colour scale ends at the value that 98 % of the area stays below, so
the peaks under the heads do not leave the rest of the part in the colour
of zero; the legend names the largest value. Which parts set the scale is
a choice in the settings: bodies and washers (the default), the bolts, or
all visible parts. Bolts are stressed far more than the bodies, so one
scale for both would leave the bodies in a single colour. Bolts of Part 1 and
cylinders with end springs are beams without elements in the run; the mesh
view draws them with the shank, head and nut of the model, moved with
their two ends. Solid bolts show with their own mesh. The switch
“Bolts” hides bolts, nuts and washers in the model and in the mesh, so
the holes and bearing faces come into sight; hidden parts do not count
for the colour scale.

The pictures below come from `flange-circle.bjc` run with solid bolts on
the fine mesh. Eight M6 bolts join a quenched and tempered steel flange
to an aluminium blind flange; the blind flange is held at its
rim, and a bending moment of 2400 Nm acts at the end of the tube.

![FE mesh of the flange coloured by the equivalent stress under working load, deformation magnified 200 times](docs/screenshots/en/fe-stress.png)

Von Mises stress under the working load, with the deformation magnified 200
times. It peaks under the bolt heads; since the scale stops where 98 % of
the area of bodies and washers lies below, the gradient across the flange
stays visible, and the legend gives the peak value.

![Interface pressure after preloading, seen from above](docs/screenshots/en/fe-pressure-preload.png)

Interface pressure after preloading, seen from above. Each bolt presses a
ring around its hole; between the bolts the pressure fades, and at the outer
rim the parts already lift off in places (grey).

![State of the interface under the bending moment: one half open, the other pressed together](docs/screenshots/en/fe-interface-state.png)

The bending moment opens the interface on the side it pulls (grey). On the
other side the interface stays closed and slides in its plane (orange);
sticking areas would show green.

![Displacement caused by the working load alone, magnified 500 times](docs/screenshots/en/fe-displacement-load.png)

Displacement caused by the working load alone, magnified 500 times: the
colours give how far each point moves from the preloaded state. The bolts
are hidden to show the holes and bearing faces.

## What it calculates

- **Load distribution with rigid-body mechanics:** VDI 2230 Part 2,
  section 6.3.1, for bolt patterns of one nominal diameter. Axial loads,
  bending moments, shear forces and torsion are handled.
- **Single-bolt verification:** VDI 2230 Part 1, calculation steps R2 to
  R13. Concentric and eccentric clamping and loading are covered, for
  tapped and through-bolt joints. Loads may rest, pulsate or reverse; where
  they reverse, every bolt is checked in the worse of both states. Each
  bolt has its own resilience, embedding loss and share of the load, and each
  check looks at the bolt that is worst for it; for fatigue that is the one
  with the widest swing, pulled or pressed.
- **Bolt materials with their data:** pick a property class (4.6 to 12.9,
  stainless A2 and A4) or a material: eight steels and the nickel
  alloy NiCr20TiAl of DIN EN 10269, or the titanium alloy TiAl6V4.
  Strengths, Young's modulus and thermal expansion come along, so nothing has
  to be looked up.
- **Tightening method:** choose among twelve, from the torque wrench to the
  hydraulic tensioner. The tightening factor α_A moves to the cautious end of
  the range in VDI 2230 Part 1, Table A8, and a note tells you what the better
  end takes. Your own value stays possible.
- **Bolts in the heat:** away from 20 °C the checks on yielding and shearing
  use the proof stress at service temperature, from DIN EN 10269 for the named
  materials and from DIN EN ISO 3506-1 for stainless classes.
- **Parts in the heat:** VDI 2230 gives material limits for room temperature
  only. Above 35 °C you enter what the parts and washers withstand at service
  temperature, along with the source, and the report prints both. Leave a
  value out and the check stays open instead of passing; it then tells you
  how strong the material has to be.
- **Sizing the bolt:** one click verifies the joint with every standard size
  and class, names the smallest bolt of each class that passes and lays your
  choice next to the present bolt, check by check. Hole, head, nut and
  washers come from the standards, and the length follows the parts.
- **Bolt row on an elastic foundation:** VDI 2230 Part 2, section 6.4.5.
  The flange over a row of bolts is a beam carried by the bolts as springs.
- **Finite elements:** an elastic model of the clamped bodies with contact
  and Coulomb friction in the interfaces and preloaded bolts.
  - Bolts are beams after Part 1 or solid bodies after Part 2, 7.2.2.
  - The kernel reports the additional bolt force, the bending moment along
    the bolt and the moment that preload alone causes.
  - It also gives the pressure in the interface and where it lifts off.
  - It handles joints the rigid-body method rejects, such as bolt patterns
    of mixed sizes, adjoining tubes and O-ring seals.

Results come as tables and joint diagrams in the program and as a PDF
report. The tables can also go into a CSV file for a spreadsheet. A diagram also shows how the axial load splits between bolt and
interface. It is left out for bolts tightened beyond the yield point, for a
working moment M_B and for bolt loads from finite elements. Page one of the
report is made for signing: title block, verdict, each safety margin next to
the value it has to reach and the bolt that governs it, and an assembly card
with the tightening torque. The assumptions follow, with a table that shows
which of the assumed values are program defaults and which were entered. With
a hundred bolts the tables run over several pages; each page then opens with
the table head, and no line or row is left on its own. Your
name and company come from the settings and are never written to a project
file.

When finite elements supply the bolt loads, the report runs the rigid-body
verification as a control and prints both numbers side by side. Green then
means that both pass and that, of the area the preload closes, the load opens
no more than 2 %. An interface with next to no clamp load left at one bolt
fails, even if you ask for none.

Mixed bolt sizes and a few other joints leave no such control, so
BoltJointCheck gathers evidence of its own:

- **Equilibrium.** Cut through the interface, bolts and contact pressure have
  to carry the applied loads to within 2 %.
- **Second mesh.** The joint runs again on the other mesh level. Every check
  has to reach the same verdict, and no utilisation may move by more than
  5 percentage points. Two meshes that are almost equally fine at the
  interface prove nothing.
- **A case Part 1 can solve.** Same parts, one bolt type, a central pull: the
  axial load of each bolt has to match within 10 %.

You see the result right away while the two extra runs finish in the
background. If all three hold, the verdict can turn green. It cannot for a
single bolt, whose load follows from equilibrium anyway, so the third case
would prove nothing. Countersunk heads and ring grooves need assumptions that
VDI 2230 does not cover and stay amber too.
So does a run with a weak spot of its own: sliding that never settles, too
many node pairs still switching between open and closed, a preload entered
above the smallest one in service, or internal pressure that bends a cover. The report has a chapter on this
evidence and marks what each check rests on.

Two pictures go into the report as well: the equivalent stress on the joint
and, seen from above, the pressure in the interface, with every gap in grey.

A checksum of the input is printed in the title block and shown in the
program, so you can tell whether a report belongs to the file in front of you.

## How far you can trust it

- **Guideline examples:** the tests recompute examples B1 to B5 of
  VDI 2230 Part 1, Annex B. For each of them every printed number is
  checked twice: each equation, fed with the rounded values the guideline
  prints, hits the printed result to its last digit, and the full
  calculation of the sample project stays within its documented deviation.
  Pages in `docs/validation/` (German) explain every deviation, such as table
  values the guideline reads instead of calculating. B3 has a hollow
  central bolt that carries a torque by friction in its interface, B4 a
  waisted bolt with a centring collar, tightened beyond its yield point.
  All five examples reach the guideline's overall verdict.
- **Same mesh as CalculiX:** the FE kernel was checked against CalculiX on
  the same mesh, with the same contact state. Displacements and section
  forces agree to about 10⁻⁷.
- **Independent model:** CalculiX solved its own model of a flange joint
  with eight solid bolts, built separately and refined until converged. At the
  most loaded bolt, BoltJointCheck with a solid bolt of nominal diameter comes
  within 5 % of its additional bolt force and within 6 % of its bending
  moments.
- **Tests:** more than eight hundred automated tests cover the formulas, the
  mesher, the solver and the user interface.

## Limits

- **Not a certified verification:** the FE result is an engineering
  calculation of its own, not a verification according to VDI 2230. The
  single-bolt verification uses the load distribution you choose.
- **Elastic and linear:** the bodies stay elastic and deformations stay
  small. Plasticity, yielding of the bolts and dynamic loads are outside the
  model.
- **Heat:** steel bolts of the property classes have standard strengths up to
  150 °C, titanium only at 20 °C. Beyond that the input check asks for a value
  of your own. For the bodies no standard gives a limiting surface pressure in
  the heat, so that figure has to come from a test or the maker. The slow loss
  of preload by creep and relaxation is not included; it matters for aluminium
  from about 160 °C and for steel from about 240 °C. For shearing in the
  heat the shear strength is assumed to fall as the proof stress does.
- **Rigid load face:** the face where the loads enter the FE model stays
  plane and rigid. A softer adjoining part in reality spreads the load less
  evenly over the bolts.
- **Preload bending:** the bending moment M_V that tightening alone leaves in
  a bolt is listed, but the checks count the additional moment M_SA only, as
  in VDI 2230 Part 2, Eq. (90).
- **Fatigue:** VDI 2230 gives fatigue limits for the classes 8.8, 10.9 and
  12.9 only. For every other bolt the report says “not checked”. The limits
  hold for coarse threads. A fine thread endures less: class 12.9 counts with
  the 30 % reduction the guideline names, and for 8.8 and 10.9, where it gives
  no figure, the input check asks for a reserve.
- **Simplified bolts:** the FE kernel does not model thread flanks, and
  the solid bolt is a smooth body of revolution. Its engaged thread takes
  the resilience δ_G + δ_M from Part 1, as Part 2, 7.3.1.3, asks, so δ_S of
  the solid bolt meets Part 1 within a few percent. Washers are rings of
  their own that lie on the plates by contact, and a chamfer at the hole
  keeps head, nut and washer off the plate within it, without cutting it
  out of the mesh.
- **Coarse mesh:** the coarse level is meant for an overview. Every node
  pair of an interface belongs to the nearest bolt, and the clamp force,
  F_PA and the residual clamp force per bolt come from the pressure of
  those pairs. A joint of several bolts with fewer than 50 pairs at a bolt
  is meshed finer on the coarse level until it has about 55; a note says
  so. Below 50 pairs these forces per bolt differ from the fine level by up
  to 20 %, above it by 3 to 10 %.
- **Simple shapes:** clamped parts are rectangles, discs or rings stacked
  along one axis, with optional adjoining tubes or blocks.
- **Standards not included:** the VDI guidelines and DIN/ISO standards are
  protected by copyright and are not part of this repository. Technical
  libraries are a good place to read them.

## Getting started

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

The folder `samples/` holds example projects, among them the guideline
examples and a flange with eight bolts under a bending moment. Open one with
`boltjointcheck samples/flange-circle.bjc` or through the file menu. Every input
field explains itself in the program.

Versions 1.x go by the name MCalc. BoltJointCheck opens and saves their
`.mcalc` files as they are and picks up their settings on its first start; both
installers remove the MCalc program and leave your own files alone.

The menus hold the file commands (new, open, save, export as PDF or CSV) and the
edit commands (undo, redo, clear everything). Closing the window, opening
another file or loading a sample never drops work silently: with unsaved
input BoltJointCheck first asks whether to save or discard it. A status line along the
bottom shows the project file and marks it while it has unsaved changes, whether the joint is checked or how far the FE run has
got, the number of model errors and whether a graphics card helps. While the FE
run works, the button below the view cancels it. A project file also keeps
whether the FE run or rigid body mechanics distributes the loads. The settings switch the card and
single precision on the processor and start the speed test.

Large FE models, around a million unknowns, spend most of their time in the
factorisation. BoltJointCheck hands its large blocks to an AMD card (ROCm or HIP SDK) or
an NVIDIA card (CUDA) when it finds one, in single precision, and refines every
solution back to double precision; the settings can also run those blocks in
single precision on the processor. With fem-contact 0.6.2 a flange with 1.05
million unknowns took 797 s on two processor threads, 532 s with single
precision on the processor and 311 s with a Radeon AI PRO R9700; with eight
threads the processor alone needs 286 s, single precision 278 s and the card
316 s. All results agree in every printed digit. At 726 000 unknowns the
processor alone was fastest on both machines tried, since the refinement costs
more there than single precision saves; single precision is therefore off by
default, and the speed test shows what a machine gains.

The speed test in the settings finds the best setting for a machine. It
calculates the flange sample with the solid bolt and the fine mesh, about 370 000
unknowns, twice on the processor, to warm up and as the base of the machine. Up
to this size neither single precision nor the card acts; every sample gives the
same bits in the same time with each setting. The choice therefore rests on the
same sample with a finer mesh away from the bolts, about 730 000 unknowns in
9 GB of memory, left out on machines with less than 12 GB; every run has a
process of its own: the processor in double precision as reference, single
precision on the processor and, with a card, the card with and without
single precision and with half the threads. After at most 55 minutes it
writes a text report into the folder `BoltJointCheck` of the documents: system, processor, memory and graphics cards with their
drivers, every library tried in the search for a card with the system's answer,
the time of each run, the deviation of the bolt results from the reference and
the fastest setting with equal results, which one click takes over.
`boltjointcheck --speed-test` runs the same test without the window.

### Trying a range of values

How thin can the plate get? How much more load will the joint take? Press
**Series of variants** next to the button that runs the calculation, pick a
value and a range, and the safety margins appear as a curve right away.

You can vary the thickness and outer sizes of a body, the bolt circle, the
spacing and number of bolts, all loads together or a single one in percent, the
friction coefficients, the tightening factor and the utilization at tightening.
Bolt size and property class have their own window, **Size the bolt**.

When a thickness changes, the bolt takes the standard length that fits and loads
on the outer face move along with it. Rows and grids of bolts grow around their
centre. Tick boxes turn this off.

The line below the chart gives the values at which every check passes. Only the
points are calculated, never guessed in between, and a cross marks a variant that
the model calculation cannot judge, for instance because the interface lifts off.
Click a point to compare it with the present joint, and **Apply** to use it.

For FE results, tick **FEM batch calculation**. The variants, 50 at most, go into
a new folder and into the batch described below; existing files are left alone.
Once they are done, **Series of variants** in the batch window plots the same
curve from the FE results.

Temperature is not on the list, because strengths entered for service hold at one
temperature only.

### Running a batch overnight

Set up as many variants as you like in the evening and read the results in the
morning. **File → Batch calculation** opens a list of projects that are calculated
one after the other.

Fill it with project files or a whole folder, or change the present input and
choose **File → Add to batch**, which saves a copy and leaves
your open project alone. Each input is checked as soon as it is listed, so
mistakes come up before you leave.

Quick calculations run first and the long FE runs last. Every project has a
process of its own: if one breaks off or hits its time limit, the rest carries
on. The program has to stay open, and it can keep the computer awake.

Joints that the model calculation does not cover are marked "FE coarse and fine".
They run both meshes to back up the result, which can take many minutes.

Afterwards the projects that need attention are at the top, with their smallest
safety margin and the check it belongs to. Double-click a name to open the project complete with its
FE result; nothing is calculated again. Finished results are saved at once. After
a stop or a power cut, the next start only calculates what is still open or has
changed.

Reports, tables and a result file `.bjcr` per project go into the folder
`Results` beside the first project unless you choose another one. A result file is
valid only for the input and the program version that made it. Project files are
only read.

### Calculating without a window

Scripts can have a project calculated and get the report or its tables:

```sh
boltjointcheck --report joint.bjc result.pdf
boltjointcheck --report joint.bjc result.csv --limit 600
```

An existing result file is replaced. The run stops after one hour, or after the
seconds given with `--limit`. Exit code 0 means that every check is fulfilled, 1 that a check fails or
needs your judgement, 2 a wrong call, 3 unusable input or an output that cannot
be written, and 4 that time ran out. The Windows program has no console, so
use `start /wait` in batch files and read `%ERRORLEVEL%`; no messages show up
there.

`--batch` takes a whole folder:

```sh
boltjointcheck --batch variants --limit 1800
```

It calculates every project in the folder that has no valid result yet and
puts reports, tables and an overview, `Overview.csv`, into the subfolder
`Results`. Here `--limit` applies to each project. Exit code 0 means that all
projects pass all checks, 1 that at least one fails, needs your judgement or
ended without a result; 2 and 3 mean the same as above.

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

## License

GPL-3.0-or-later, see `LICENSES/GPL-3.0-or-later.txt`.

Idea, decisions and testing: Thorsten Schnebeck. Coding tool: Anthropic Claude Opus 5.6, Claude Opus 5.5 and Claude Fable 5.2 (AI-generated content).
