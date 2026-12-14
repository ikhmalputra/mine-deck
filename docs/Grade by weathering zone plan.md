# E42 · The vein domain within each weathering zone, and H19: plan

Status: built, 14 December 2026. H19 result: worse than the vein domain; the default stays the vein domain (fixtures/zoned/result.json).

## The gap

H18 found that the deck's gold leans +3% high, and that density is not the cause. A check on
H18's 87 districts, with the default model (the vein domain, E42), shows where the excess is:

| True zone | The model's gold ÷ true gold | False ore blocks | …above every shoot's top |
| --- | --- | --- | --- |
| Oxide | 2.56 | 2,677 | 2,171 (81%) |
| Transition | 1.20 | 744 | 302 |
| Fresh | 0.98 | 3,387 | 15 |

The fresh rock is nearly right. In oxide rock the model gives more than twice the true gold.
Most of the false oxide ore lies above the top of every ore shoot, where there is no gold.

The cause is in `project::vein`. It kriges the vein's share of each block from all composites
together. Above a shoot, that share carries up from the vein below. A share of about 0.15
times the vein grade makes a block ore. There are about 30,000 oxide composites, and they are
low, but nothing keeps the oxide blocks to them.

This matters more than the +3% suggests. A pit mines the oxide first, so the first years of
step 5's schedule hold the most false gold, and those years weigh most in the NPV.

## What exists

- Every assay interval has a `domain` code (OX, TR or FR) in the sample. A company's assays
  may have it.
- J6.5 already gives each block a domain: the nearest hole's interval at the block's height
  (`Project::density_by_domain`).
- `project::krige` estimates only the blocks its mask allows. `project::vein` runs the whole
  vein domain on one set of composites.
- H8, H15 and H18 score the default model (`p.model()`). H13 and H14 pin their own method.

## The change

1. **Each composite takes a zone.** A composite takes the domain of the interval at its
   middle. shortcut: composites that cross a zone boundary are not split.
2. **Each block takes a zone.** This uses the rule J6.5 already has, moved into one function
   that density and estimation share.
3. **A new method, "the vein domain within each weathering zone".** For each zone it runs the
   existing vein domain on that zone's composites, for that zone's blocks only. The
   variograms are fitted once on all composites, because the transition zone (20 m thick) has
   too few pairs for its own.
4. **No domain codes: the vein domain as now.**
5. **The Exploration page** shows the new method as a choice. The default stays the vein
   domain, so no proof moves.
6. **After H19, the default is your choice**, as with H14. If you make the zoned method the
   default, H15 and H18 name the plain vein domain in their scorers. They froze "the
   Exploration page's model at its defaults", which was the plain vein domain then. H8 gets a
   fifth run, as it did when the vein domain became the default.

## H19 · Does each zone's own estimate stop the false oxide gold?

H19 is frozen before it runs. It has no pass mark. It uses H18's districts, H18's truth (true
gold at each zone's true density) and the core density table loaded. It compares two arms:

- **vein:** the vein domain, as now;
- **zoned:** the vein domain within each weathering zone.

It reports:

- the median of the model's oxide gold ÷ true oxide gold, in each arm (the headline);
- the same for transition and fresh;
- the median error and lean of the P50 of contained gold;
- how often the P10 to P90 range holds the truth, with Wilson bands.

## Where it can break

- **Gold lost at a boundary.** A block near the base of the weathering can find too few of
  its own zone's composites, and so stay unestimated. H19's fresh and transition ratios will
  show that.
- **Shoots that do reach the oxide.** The model can then estimate oxide ore only from oxide
  composites. If those are few, the real oxide ore is missed. H19 counts it in the oxide
  ratio.
- **It passes only because the sample was built that way.** The sample's shoots start at a
  depth that does not depend on the weathering. The zone boundary helps because the samples
  above a shoot are oxide, not because the truth was cut at the boundary. H19's rules will
  state this as a shared assumption.
- **Classes move.** Each zone's own kriging changes the variance and the search pass, so
  Measured, Indicated and Inferred change in the zoned arm. The class proofs keep their
  pinned method.

## Not in this plan

- A contact plot to choose a hard or soft boundary for each zone. The plan uses a hard
  boundary everywhere and lets H19 judge it.
- Zones for plain kriging and inverse distance.
- Splitting composites at zone boundaries.

## Tests and cuts

- An engine test: a block above a shoot, with only low oxide composites in its zone, is not
  ore in the zoned arm.
- An app test: without domain codes, the zoned method gives the plain vein domain's grades.
- The frozen replays of H8, H13 to H18 give their pinned results.
- Each rule is cut once, and its test must fail.
