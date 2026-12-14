# H16 · Is the test-work planner right? Plan

Status: plan, 14 December 2026. Waiting for Ikhmal's OK. No code is changed.

## The question

The test-work planner (E43) tells step 4 which lab test to run, on how many samples. It also
sets step 5's range. Nothing yet checks its advice against a known answer. H16 asks two
questions on the sample districts:

1. When the deck runs the diagnostic leaches that the planner asks for, does the build-or-route
   choice get better?
2. Is the gain about as large as the planner said it would be?

The method is the same as H8 and H12 to H15:
- write the rules down and freeze them, with a hash, before the first run;
- run once on the 200 districts;
- pin the result and show it under "How we know", whatever it is.

There is no pass mark.

## What the districts get

The districts hold no metallurgy now. H16 adds a hidden "true ore" to each district for each
ore type (oxide, transition, fresh). It is drawn on its own random stream, so no other proof
changes. The ranges come from the four Pahang gold mines in the route back-test, so the truth is
not the deck's own assumed profile:

- **Gold in sulphides and carbonates:**
  - fresh rock: uniform from 5% to 85% (from Raub to Selinsing);
  - oxide: 5%;
  - transition: halfway between the two.
  - Carbonates hold one fifth of it.
- **Preg-robbing (PRI):** three districts in four have a median of 0.2 (lognormal, sigma 0.5).
  One in four is carbonaceous, uniform from 0.8 to 1.6 (as at Penjom). Preg-robbed gold is
  5% × PRI of the gold.
- **Silicate-locked gold:** uniform from 2% to 8%. Direct cyanide gets the rest.
- **Gravity gold (GRG):** uniform from 10% to 50%, the same in each ore type.

A lab diagnostic leach on one composite returns its ore type's true shares with sample spread.
The spread is ±8 points (one standard deviation) on the refractory share, scaled to sum to
100%.

**What the truth shares with the deck:**
- the route recovery model (E17);
- the route costs;
- the pit;
- the cash flow.

So H16 tests the planner's sampling and value logic under a known recovery model. It does not
test that model; proof B (the Pahang back-test) covers the model.

## The arms

The districts used are the H13 ones: those with at least 3 holes and a deposit at the cut-off.
On each, the deck chooses the action with the highest mean value across its futures: build
one of the routes, or walk away.

| Arm | Lab tests |
| --- | --- |
| none | No `ore_tests`: the assumed profile |
| deck | The planner's sample count for the diagnostic leach, split by ore type. It is 0 if the leach does not pay. |
| rule | 3 diagnostic leaches for each ore type. This is the scoping rule in the research notes (2 to 5 composites for each domain). |

Only the diagnostic leach is scored. The `grg` and `pri` columns stay empty, so those two tests
are not proven by H16.

## What is reported

- **Realised gain:** for the deck and the rule, the true NPV of the action after the tests, less
  the action before them, less the test cost. It is the mean over the districts used, with a
  90% bootstrap band. The true NPV is the base case (base pit, base price) at the true
  recovery of the chosen route. Walking away is worth 0.
- **Forecast against realised:** the planner's mean forecast for its leaches, against the
  deck's mean realised gain, as a ratio.
- **Right action:** the share of districts where the action matches the true best one, in each
  arm.
- **Districts where no test pays:** how many there are, and the realised gain the rule arm gets
  on them.

## What gets built

1. The true ore and the lab leach go in the district engine (E45). This adds no new engine
   module.
2. A frozen `crates/app/fixtures/testwork/preregistration.json` with its hash, a pinned
   `result.json`, and a slow replay test (ignored by default, like H12 to H15).
3. A "How we know" page, `/engines/test-work`, and demo row H16.
4. The Test work plan card links to it. Its "not yet proven" line changes to the result.

## Tests

1. The true ore is the same for a seed every time. Its shares stay in range and sum to 100%.
2. Lab leaches on many composites average to the truth.
3. The replay test gives the pinned result.
4. Demo row H16 shows its heading on `/engines/test-work`.

Cut each rule and see its test fail.

## Size and limits

- **Size:** L, about the size of H13.
- **Run time:** the slow test takes a few minutes in release.
- **Limits:**
  - the truth uses the deck's own recovery model;
  - only the leach is scored;
  - one plant treats the blend of ore types;
  - the ore-type shares come from the assays, not the true pit.
