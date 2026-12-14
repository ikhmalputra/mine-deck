# J2.2 · The desk study inside the licence, and H17: plan

Status: built, 14 December 2026. The field plan CSV is not limited to the area: that CSV is for
step 1's spot, not for the licence grid.

## The gap

Step 1 picks the ground. The next field step (J3) assumes that the company samples soil over the
whole licence. On the sample district that is about 1,600 samples, on lines 150 m apart. But the
company has information before any sample is taken: the shear zones on the geology map, the rock
units and the airborne magnetics. JOURNEY.md J2 asks: "Inside our licence, where should the
first field work go?" Demo row J2.2 is missing, and no proof scores the step.

## What exists

The Discovery overlay (E5, `crates/app/src/discovery.rs`) already scores every cell on six
layers:
- soil gold;
- arsenic;
- closeness to a mapped shear;
- rock;
- magnetic low;
- IP.

Three of these layers need no field work: the shear, the rock and the magnetics. Nothing
scores those three alone, before the soil comes in.

## The change

1. **The desk score.** It is the E5 overlay with only the desk layers (shear, rock, magnetic
   low) at their current weights. The forest reserve stays at zero.
2. **The recon plan.** The first soil lines cover the licence's top-scoring 30% by area. The
   deck also gives the number of samples on the J3 spacing (150 m by 50 m).
3. **The answer on the Discovery page,** before the soil result: "Sample here first: N soil
   samples over the 30% of the licence the desk study ranks highest: near the mapped shears, on
   favourable rock, and on the magnetic lows." The map shows the area as a layer, and the field
   plan CSV can be limited to it.
4. **A company's own licence** has no district map. The page then says which desk data to load
   (the JMG geology and structure map, and airborne magnetics) instead of scoring flat layers.
5. **Cost.** The plan shows a cost only if a public lab fee schedule gives a cost a soil sample.
   Otherwise it shows the count alone.

## H17 · Does the desk study point at the gold?

This proof is frozen before it runs, like H8 to H16, with no pass mark. It uses the 200 sample
districts and reports these things:

- The share of gold districts whose true shoot footprint falls in the desk score's top 30%
  (Wilson band).
- The same share for a random 30% of the licence, which is the base rate.
- The share of barren districts that the desk score would send to a barren shear: the decoy
  rate.
- The soil samples that the plan saves, against the whole-licence grid.

The districts share these things with the deck:
- every shear is mapped (barren shears are the decoys);
- the rock map is true;
- the magnetics carry the shoots' own low.

So H17 is an upper bound on what a real desk study gets, and the page says so.

## Tests

1. The desk score uses only the desk layers. Changing the soil does not move it.
2. The recon area is the top 30% by area, outside the reserve. The sample count follows the
   spacing.
3. Without a district map, the page asks for the desk data and does not rank.
4. The H17 pre-registration is unchanged. The replay test gives the pinned result.
5. Demo row J2.2 shows its text on the Discovery page.

Cut each rule and see its test fail.

## Not in this slice

- **Imagery scars from E31.** The licence window fetch is a download, and it needs its own OK.
- **Old workings.**
- **The rare-earth desk study.** It would use granite, slope and thorium.

## Size

M, about the size of H12. The Discovery page is the spatial centre, so the layer and the answer
need a look at 1440 by 900.
