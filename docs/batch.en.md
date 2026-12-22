# Series of variants and batch runs

*Deutsche Fassung: [batch.md](batch.md)*

## Trying a range of values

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

## Running a batch overnight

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

## Calculating without a window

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
