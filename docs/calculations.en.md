# Calculations and their limits

*Deutsche Fassung: [calculations.md](calculations.md)*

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

## Evidence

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

## Finite element results in the view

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

![FE mesh of the flange coloured by the equivalent stress under working load, deformation magnified 200 times](screenshots/en/fe-stress.png)

Von Mises stress under the working load, with the deformation magnified 200
times. It peaks under the bolt heads; since the scale stops where 98 % of
the area of bodies and washers lies below, the gradient across the flange
stays visible, and the legend gives the peak value.

![Interface pressure after preloading, seen from above](screenshots/en/fe-pressure-preload.png)

Interface pressure after preloading, seen from above. Each bolt presses a
ring around its hole; between the bolts the pressure fades, and at the outer
rim the parts already lift off in places (grey).

![State of the interface under the bending moment: one half open, the other pressed together](screenshots/en/fe-interface-state.png)

The bending moment opens the interface on the side it pulls (grey). On the
other side the interface stays closed and slides in its plane (orange);
sticking areas would show green.

![Displacement caused by the working load alone, magnified 500 times](screenshots/en/fe-displacement-load.png)

Displacement caused by the working load alone, magnified 500 times: the
colours give how far each point moves from the preloaded state. The bolts
are hidden to show the holes and bearing faces.
