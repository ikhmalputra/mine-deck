# J6.5 · Density by weathering zone, and H18: plan

Status: built, 14 December 2026. H18 result: the densities are right, but the range of gold does not improve (fixtures/density/result.json).

## The gap

Every tonne in the deck uses one dry bulk density, 2.6 ± 0.08 t/m³:
- the Exploration estimate and its 500 realisations (`exploration.rs:43`);
- step 5's run (`processing.rs:341`, written as 2.6);
- the pit design (`processing::DENSITY`).

Weathered oxide rock is much lighter than fresh rock. In Malaysian gold deposits the first ore
mined is usually oxide. One density for all of it overstates the oxide tonnes and the gold in
them. The decision pack already lists this as an open gap (`pack.rs:17`). Demo row J6.5 is
missing.

## What exists

- The assays carry a `domain` column: OX, TR or FR. The sample district writes it from the
  depth of weathering (`sample.rs:463`). The test-work planner reads it (`testwork::ore_types`).
- The Monte Carlo draws one density for each realisation and applies it to every block
  (`estimate::monte_carlo`).
- The pit gives every block the same tonnes (`processing::design_pit`).
- The H8, H13, H14 and H15 proofs froze "density 2.6 ± 0.08 t/m³" in their rules.

## The change

1. **A `density` table.** Its columns are hole_id, from, to and density: core pieces weighed
   in air and in water. The deck takes the mean and its spread for each domain.
2. **Each block's domain.** A block takes the domain of the nearest assay interval that has one.
   Without a `domain` column, every block is one domain, as now.
3. **The Monte Carlo** draws each domain's density in each realisation: the measured mean, with
   the spread of that mean. The pit and step 5 use the same block densities.
4. **No `density` table: one density, as now, and the gap is named.** Step 3 says the oxide
   tonnes may be too high. It says the next test is density on core in each domain, with the
   number of pieces. The deck does not invent a lighter oxide value without a source.
5. **The sample district.** Each domain gets a true density from its own random stream, so no
   other proof moves. The sample then loads a `density` table: 1 core piece in 10, with
   measurement noise. The demo's steps 3 and 5 change. The 200 scored districts of H8, H13, H14
   and H15 do not get the table. Their frozen rules (2.6 t/m³) and pinned results stay as they
   are.

## H18 · Does density by domain make the range honest?

This proof is frozen before it runs, with no pass mark. It uses the 200 sample districts with
their true densities, and the gold districts with at least 3 holes (H13's rule). It reports:

- how often the P10 to P90 range of contained gold holds the truth, with one density of 2.6 and
  with density by domain from the core pieces (Wilson bands);
- the median error of the P50 in each arm.

The truth is the true gold at or above cut-off on each model's own blocks, at the true density
of each block's true domain.

## The choice in this plan: where the true densities come from

The simulated truth needs a density range for each domain that a reader can trust.

- **Option A (recommended): Monument Mining's Selinsing technical report** (Snowden, filed
  31 January 2019). It is a public PDF of 15.8 MB from monumentmining.com. It reports the
  densities by oxidation domain for a Pahang gold mine. Reading it is a download, so it needs
  Ikhmal's OK.
- **Option B: published ranges only.** The deck would use textbook ranges for saprolite,
  transition and fresh rock, cited from web pages. They would not be Malaysian.

The real deck never uses these values for a company's tonnes. Only the sample district's hidden
truth uses them.

## Tests

1. The `density` table gives each domain its mean, and a block takes its nearest interval's
   domain.
2. The realisations use each block's density: an all-oxide model at 1.8 has 1.8 / 2.6 of the
   tonnes it had before.
3. The pit and step 5 use the same block densities as Exploration.
4. Without a `density` table, every number is as now, and step 3 names the gap.
5. H8, H13, H14 and H15 replay to their pinned results.
6. The H18 pre-registration is unchanged. The replay gives the pinned result.
7. Demo row J6.5 shows its text on the Exploration page.

Cut each rule and see its test fail. Look at the Exploration page and the deck at 1440 by 900.

## Size

M to L. The density reaches three engines: the estimate, the Monte Carlo and the pit.
