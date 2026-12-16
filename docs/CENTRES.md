# The four centres

The deck is organised around four centres. Each one is a screen you work in, not a list of
tiles. They share one project (one set of tables) and one set of Monte Carlo realisations, so a
change in one centre moves the others: fix an assay in the Data centre and the targets, the
estimate and the NPV all update.

| Centre | The question it answers | Plan stages | Engines |
| --- | --- | --- | --- |
| **Discovery** | Where is the gold, how sure are we, and where should the next sample go? | 2 Explore | E5, E6, E7, E8, E32, E33, E34 |
| **Data** | Can we trust the data, and can we shape it the way we need? | 1 Evidence | E1, E2, E3, E4, E11 |
| **Exploration** | What do the holes show, how much gold is there, with what range, and where do we drill next? | 3 Prove, 4 Choose | E9, E10, E12, E13 |
| **Processing** | Which route does the ore call for, how much gold or rare-earth oxide comes out, at what power, reagent, water and waste cost, and is it worth it? | 6 Process, 7 Value | E16–E24 |
| **Operations** | Is the mine delivering, is the state paid, is the land coming back? | 8 Operate, 9 Collect, 10 Close | E25–E31 |

The fifth centre has started. Stage 8 and the closure bill are on the Operations page. Stages 9
and 10 have four question pages, linked from it (see *Operations questions* below).

## What each centre lets you do

### The Deck (`/`)

Until you load data, the Deck is one real place (`place.rs`): the spot to test next, with its
latitude and longitude, its distance from a listed gold site, a close-up map with state names and
a peninsula inset, how far to trust it, and the field plan. It shows no ounces and no value,
because nothing has been sampled there. The five steps appear on the sample district and as soon
as you load any table.

The server holds two projects (`Desk` in `project.rs`): the company's own, which starts empty, and
the sample district. **Try the sample district** opens the sample, with its banner; **Back to your
company** closes it. Every import goes to the company's project, so
no sample table mixes into a company's answers. **Start a new company** (Data centre) clears the
company's project only.

### Discovery centre (`/discovery`)

Discovery and Exploration share one screen (`space.rs`, drawn by `space.js`): the answer and how
far to trust it on the left, numbered tools that each say what they do, one 3-D scene on the
right, and the proof below under "How we know". The scene draws; every number comes from the Rust
engines. A label on the scene says whether the data are real, sample or yours. Discovery has two
places, kept apart because the sample district is simulated and is not on the map of Malaysia.

**Click any spot** on either place (`spot.rs`, `/discovery/spot`) for a card: why it ranks as it
does and what to do there. On the map the reasons are what each feature does to the odds against
average peninsula ground. On the tenement they are what each clue adds to the score; they add up
to the mean score. The card also says what the drilling found within 300 m. Where the deposit
model lies within 150 m, "Go underground" dives into Exploration at that spot, with a way back.

**All Malaysia** (`peninsula.rs`, engine `learn.rs`, data from `/discovery/peninsula.json`). It
opens north up on the Peninsula, Sarawak and Sabah together, as a flat
map with state borders, state names and a latitude and longitude grid (Natural Earth, orientation
only; `states.rs` names the state of a spot). Colour is the model's rank. On it are the place to
test first, numbered leads and known sites. Drag moves the map and scroll zooms at the pointer.
The tools narrow the lit ground to the best share (and count the hidden sites it holds), jump to
the Peninsula or to Sabah and Sarawak, colour by how much the 40 refits disagree, and download a
field plan (CSV, GPX). The colours are smoothed for the eye; hover reads the cell's own numbers. Every input is public
and real: 20 known gold mines and prospects on the Peninsula (USGS 2024 Indo-Pacific compilation
and MRDS), Copernicus 90 m terrain, the world geology map and the Bentong–Raub suture traced from a
published map, on 42,431 cells of 2.8 km over all
Malaysia (sources in `crates/app/data/SOURCES.md`, rebuilt by `tools/peninsula/`). Sabah and
Sarawak are scored but not trained on.

- E5 learned: L2-regularised logistic regression (Newton/IRLS) with balanced weights, fitted
  to where gold is known.
- The honest test: nearby sites are grouped (25 km), each group is hidden in turn with a 25 km
  buffer, and the hidden sites are ranked among all the ground. The page shows how many land in
  the best 10% and 20% against guessing, the median rank, the capture curve and each site.
- The spread: 40 refits on resampled site groups.
- Two open clues (distance to the suture, north–south grain of the ground) passed a mark fixed
  before the run: 8 of 20 hidden sites in the best 20%, up from 5. That is exactly the mark, and
  with the line moved by its 10 km error the count runs from 6 to 10, so trust stays low
  (`research_notes/Gold and REE prospectivity models/open_clues_test.md`).
- What it learned, as odds per feature; new leads (best ground 20 km from any listed site).
- What limits it, said plainly: world-scale geology, gaps in the global magnetic grid over the
  Central Belt (so magnetics is left out), no public geochemistry, and no open rare-earth
  deposit list for Malaysia. JMG's 1:500,000 geology, airborne geophysics, stream-sediment
  geochemistry and mineral occurrence records are what would lift it; the engine retrains on
  them unchanged.

**Tenement** (`?place=tenement`, `discovery.rs`, data from `/discovery/scene.json`). The
headline names the strongest target no hole has tested. The tools:

- Set the weight of each clue (soil gold, arsenic, shear, rock, magnetic low, IP), how unsure you
  are of the weights, and the share of ground that counts as a target. Keep out the forest reserve.
- Colour the ground by the chance of a target, the score, the doubt or one clue.
- Play the engine's 200 weight draws; after the last one the counts equal its chance-of-a-target
  map cell for cell (a test checks this; ties break on cell index in both).
- Show or hide targets, where to sample next (E7 screening rule), collars, shears and soil samples.

Targets are at least 400 m apart, marked drilled or untested. The tables and the regolith card
are under "How we know".

**Field plan for crews and rigs** (`/discovery/fleet`, `fleet_page.rs`): E7's next soil samples
and holes on up to four undrilled targets, shared out among the crews and rigs you set, each with
its day, start time, walk and minutes. CSV and GPX per unit, only once a permit number and the
approving geologist are typed in. Rig cards say how many anchors to set and the torque each must
reach.

- **E8 fleet planner** (`fleet.rs`): the first unit free takes the most value per minute, then one
  job at a time moves while the value-weighted finish falls. Exact with no walking (Smith's rule);
  with walking, one crew and seven jobs, tested within 10% of the best order. Limits: straight
  lines at assumed speeds, no terrain; value is E7's screening score, not EVSI; refusal risk is
  the same for every hole; no catchment or Orang Asli layer; the permit number is not checked or
  stored; the older step-1 and step-3 field plans are not gated by it.
- **E32 auger rig simulator** (`rig.rs`): a seeded, hidden regolith profile drilled second by
  second. Limits: no measured log exists, so every coefficient is assumed until contractor holes
  calibrate it. On the plan's own torque figures the 10 m rig (4 kN·m) usually stalls well short
  of 10 m.
- **E33 anchor capacity** (`rig.rs`): torque × K (Hoyt and Clemence 1989; K from Perko 2009),
  with enough anchors that plate bearing (Nc = 9) also holds twice the pull-back. Limits: no load
  test is reproduced; shaft size, helix size and clay strength are assumed; published K is to be
  replaced by a site pull test.
- **E34 MWD lithology and refusal** (`mwd.rs`): a random forest over penetration rate, torque,
  thrust, rpm, vibration and depth. On 30 synthetic holes it never saw it names 95% of samples,
  but only 48% of the saprock that warns of refusal. Limits: the score measures the simulator's
  assumed noise, not real ground; a corestone gives no warning; one rig size only; it advises no
  crew yet.

**A rig hole streams** (`/discovery/mwd`, `mwd_page.rs`, demo row J5.5): the plan's top-ranked
hole, drilled by E32 on the 10 m rig with a seed from its station ID. A strip log replays the four
sensor channels and E34's reading by depth, then reveals the debrief. The page says why the hole
stopped. On this rig, all 200 simulated holes stop on torque before 10 m: friction on the flights
in saprolite, or a corestone that stalls the head within one second. So E34 names the material
(about 97% of seconds on 10 m rig holes) but cannot warn of the stop.

### Data centre (`/data`)

The centre opens on its lab stream in 3-D (`data3d.js`, data from `/data/scene.json`): every
assay in place down its hole, replayed batch by batch in the order the lab reported them. Beside
it the standards (as SD from their certified value) and blanks (as multiples of detection) plot
as they arrive. A batch fails if a standard reads beyond the failure limit or a blank is
contaminated, and warns on a standard beyond the warning limit or four in a row on one side.
Failed batches light up the samples they touch; the story gives the reason and the share of
the gold (gram-metres) that rests on them, and "hold back failed batches" removes them. Click a
sample for its interval, grade, batch and verdict.

The other tabs:

- See every table, page through it, filter it (=, ≠, >, ≥, <, ≤, contains, empty, not a number)
  and sort by any column.
- Double-click a cell to fix it.
- Replace below-detection values (`<0.005`) with half the limit, top-cut outliers, derive a
  column (×, ÷, +, −, log₁₀ against a column or a number), rename or remove columns, delete the
  filtered rows, join two tables on a key, remove a table.
- Statistics (count, mean, SD, median, quartiles, P97.5), a histogram (log scale when skewed),
  and a scatter of any two columns with Pearson r.
- QA/QC (E3): control charts for each certified standard, blanks against a multiple of the
  detection limit, field duplicates by HARD, and a list of batches to act on. Limits are inputs.
- Project latitude and longitude (GDM2000, decimal or EPSG packed DMS) to the Pahang Grid
  (EPSG:3379, Cassini–Soldner) with E4, adding `pg_east` and `pg_north`.
- Import CSV (upload or paste; new table, replace or append) and export any table.
- Every change goes into a SHA-256 hash-chained log, the E1 construction, verified on screen.
- Save the project to one file and open it again (E11 block store, under Import and export): every
  table, the change log, planned holes, and the kriged and inverse-distance block models, one
  column per quantity (grade, kriging variance, search pass), with E9's 500 realisations at the
  default cut-off and density. A file is refused if its SHA-256 checksum, its change-log chain or
  a table's row widths do not hold. On opening, the block models are estimated again from the
  tables; if they differ from the saved ones (the engines have changed), the screen says so.
  Limits: the checksum catches damage and casual edits, not a forger, who can recompute it;
  realisations at your own settings are not stored (they follow from the model and a fixed seed);
  a block model that no longer matches is not shown, and the next save replaces it; no
  sub-blocks, chunks, partial updates or domain, geomet and class columns; no simulated block
  grades (E10 does not make them yet); files up to 200 MB.

### Exploration centre (`/exploration`)

Until the company loads drill holes or assays, the centre says "No drill holes yet" and what to
load. Under "How we know", `/exploration?proof=selinsing` opens real holes (`holes.rs`): the holes
Monument Mining drilled at Buffalo Reef, Selinsing, in 2025 and 2026, in 3-D where its releases
put them, with each gold hit coloured by grade, the company's planned holes drawn faintly, and a
small map. It shows no total of ounces, because the older holes' positions are not in those
releases. The page says which positions it changed or could not read.
Under the holes is the ground from Copernicus DEM (2011–2015), with contour lines every 10 m,
wearing a Sentinel-2 picture of 7 April 2026. Pits dug after 2015 show in the picture but not in
the shape. The holes and gold are drawn through the ground. `tools/selinsing/terrain.py` cuts the
shape and `tools/selinsing/picture.py` cuts the picture.

On that screen a click on a hole flies to it and lists its gold by depth, grade and release. A
100 m cut across the drilled line shows its holes and gold from the side. Gold can be narrowed by
grade or by the release that announced it, with a replay of the three releases. Buttons look from
above, from the side or from the start; switches hide the picture, contour lines and planned holes. The engine test stays at
`/exploration/replay`.

The 3-D view below is for your own holes, and for the sample district. Your collars are in local metres with no grid reference, so the 3-D
view is not pinned to a map.

The 3-D screen leads with the contained gold in words: the middle (P50) of the 500 realisations, with
P90 and P10, or "too few holes" under three. Data come from `/exploration/scene.json`
(`scene.rs`). The gold is drawn as smooth shells at the cut-off, 1.5 and 2 g/t; the smoothing is
for the eye only, and hover reads the block's own grade. The tools:

- Choose the lowest grade worth mining (slider or the bars of gold left at each grade) and the
  estimator (kriging or inverse distance).
- Show or hide the gold, holes, ground, the spot to drill next and the kriging search ellipsoid.
- Cut a slice across strike; drag it in the picture. The cross-section below shows the same slab.
- Plan a hole: drag its label over the ground, click the ground or type collar, azimuth, dip and length, see what the model says
  it will cut and how far it is from data, and add it to the `planned_holes` table for export.
  The prediction follows the drag. The blue marker is E7's spot with the most gold at stake.

Under "How we know" (and a link to the Selinsing replay at `/exploration/replay`):

- A cross-section across strike with traces, assays, blocks and the ground surface.
- Significant intercepts for every hole at a chosen cut-off, ranked by gram-metres.
- A block model: 2 m composites, 20 × 20 × 10 m blocks, up to 12 composites, by E10 ordinary
  block kriging (2 × 2 × 2 discretisation) or by inverse distance squared within 55 m for
  comparison. Kriging takes at most 8 composites from one hole and searches in two passes: the
  fitted 3-D ellipsoid (same volume as IDW's sphere, composites from at least two holes), then
  one twice as large and never narrower than IDW's sphere. Every block IDW reaches is kriged;
  tonnes and grade are reported by pass, so the pass-2 tonnes (wider-spaced data) show where to
  drill next.
- Directional variograms and a 3-D anisotropic model. The plane of the mineralisation is found
  from the top-quartile composites (smallest principal component: strike and dip); the major axis
  is found by a rake rose in that plane. Experimental variograms along the major, semi-major and
  minor (thickness) axes (±22.5° cones) are drawn with the spherical model; nugget and sill come
  from the omnidirectional fit (Cressie weights), ranges per axis.
- Leave-one-hole-out cross-validation of kriging against IDW: correlation, RMSE, mean error and
  slope of truth on estimate. On the demo the fitted plane is 047°/61° (truth 048°/60°) and
  kriging scores correlation 0.61, RMSE 0.95 g/t, slope 1.02 against IDW's −0.04 and 1.46 g/t.
- Grade–tonnage table, and the E9 volumetric Monte Carlo of density, volume and mean grade
  (bootstrap), giving tonnes, grade and ounces at P90, P50 and P10.

At the top of "How we know", two cards:

- **Resource classes** (E12, `/exploration/classes`): each kriged block above the cut-off is
  Measured, Indicated or Inferred (UNFC 221, 222, 223) by its slope of regression and how many
  holes lie within a distance of it (to start: 3 within 35 m, 2 within 60 m, 1 within 100 m). A block reached only by the second search pass is at best Inferred. The
  starting thresholds are assumptions; PMC's geologists save their own, and the journey's step 3
  uses them. No Ore Reserve is shown: that needs at least a pre-feasibility study.
- **Method** (E13, `/exploration/method`): hard screens first (no rare-earth mining in a
  permanent forest reserve; no in-situ leaching without a proven confining floor and stable
  slopes), then AHP weights (refused at a consistency ratio of 0.10 or more) and TOPSIS in 1,000
  Monte Carlo runs: how often each method ranks first, and how that moves when one criterion
  counts double. Gold ranks the routes E17 leaves in and never overrides its pick; if PMC's own
  weights point elsewhere, step 4 says so and loses a level of confidence.

Limits of E12 and E13:

- The deck proposes classes. Only a Competent Person classifies for public reporting.
- E12 does not test the prospects for eventual economic extraction, use simulation spread (there
  is no simulation yet) or smooth blocks into domains. Rare earths are not classified: their
  estimate is a bootstrap of auger holes, with no block model.
- UNFC codes are from the CRIRSCO to UNFC bridging document of 1 May 2015, matching GSEU's 2024
  training notes. The 2025 update has not been read (unece.org refuses automated fetches).
- AHP reproduces Saaty's (2008) drinks example. The TOPSIS case is Hwang and Yoon's fighter
  example quoted from memory, checked against an independent calculation, not against the book.
- The rare-earth methods' costs, recoveries and harm scores, and every weight until PMC's
  workshop, are assumptions. The screens rest on a ministerial statement and on reviews, not on
  the text of a regulation, and set no slope angle or permeability limit.
- Open pit against underground is not compared: there are no underground costs.

### Processing centre (`/processing`)

Until the company loads holes or lab tests, the centre says "No test work yet" and what to test
first. Under "How we know", `/processing?proof=selinsing` opens the real Selinsing plant (`mine.rs`).
It names the route the Selinsing replay settles on (E17), the plant's last reported quarter and
its E28 metal-balance check, and the 2019 feasibility study's NPV and IRR as E24 recomputes them
from Table 22.3. It shows no plant balance, because Selinsing's grind and hardness are not
public. It ends with the data to ask PMC for. A tab or a setting opens the four tabs below.

Four tabs. The gold tab opens on the plant running (`goldsim.js`, data from
`/processing/gold.json`): ore through crusher and mill (Bond power, and the grind coarsening if
the tonnage outruns it), gravity, six carbon-in-leach tanks and elution to a gold room where
bars stack up. Each tank is well mixed: leachable gold dissolves at a first-order rate, the rest
passes to tailings, and dissolved gold loads onto carbon at k·(K·c − q) while carbon is pumped
from tank to tank against the slurry. E17 CIL kinetics solves the steady state directly (a 2n
linear system); the browser runs the same equations in time (semi-implicit) and settles on it,
then compares it with the leach recovery the balance assumes. Change feed, grade, cyanide,
carbon or carbon advance, or trigger a rich patch, a cyanide trip or a carbon-transfer stop, and
watch it pass through the tanks. The rate constants are assumptions (screening) until column and
bottle-roll testwork on the ore gives them.

The rare-earth tab opens on the separation plant running: a dynamic simulation of
the SX battery (`sxsim.js`, data from `/processing/sx.json`). Each stage is a mixer-settler with
a set hold-up; every step moves liquor and organic between stages (implicit Euler) and then
loads the organic to equilibrium with D = D₀·φ³, where φ is the free-extractant fraction. Start
it empty and it fills, the separation front travels along the battery, and it settles on the
steady state the E19 solver predicts (the screen says when it is within 1%, which cross-checks
the two). Move organic flow, scrub flow, acid strength, feed strength or hold-up, or swing the
feed by +30% of the heavy key, and watch the front move and the purities drift.

**Gold route selection.** Set the ore's oxide share, gold locked in sulphides, preg-robbing
index, gravity-recoverable gold, grade and whether cyanide is allowed on site, or load one of the
four Pahang mines. E17 screens and ranks six routes (heap leach, CIL, gravity + CIL, gravity +
RIL, flotation concentrate, flotation + oxidation) with the reason for each verdict. The
back-test runs live: given each mine's public description, the selector picks the route
Selinsing, Penjom, Raub and Bukit Ibam actually built (4 of 4 at US$3,600/oz). Because those
profiles are our reading of public descriptions, each pick is also tested on 1,000 plausible
profiles around it (oxide, sulphide and GRG ±15 points, PRI ±30%, grade ±25%, costs ±30%): it
holds in 94% (Penjom) to 100% (the other three). A tipping-point table sweeps each input with the
others held and shows the value at which the recommendation changes, and to what. A diagnostic
(sequential) leach can be entered in place of the reading: direct cyanide, carbon (preg-robbed),
HCl (carbonates), HNO₃ (sulphides) and residue. It sets the sulphide share and caps each route's
recovery at what its stages can reach (cyanide the free gold, carbon also the preg-robbed,
oxidation or a concentrate everything but the silicate-locked).

**Rare earths: front end and SX.** The feed comes from the `ree_auger` table (every element,
leachable share and thorium per 1 m interval) or is entered by hand. The clay resource is
length-weighted above a TREO cut-off, each hole standing for its square of the auger grid, with
500 bootstrap realisations over holes. E18 follows the clay through ammonium-sulfate desorption,
aluminium removal (23.27% REE loss at pH 5.4 by default, Minerals 12(5):554) and MREC
precipitation, element by element, with a loss waterfall that closes to rounding. The thorium
check against 1 Bq/g shows the share of the leach's thorium that may report to the MREC before it
becomes regulated. The MREC is carried to an after-tax NPV per realisation (each with its own
basket price), P90/P50/P10, CVaR and a break-even basket price. A tornado shows how far each
input (price, payability, leachable share, Al-removal loss, leach efficiency, cost, capital,
grade, discount rate) moves the NPV on its own, and a "what has to be true" table gives the value
each would need, alone, for NPV = 0, or says that no reachable value is enough on its own.

E19 designs a split (Nd/Pr, Ce/La, Pr/Ce, Sm/Nd, Dy/Tb, Ho/Y) by Fenske minimum stages and a
McCabe–Thiele staircase at a chosen multiple of minimum reflux, then runs the full countercurrent
battery stage by stage for all 15 elements (tridiagonal balance per element; with one element and
no scrub it equals Kremser). Distribution ratios follow the P507 ladder; organic-to-feed flow is a
plant input and the extraction level and scrub flow are chosen for the best group recovery. The
battery is then solved again with organic loading: each stage's D falls with the cube of the free
extractant (mass action for RE³⁺ and a dimeric acidic extractant), solved with the stage balances
by Newton's method (Broyden updates, continuation from a large capacity when needed), and the acid
strength and scrub flow are re-tuned for the loaded battery. The page shows the ideal and the
loaded split side by side and the organic flow needed to recover the ideal. Ce/La and Nd/Pr β are
sourced; the others are assumptions until measured: a table `sx_distribution` (element, d) of
shake-out results replaces them (unmeasured elements keep the ladder's ratio to the nearest
measured one, and the key pair's β follows the measured D).

**Iron, bauxite, tin, silica, monazite.** Pick the mineral, give the feed, and read the product,
whether it meets what its buyer needs, the mass balance of every stream, and a P90/P50/P10 NPV
(E24, price draws only) with a go / sample more / stop call. E22 runs each route as curves fitted
to testwork on one balance: iron ore through the Kuala Lipis plant's magnetic split or its Mozley
table tests; bauxite through a wash screen against the 30% fines limit for sea transport; tin
through gravity and then the amang split, where a magnet and a high-tension roll send each mineral
by what it is (magnetic or not, conductor or not); silica sand through deslime, spirals and
magnets against 150 ppm Fe₂O₃. Tin passes its monazite and xenotime to E21, which cracks them with
caustic soda, dissolves them in hydrochloric acid, removes thorium and hands the mixed rare-earth
solution to E19, which designs the split as it does for clay.

Limits of E21 and E22:

- The tin test is on Canadian flotation tailings and the silica test on Jordanian sandstone. No
  Malaysian test of either was found with a full balance.
- E21's 89% recovery (Steenkampskraal, from the thesis abstract) is what its stage efficiencies
  are set to, so it is not an independent check. Only the caustic route is modelled; uranium and
  the radioactive-residue licence are not.
- The Kuala Lipis paper prints its upgrade without saying points or relative; it is read as
  points of Fe₃O₄. One of the four Bukit Goh samples prints 40% fines where its own sieves give 35%.
- Mineral shares in alluvium and in concentrate, element shares of monazite and xenotime,
  separator efficiencies, bauxite chemistry by size, and every price, cost and royalty rate are
  assumptions.
- Ilmenite and zircon are paid on the mineral they hold, whatever the concentrate's grade.
- Bauxite moisture and the federal export gate for river sand are not modelled.
- NPV varies the price only: these routes do not yet take tonnes and grade from Exploration.

**Gold plant.**

- Feed from the Exploration estimate (kriged or IDW; P50 tonnes and grade at a cut-off) or
  entered by hand.
- A gold flowsheet: crush and grind, gravity, CIL leach, elution and electrowinning, gold room,
  cyanide detox and tailings, drawn with the year's numbers on it.
- A mass balance that closes for tonnes and gold, with grinding energy (E16 Bond), mill power,
  cyanide, lime, WAD cyanide to detox, SO₂ to destroy it (E20 ratio), tailings and water.
- Cash flow by year with royalty (E24 royalty engine), Malaysian corporate tax with losses
  carried forward, closure cost, NPV and IRR (E24 DCF).
- NPV for every realisation, pairing the deposit's realisation with its own gold price, giving
  P90/P50/P10, the chance NPV is above zero, CVaR, and a go / sample more / stop call.

### Operations (`/operations`)

Until the company loads any of the four tables below, the page says "No mine yet": a new company
reaches it after discovery. Under "How we know", `/operations?proof=selinsing` checks Selinsing's
last reported quarter with E28 and says, for each step below, that public data cannot check it and
which tables it needs. A setting or the sample district opens the steps.

One question, "is the mine delivering?", in three steps (`ops_page.rs`). Each gives an answer, how
far to trust it, and the one thing to do next. The data are four tables, loaded as CSV in the Data
centre; the sliders under "What the error bars assume" set every error.

1. **Did the tonnes reported really leave the pit?** (E27, `volumes.rs`) The volume between the
   survey before a month and the month's own survey (`pit_survey`: survey, x, y, z on one grid),
   × in-place density, against `moved_t` in the return. Point noise averages out and the offset
   between surveys does not: σ_V = A·√(n(σ₁² + σ₂²) + (n·σ_datum)²). A month is queried only
   beyond two standard deviations.
2. **Did the ground give what the model promised?** (E26, `reconcile.rs`) F1 = grade control ÷
   model, F2 = mill ÷ delivered to mill (grade control less stockpiled plus reclaimed), F3 = F1 ×
   F2, with 90% ranges from 2,000 seeded draws of the measurement errors. The model is the deck's
   kriged block model cut by the surveys, or the operator's `model_t` and `model_g`. A return
   without grade control gives F3 only. A bias that repeats every month is not in the range.
3. **Is the closure money enough?** (E25, `liability.rs`) Disturbed hectares × unit rate
   (`disturbance`), plus monitoring years × annual cost, plus indirects (`closure_plan`), against
   the security held, by tenement. A blank rate takes Western Australia's for the category,
   labelled as foreign. The total is the closure cost the Processing DCF starts from, in place of
   the flat figure, while the tables are complete. Money is not discounted.

References: E25 reproduces the WA Auditor General's worked liability (Report 20 of 2014, Table 2)
exactly; E26 reproduces Parker (2012), Table 9 (Antamina) within ±0.01; E27 recovers a synthetic
pit of known volume within 0.1% without noise and within 2σ with it. Not yet done: a Nevada
SRCE-style preset, footprint metrics, a real public pit pair, and the independent recalculation.

## Operations questions

Each page gives an answer, how far to trust it and what to do next. It reads your table when
you have imported one in the Data centre, and says "Demo, invented" when you have not.

- **Is the royalty right?** (`/operations/royalty`, E28, table `operator_returns`). Each return
  goes through the E24 rate rows and is set against what was paid. Operators are ordered for
  audit by six signals: royalty short, F1 or F2 under 0.95 in each of the last three returns of a tenement,
  a volume mismatch, an assay more than 1% off the check, a late return, a missing plan,
  haulage permit or export licence. The score is this deck's own method with no published
  reference; the demo rates are "PMC to confirm". A flag is a query, not an accusation.
- **Where did this lot come from?** (`/operations/lots`, E29, table `lots`). Lots made from the
  same inputs are one step, balanced element by element within 1%. The certificate is the
  lot's ancestors, hash-chained through the E1 ledger, with weak links named. Checked on
  synthetic gold and rare earth chains: they close, and a 2% leak is flagged at its step only.
  No LBMA or EU-passport field set yet.
- **Is the land coming back?** (`/operations/closure`, E30, table `closure_domains`). Cells of
  240 m seen half bare at any time are disturbed; the ratio is how much of that is green again.
  A domain is put forward for bond release only with monitoring status, greenness, field plots
  and water together. Yearly Sentinel-2 NDVI is within 0.10 of NASA MODIS. The 6 km windows
  hold towns and roads too, because no closure boundaries are loaded; no LiDAR canopy height.
- **Is anyone mining illegally?** (`/operations/watch`, E31). Forest in 2018 that is open ground
  in 2026, touching cells joined, new muddy water first. A screening rule: it does not
  reproduce Earth Genome's detector scores, uses no licence boundaries, misses less
  than about 0.9 ha in a cell, and has no accuracy checked on the ground. Sentinel-1 radar says
  where it agrees. It finds 17 of the 24 cells that the pictures show cleared, and flags none of
  1,925 forest cells within 2018. The last radar pass is 28 June 2026.

The imagery is four windows of Sentinel-2 L2A (cells for 2018, 2022 and 2026; yearly medians
2018–2026), built by `tools/imagery/fetch.py` into `crates/engines/fixtures/imagery/`.
Contains modified Copernicus Sentinel data.

## How far each number can be trusted

Every result carries a badge:

- **reference-checked**: the engine reproduces a published reference to a stated tolerance
  (E1, E2, E4, E10 against the Isaaks & Srivastava (1989) ordinary-kriging example (592.7 ppm,
  variance 8.96), E13 AHP against Saaty, E16, E19 cascade against Kremser, E20, E24, E25, E26, E27,
  E33; `mine-deck check` runs every engine's check).
  E10's 3-D rotation and block kriging also match GSLIB `kt3d` to 1e-5; its variogram fitting is
  tested on its properties.
- **rule check**: a standard method applied exactly and tested on its defining properties, whose
  full published regression is still to be added (E3 QA/QC, E11 project file, E17 plant balance,
  E18 front-end balance; E8, exact only when there is no walking; E28 royalty audit, E29 lot
  balance).
- **screening**: a method that ranks and sizes but is not a design (E5 overlay, E7 rule, E9,
  E12 classes, E13 method ranking,
  E17 route recoveries, E19 SX with assumed β for most pairs and constant acidity along the
  battery, E21 and E22 on the testwork named above, E30 closure imagery, E31 watch, E34 on
  synthetic holes).
- **sourced**: an input value taken from a cited publication (Al-removal loss, separation
  factors), not an engine check.
- **assumption**: a number the user sets (recoveries, reagent rates, price, costs, royalty rate),
  or that nobody has measured yet (E32's rig and ground).

## The sample district

The sample is a simulated 4 × 3 km licence in local metres with a hidden answer (E45,
`crates/engines/src/district.rs`). A seed makes the ground, the rocks, two to four mapped shear
zones, maybe a forest reserve, and, in half of the districts, one to three gold shoots. Apart from
the gold, half of the districts hold rare-earth clay in one to three patches on the granite. The
deck collects the data a company would (`crates/app/src/sample.rs`): soil lines, ground magnetics
and passive-seismic stations over the licence, then 23 holes on the Discovery page's first target,
with 1 m assays, standards, blanks and duplicates, and auger holes to fresh rock on a 100 m grid
over the granite. The lab data has planted problems to catch:
contaminated blanks, a failed standard and a drifting batch.

The rules are frozen in `crates/app/fixtures/district/preregistration.json` (gold) and
`preregistration_ree.json` (clay). H8 (`/engines/district`) scores the deck on 200 districts:
whether its first target sits on gold, whether its resource range holds the true gold, and whether
its clay range holds the true rare-earth oxide. The sample button opens district 2, the lowest seed
whose gold first target is a hit and where the deck finds clay that the truth holds.

The operator's mine returns are still invented (`crates/app/src/demo.rs`); their pages say "Demo,
invented". Every sample screen carries the "Sample district" banner, or the
label on the scene in Discovery and Exploration. The Deck's one spot and the Selinsing screens use
public data only.

## How it is built

- `crates/app`: one Rust binary (axum, maud). It draws pages and charts as HTML and SVG on the
  server. A few lines of script swap in new results when a control moves, and edit cells in place.
  The scripts in the browser all draw from JSON the server computes. `space.js` draws Discovery and
  Exploration with its own small WebGL2 renderer. `stage.js` is a second
  shared WebGL renderer written for this app (no third-party libraries): sun and sky
  lighting (a humid tropical day, or golden hour for the SX plant), soft shadows, haze and
  valley mist, tone mapping, rainforest (real 3-D trees drawn as instances near the site, with a
  mid storey and a wall of saplings where the forest meets a clearing, fading into a canopy of
  shaded crowns further out; trees between a low camera and the plant are cut away), corrugated
  cladding, rock texture, an x-ray pass for
  what lies underground, glow for flows, and the HUD every live view shares (caption, KPI tiles,
  legend, timeline with play, a slide-in Adjust drawer). It also draws the country around every
  site: forested ridges and valleys, a muddy river and a mountain range in the haze, rising from
  the edge of the surveyed ground. Three scenes are built on it: Data
  (`data3d.js`), and the live gold and
  SX plants (`goldsim.js`: crusher and ROM bin, covered conveyor, ball mill with girth gear and
  drive, cyclones, CIL tanks with agitators and walkways, elution column and kiln, gold room,
  workshop, offices, gensets and a tailings dam with its beach, pond and decant tower;
  `sxsim.js`). The country beyond the data, the smoothing of the
  engine's pit and gold surfaces and the plant layouts are illustrative, not survey or engineering
  drawings; the processes and every number on them come from the engines. The SX liquids are tinted with the
  colours rare-earth solutions really have (praseodymium green, neodymium lilac, erbium pink),
  deepened for legibility.
- All calculation is in `crates/engines`; the app only reads tables, calls engines and draws.
- Run it with `cargo run -p mine-deck-app --release` and open <http://127.0.0.1:7878>
  (`MINE_DECK_PORT` and `MINE_DECK_HOST` change the address).
- Data lives in memory for the session; save the project to a file before closing the app (E11).
  The server's Postgres store comes later.

## Next

1. E11: the Postgres store, signed files, and block columns for domain, geomet and class.
2. E4: the inverse projection, the other state grids and RSO, and datum shifts from Kertau.
3. E12: read the 2025 bridging update; simulation spread once E10 simulates. E13: PMC's weights,
   testwork figures for the rare-earth methods, and open pit against underground.
4. E19: acidity that changes along the battery; measured D for P507 from PMC's lab. E18: the REE
   twin on a public Malaysian clay profile.
5. Real public data in place of the demo tenement.
