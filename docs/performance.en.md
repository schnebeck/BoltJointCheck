# Run time of large FE models

*Deutsche Fassung: [performance.md](performance.md)*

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

## Speed test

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
