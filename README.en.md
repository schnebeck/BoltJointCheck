# BoltJointCheck

*Deutsche Fassung: [README.md](README.md)*

BoltJointCheck is a desktop program for joints with more than one bolt. Type in the
clamped parts, the bolts and the loads, and watch the joint take shape in 3D. The
program works out what each bolt has to carry and checks it against VDI 2230. Joints
that the closed formulas cannot handle go to a built-in finite element
kernel with contact in the interface.

![Circular flange with eight bolts under bending: input tables on the left, the 3D view with the bolt forces and the results on the right](docs/screenshots/en/flange-circle.png)

The sample above is a flange under a bending moment. Colours show the axial load of
each bolt; the verdict and every safety margin are listed below the view.

## Getting started

Download the program from the
[releases](https://github.com/schnebeck/BoltJointCheck/releases). It is a single file:
`boltjointcheck` for Linux, `boltjointcheck.exe` for Windows. If you prefer an
installer on Windows, take `boltjointcheck-setup.exe`; it needs no administrator
rights.

Then open a sample from the file menu, or follow the
[guide](docs/howto.en.md), which takes three of them from a blank window to a result
you can rely on. Every input field explains itself, and the program speaks English
and German.

Coming from version 1.x, then called MCalc? Your `.mcalc` files open and save as they
are.

## What it does

- Spreads the loads over the bolts, by rigid-body mechanics or finite elements. A row
  of bolts can also be treated as a beam on an elastic foundation.
- Verifies the bolts after VDI 2230 Part 1, steps R2 to R13, for through-bolt and
  tapped joints, with concentric or eccentric loads that rest, pulsate or reverse.
- Brings the data along: property classes, heat-resistant and stainless bolt
  materials, tightening methods, and standard sizes of heads, holes and washers.
- Takes service temperature into account.
- **Sizes the bolt** by trying every standard size and class.
- Plots the safety margins over a range of values in a **series of variants**.
- Works through a **batch** of projects overnight, or from a script without a window.
- Writes a PDF report made for signing, and CSV tables for a spreadsheet.

![Joint diagram of the M12 bolt: the smallest preload with residual and required clamp load on the left, the largest with the bolt load on the right](docs/screenshots/en/joint-diagram.png)

The joint diagram answers two questions for each bolt type. Does the joint still hold
at the lowest preload? And can the bolt bear the highest one?

![FE mesh of the flange coloured by the equivalent stress under working load, deformation magnified 200 times](docs/screenshots/en/fe-stress.png)

A finite element run can be viewed on its own mesh, coloured by stress, displacement
or the state of the interface. There are
[more pictures](docs/calculations.en.md#finite-element-results-in-the-view).

## How far you can trust it

**The guideline's own examples.** The tests recompute examples B1 to B5 of VDI 2230
Part 1, Annex B, and all five reach the verdict printed there. Every deviation has an
[explanation](docs/validation/README.md) (in German).

**Another solver.** On the same mesh, displacements and section forces agree with
CalculiX to about 10⁻⁷. Against a separately built model of a flange with eight bolts,
the additional bolt force comes within 5 % and the bending moments within 6 %, with
the bolt modelled the same way.

**A second opinion in every report.** When finite elements supply the bolt loads, the
rigid-body method runs as a control. Where it does not apply, the program looks for
[evidence of its own](docs/calculations.en.md#what-it-calculates), and the verdict
stays amber if that falls short.

The [evidence in detail](docs/calculations.en.md#evidence) is on its own page. More than
eight hundred automated tests guard the formulas, the mesher, the solver
and the user interface.

## Limits

The parts are rectangles, discs or rings stacked along one axis, and they stay
elastic. Dynamic loads, creep and relaxation are not covered, and VDI 2230 gives
fatigue limits for classes 8.8, 10.9 and 12.9 only. A finite element result is an
engineering calculation, not a certified verification. The
[full list](docs/calculations.en.md#limits) says where each method ends.

## No warranty, and testers wanted

This program was written with care and to the best of the author's knowledge, but nobody can
guarantee that its results are correct. Responsibility for a joint stays with the
engineer who designs it.

**Testers are welcome!** Have you calculated a real joint by other means, or do you run
the program on Windows? Please report how it went in an
[issue](https://github.com/schnebeck/BoltJointCheck/issues), if possible with the
project file attached.

## Documentation

- [Guide](docs/howto.en.md): three examples, step by step
- [Window, menus and joint diagram](docs/input.en.md)
- [Calculations, evidence and limits](docs/calculations.en.md)
- [Series of variants and batch runs](docs/batch.en.md), including the command line
- [Run time of large FE models](docs/performance.en.md): graphics cards and the speed
  test
- [Building, layout and languages](docs/building.en.md)

Some reference pages exist in German only: [every input table](docs/input.md),
[files and report](docs/files.md), [FE kernel](docs/fe-kernel.md) and
[comparison with CalculiX and Code_Aster](docs/fe-comparison.md).

## Building from source

You need Docker and nothing else. Run `./dev image` once, then `./dev linux` or
`./dev win`; the programs end up in `dist/`. `./dev test` runs the tests.

## License

GPL-3.0-or-later, see `LICENSES/GPL-3.0-or-later.txt`. The VDI guidelines and DIN/ISO
standards are protected by copyright and are not part of this repository.

Idea, decisions and testing: Thorsten Schnebeck. Coding tool: Anthropic Claude Opus 5.6, Claude Opus 5.5 and Claude Fable 5.2 (AI-generated content).
