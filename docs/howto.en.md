# Using BoltJointCheck: a result you can rely on

*Deutsche Fassung: [howto.md](howto.md)*

BoltJointCheck will calculate whatever you type in, including a joint that does not
exist. Its numbers only carry weight when four things hold:

1. The input describes the joint as it is built, tightened and loaded.
2. The method that spreads the load over the bolts suits the stiffness of
   the parts.
3. Every check passes, and every warning has been looked at.
4. A second, independent calculation tells the same story.

This guide works through these points with three examples. All of them ship
with the program: load them through **File → Samples**, or open the project files in the
folder `samples/`. The numbers quoted here are what version 2.10.0 calculates
for those files. The labels are those of the English interface; under
**Settings** the program switches to German as well.

## The workflow at a glance

1. **Enter the joint** from top to bottom: bodies, their materials, bolts
   and bolt patterns, joint data, loads, load introduction and clamp load,
   and the calculations to run. The text above each table explains it, and
   every field has a tooltip.
2. **Check and calculate** with the button below the 3D view, “Check and
   calculate the joint”. Findings appear under the table they concern and
   say what to change. Errors block the calculation; notes do not, but read
   them anyway.
3. **Read the result.** A green “Verification fulfilled” or a red
   “Verification not fulfilled” heads the results and names any failed check. A row marked in
   amber passes, but with less margin than you asked for.
4. **Cross-check** the load distribution with the other method, and a
   finite element result with the other mesh level.
5. **Export the report** with the button **PDF report** above the results or from the **File** menu. Page one is
   there to be signed. Fill its title block under **Project data** at the
   top of the input and with your name in the settings.
   Its footer names the program version and build, so the report can be
   reproduced later.

## The inputs that decide the result

Most fields are dimensions you read off the drawing. A few values are not on
the drawing, yet they move the result more than any dimension. Give each of
them a source: the supplier's data, a measurement, or the tables of
VDI 2230 Part 1.

| Input | Where | Why it matters |
| --- | --- | --- |
| Friction in the thread μ_G and under the head μ_K | bolt, “More data” | The lowest friction sets the permissible assembly preload F_Mzul and the tightening torque. Enter a friction that is too high, and the real bolt gets tightened beyond F_Mzul. |
| Tightening factor α_A | bolt, “More data” | The scatter of the tightening method. Pick the method and the program fills in the cautious guide value. The smallest preload in service is F_Mzul/α_A − F_Z; an optimistic α_A shows clamp force that is not there. |
| Embedding f_Z | bolt, “More data”, with the guide values of Table 5 | The preload lost to embedding, F_Z, grows with every interface and bearing face. A washer counts as one more interface. |
| Friction in the interface μ_Tmin | joint data (“Joint”) | The only thing that lets the interface carry transverse forces and torques. Enter the lowest value you expect, not the typical one. |
| Required safety against slipping S_G,erf | joint data | Commonly 1.2 for static and 1.8 for alternating transverse loads. Below it the result carries a warning. |
| Ratio of lower to upper load | joint data | 1: at rest; 0: the load rises from zero to its peak; −1: it reverses at equal size. It drives the fatigue check R9. With a negative ratio the worse load state counts for every bolt. |
| Required clamp load F_KP | load introduction and clamp load | Whatever the joint has to hold on top, for sealing, say. |
| Load introduction factor n | load introduction and clamp load | Where the load enters the plates. Without your input the check takes n = 1 for the additional bolt force and n = 0 for the clamp load, both on the safe side and often far from it. Table 2 of Part 1 is closer, but needs the joint type. |
| Point of load application | loads | Its height y above the interface turns a transverse force into a bending moment. A misplaced point shifts the forces of every bolt. |
| Limiting surface pressure p_G | materials | Under head and nut; with soft materials often the tightest check (R10). |
| Strength in service p_G,T, R_m,T, τ_B,T, R_p0.2/T | materials, appears above 35 °C | VDI 2230 has no hot values. Without a backed figure the check stays open, and the result says how much the material must withstand: exactly the question to put to its maker. |

## Example 1: a bolt pattern under an oblique force

Sample “Bolt field with four M12 bolts”, file `samples/bolt-pattern.bjc`: two steel plates, 20 and 15 mm
thick, held by four M12 bolts on a 80 × 150 mm rectangle. Load L1 pulls
with 8 kN along the bolts and pushes with 3 kN across them, 60 mm above
the interface and 120 mm off the centre of the pattern, so it also twists
the pattern.

**Step 1: rigid-body mechanics.** Load the sample and press
**Check and calculate the joint**. The table “Forces per bolt” shows how the load spreads: S2 takes 6 325 N axially, S3 4 075 N,
while S1 and S4 are pressed together. Across the joint, the two bolts on
the load side take 1 756 N each, the other two 531 N. All 8 checks pass.
The tightest are the assembly preload (R7, F_Mzul/F_Mmax = 1.26), the
surface pressure (S_p = 1.19) and yield in service (S_F = 1.15). The
smallest safety against slipping, S_G = 1.48, sits at S2, above the
required 1.2.

Formally the job is done here. It is not yet trustworthy, though:
rigid-body mechanics assumes the plates do not bend, and it cannot tell
you whether 15 and 20 mm of steel are stiff enough for that.

**Step 2: finite elements, coarse mesh.** Under **Calculations**,
pick “Load distribution by finite elements”. The section
**Finite elements** opens with the mesh grade “coarse”. Calculate again. A few seconds later
the verification reappears with the forces of the model. A ninth check has
joined the eight, the share of the interface that only the load opens, and
all of them pass. The table “Comparison with rigid-body mechanics” puts the two methods side by side:

| Bolt | F_A FE | F_A rigid | F_Q FE | F_Q rigid | S_G FE | S_G rigid |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| S2 | 7 048 N | 6 325 N | 1 729 N | 1 756 N | 1.50 | 1.48 |
| S3 | 4 264 N | 4 075 N | 1 965 N | 1 756 N | 1.32 | 1.67 |

In the model the most loaded bolt carries 11 % more axial force. The
transverse load also shifts: S3 takes 12 % more, S2 2 % less. So the
lowest safety against slipping moves from S2 to S3 and drops from 1.48 to
1.32, still above 1.2.

At S1 the row ΔX/|X_starr| under F_A shows a dash. In rigid-body mechanics its shares of
2000 N, −3200 N and 1125 N leave only −75 N; the model gives −478 N. As a
percentage that would exceed 500 %, although the difference of 403 N is
only 6 % of the largest axial force. So the table “Lastanteile der
Axialkraft F_A” (shares of the axial force) compares share by share: the
even share of 2000 N agrees, both tilting shares are 14 % larger in the
model, and a rest of 107 N remains that a rigid plate cannot have.

The additional bolt force F_SA in the model is far below Φ_n · F_A of the
verification, and the fatigue safety rises accordingly. That is the load
introduction factor at work. Without your input the verification assumes
n = 1, a load applied right under the head. The model applies it to the
top of the plate, and most of it flows through the plates. Only claim that
gain once n is justified for the real design; until then the more cautious
rigid-body value stands.

**Step 3: the same on the fine mesh.** Switch the mesh grade to “fine” and
calculate. With 28 701 nodes instead of 22 152, the axial force
of S2 changes by 1 %, that of S3 by 3 %, and S_G goes from 1.318 to 1.316.
The load distribution hardly depends on the mesh.

**What you can rely on.** Both methods pass, and the fine mesh confirms
the coarse one. The joint holds against slipping with S_G = 1.32 from the
model, less than the 1.48 of rigid-body mechanics. Rigid-body mechanics
alone would have overstated the margin by more than 10 %. Had you asked
for S_G,erf = 1.4, the joint would pass the rigid-body check and fail the
model.

**Would a smaller bolt do?** Click “Size the bolt …” below the bolt patterns
and the program works through all sizes and classes for this joint. M12 is the
smallest that passes in 8.8. In 10.9 an M10 is enough, with 16.1 % left on its
tightest check. Bigger is not always better: M12 in 10.9 fails, because its
higher preload presses the plates under the head beyond p_G (R10). The table
uses rigid-body loads, so repeat the finite element run of step 2 once you
have switched bolts.

## Example 2: a torque carried by friction alone

Sample “VDI 2230 Part 1, example B3”, file
`samples/vdi-2230-1-b3.bjc`: a flywheel fastened to a crankshaft with a
hollow M27×2 central bolt. The torque M_Y = 110 N·m passes through the
interface by friction alone. The guideline works this example through, so
you can check that your input is right before you trust the program with a
joint of your own.

**Step 1: rigid-body mechanics.** Load and calculate. All 5 checks pass.
The clamp load against slipping F_KQerf = 56.41 kN and S_G = 1.31 match the
guideline. The friction radius r_a = 19.5 mm, which Part 1 uses to turn
the torque into a transverse force, is part of the input.

This is a good habit for any joint of your own: find an example in the
guideline that resembles it, recalculate it, and compare. If the numbers
agree, you have understood the inputs.

**Step 2: finite elements.** Under **Calculations**, choose finite
elements and calculate. The model does not pass the torque on through an
assumed friction radius but through the contact pressure that actually
builds up under the bolt. The interface carries 105.4 N·m, and the bolt
itself takes 4.5 N·m in torsion. The column S_G of the bolt table and row
R12 give:

| | F_KQ | S_G |
| --- | ---: | ---: |
| VDI 2230 Part 1 | 56.41 kN | 1.31 |
| FE, coarse mesh | 56.59 kN | 1.31 |
| FE, fine mesh | 56.83 kN | 1.30 |

In the model the pressure sits slightly further in than r_a assumes, which
costs a little friction torque. Coarse and fine mesh both lie within 1 %
of the guideline.

**What you can rely on.** Two independent routes find the same margin
against slipping, within 2 %. If they disagree noticeably for a joint of
your own, check the input before you follow either number: bearing
diameters, chamfers and holes decide where the pressure acts.

## Example 3: a flange under bending, two methods side by side

Sample “Flange cover with a circle of 8 × M6 and a tube under bending
moment”, file
`samples/flange-circle.bjc`: a 22 mm steel flange at the end of a tube,
bolted with eight M6 bolts to a 24 mm aluminium blind flange. The tube
bends the joint with 2.4 kN·m.

**Step 1: rigid-body mechanics.** Load and calculate. The load spreads
linearly over the bolt circle: S-1 takes 6 667 N, S-5 opposite is pressed
by the same amount, and S-3 and S-7 on the neutral axis take nothing. All
5 checks pass. The tightest are yield in service (S_F = 1.08) and the
surface pressure on the aluminium (S_p = 1.19). There is no transverse
load, so R12 does not apply.

**Step 2: finite elements, coarse and fine.** The section
**Finite elements** of this sample holds the blind flange at its rim and
applies the moment at the end of the tube. This is where you model your
own design: where is the part really held, and where does the load really
come in?

| Quantity | rigid | FE coarse | FE fine |
| --- | ---: | ---: | ---: |
| F_A at S-1 | 6 667 N | 4 257 N | 4 333 N |
| F_A at S-3 | 0 N | 1 365 N | 1 406 N |
| Plate resilience δ_P (Part 1: 1.423) | | 1.906 | 1.829 · 10⁻⁶ mm/N |
| Share of the interface lifted off under load | | 53 % | 53 % |
| Safety against yield S_F | 1.08 | 1.13 | 1.13 |

The flanges deform. The bolt circle does not stay flat, the bolts on the
tension side carry about a third less than with rigid flanges, and the
bolts on the neutral axis join in. Here rigid-body mechanics errs on the
safe side. The lifted share of the interface looks large because about a
third of it is open between the bolts already under preload: the pressure
does not reach that far. Only the load, though, opens another 30 %, while it
closes about 10 % on the compressed side.
That is why the verdict turns amber here although every safety margin holds.
The residual clamp load stays positive at each bolt, lowest at S-1 with
5.9 kN, so the bolts do keep the flanges together. Whether the gap matters
depends on the job: a seal in that place would leak.

From the coarse to the fine mesh, the force of the most loaded bolt S-1
changes by 2 %, those of the lighter loaded bolts by up to 5 %. The
plate resilience of the model changes by 4 % and lies 29 to 34 % above the
value of Part 1. The model takes it from free plates with the distributing
coupling and, in this tapped joint, counts the deformation of the base
body around the engaged thread among the plates. Part 1 puts that region
into the bolt with l_M, so the bolt of the model leaves l_M out; the sum
δ_S + δ_P is what compares. Settle that before you sign the report: softer
plates hand the bolt a larger share of the load. Here the additional bolt
force stays small all the same, 242 N in the model against 1 476 N in the
rigid-body verification with n = 1.

**What you can rely on.** The bolts pass on both routes, and the model
confirms that rigid-body mechanics does not underestimate their forces. Only
the finite element result shows the partial opening. So that is the one to
report, with the rigid-body values as the control and a sentence on why the
opening is acceptable. Had it gone the other way, with the model's bolts
carrying more than the rigid ones, the verification with the model's
forces would apply.

## Comparing variants overnight

A thicker flange or a wider bolt circle: let the computer try them while you
sleep.

1. Enter the joint, check it and save it.
2. Open **Series of variants**, choose what changes and set the range. The curve
   from the model calculation is there at once and shows where a closer look pays
   off.
3. Narrow the range to that part, tick **FEM batch calculation** and press
   **Add to batch**.
4. Press **Start** in the batch window and leave the program open.
5. Next morning, click any line of the series and then **Series of variants** for
   the same curve with FE results.

Ideas that differ in more than one value go into the batch one by one: change the
input, choose **File → Add to batch** and name the file after what is different.
If a line says "input error", rest the pointer on it to read why. When the batch
is done, the variants that fall short are at the top, each with the check that
holds it back.

The coarse mesh is enough to sort the ideas. Save the fine one for the few that
are left.

## Before you sign the report

- No red rows. Every amber row understood, and either fixed or accepted on
  purpose.
- Friction coefficients, α_A and f_Z each have a source.
- The load distribution fits the parts. Rigid-body mechanics is enough for
  stiff parts; thin flanges, soft materials, lifting off and bolts with very
  different loads call for the finite element calculation as well.
- If the finite element calculation ran: coarse and fine mesh compared, and
  the resiliences of the model set against those of Part 1. For the plates
  the model lies about 10 to 20 % above Part 1 with through bolts, often
  much more in tapped joints, where it counts the deformation around the
  engaged thread as well; there the bolt of the model lacks l_M, and the
  sum δ_S + δ_P stays close to Part 1. The additional bolt force depends
  on it; the rigid-body verification uses Part 1.
- If the bolt loads come from the finite element model alone, you have read
  the chapter "Confirmation of the FE analysis". The program checks the
  equilibrium, repeats the run on the other mesh and solves a simplified case
  that Part 1 covers too. Wait for these runs before you export the report.
  If one of them fails or is missing, the verdict stays amber and the model
  needs backing from elsewhere. Critical joints belong on a test rig.
- The notes below the results read. They list every assumption the result
  rests on.

## Limits

BoltJointCheck calculates elastically and for small deformations. Where the
model of Part 1 ends, for example once a joint starts to lift off, VDI 2230
Part 2, Section 7, still allows finite elements. The program then verifies
the bolt with the loads of that calculation. Part 1 offers no control there,
so the evidence in "Confirmation of the FE analysis" takes its place. Once the
load opens more than 2 % of the interface, the verdict stays amber all the
same. [Calculations and their limits](calculations.en.md) describes what each
method covers and what it leaves out.
