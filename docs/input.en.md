# Window, menus and joint diagram

*Deutsche Fassung: [input.md](input.md)*

## The window

![Circular flange with eight bolts under bending: input tables on the left, the 3D view with the bolt forces and the results on the right](screenshots/en/flange-circle.png)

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

![Two plates with four bolts under an oblique, off-centre force](screenshots/en/bolt-pattern.png)

In the sample `bolt-pattern.bjc` an oblique force acts beside the bolt
pattern. The view shows the load arrow; the table lists the axial and
transverse force of every bolt and names the most loaded ones.

![Joint diagram of the M12 bolt: the smallest preload with residual and required clamp load on the left, the largest with the bolt load on the right](screenshots/en/joint-diagram.png)

Each bolt type also gets a joint diagram; this one belongs to the same
sample. Its left half asks whether the joint still holds when the preload
turns out as small as it can get: the load takes 23.6 kN down to 17.3 kN, and
11.7 kN would do to prevent slipping. Its right half asks what the bolt has to
bear at the highest preload allowed: 44.4 kN, load included.

## Menus and status line

The menus hold the file commands (new, open, save, export as PDF or CSV) and the
edit commands (undo, redo, clear everything). Closing the window, opening
another file or loading a sample never drops work silently: with unsaved
input BoltJointCheck first asks whether to save or discard it. A status line along the
bottom shows the project file and marks it while it has unsaved changes, whether the joint is checked or how far the FE run has
got, the number of model errors and whether a graphics card helps. While the FE
run works, the button below the view cancels it. A project file also keeps
whether the FE run or rigid body mechanics distributes the loads. The settings switch the card and
single precision on the processor and start the speed test.

## Project files of version 1.x

Versions 1.x go by the name MCalc. BoltJointCheck opens and saves their
`.mcalc` files as they are and picks up their settings on its first start; both
installers remove the MCalc program and leave your own files alone.
