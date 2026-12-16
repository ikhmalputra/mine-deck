# A new company's path: from "where is it?" to the end of discovery

Status: proposal, 8 December 2026. It needs Ikhmal's OK before any build starts.

[PLAN.md](PLAN.md) is written for Pahang Mining Corporation (PMC). This file is written for a
**new company** that wants gold or rare earths (REE) in Malaysia. Where the two files disagree,
this file wins. PMC stays in the story as a likely partner, because it holds the mineral tenements
in Pahang.

## Who it is for

A company new to mining. It has money and a wish to find gold or REE. It has no ground, no data
and no exploration history. The deck must take it from "where should we look?" to a decision it
can act on, one stage at a time, with the money each stage costs and the chance that it pays.

## Where the journey ends

Discovery ends at a **decision pack**. The pack holds:

- a resource estimate that a Competent Person can review and sign (Inferred, with part Indicated),
  with the data room behind it;
- a processing route, chosen from the company's own test work;
- a value range from a concept study: P10, P50 and P90 NPV, and P(NPV > 0);
- the permit path to a mining lease, with the steps done and the steps left;
- a call: build, find a partner, sell, or drop. The pack also says what one more stage would
  cost and what it would tell the company.

Mine building and mine operation come after the journey. The operations engines (E26–E31) stay in
the deck for later and as proof under "How we know". They get no new work now.

## Rules for every stage

1. **Answer first.** Each screen opens with the decision, its confidence in plain words and the
   next action. Tables and engine detail come after the answer.
2. **The company's data only.** A stage with no company data says "Not yet" and names what to
   collect. No demo table mixes into a company's answer.
3. **Evidence labels.** Every number carries one of the five labels in PLAN.md (public record,
   back-test, synthetic test, scenario input, needs data).
4. **A gate at the end.** Each stage ends with: go on, change the plan, or stop. The gate shows
   the cost of the next stage, the chance it pays (value of information, E7) and what it will
   tell the company.
5. **Two proofs for each engine.** "How we know" shows the engine on the sample district (a
   simulated licence with hidden truth, E45) and on a real mine replayed as if it were new
   (Selinsing, Penjom, Makuutu and others).
6. **One realisation from rock to cash**, as PLAN.md describes.

## The path at a glance

| Stage | The company asks | Field work | Engines now | New | Gate output | Screen step |
| --- | --- | --- | --- | --- | --- | --- |
| J0 Region | Which commodity, and which part of Malaysia? | None (desk) | E5 learned gold model; E36 REE score | E35 open ground | 1–3 areas to apply for | 1 Where to test |
| J1 Ground | How do we get the right to explore there? | Applications | None | R1 tenure and permit table | Licence or partner deal | 1 Where to test |
| J2 Desk study | Inside our licence, where does field work go first? | Buy JMG data, imagery | E5 overlay, E31 watch, E4 | None (wiring) | Approved recon plan | 1 Where to test |
| J3 Recon | Is there a signal, and where is it strongest? | Stream, soil, rock, auger, HVSR, ground mag | E1, E3, E4, E6, E8, E5, E7, E38, E39 | None | Targets, or drop the licence | 2 Your data |
| J4 Targets | Which target gets the first holes, and is drilling worth it now? | Mapping, trenches, IP | E5, E7 | E37 stage gates | First drill target and budget | 3 What is there |
| J5 Scout holes | Did we hit something that matters? | RC, diamond or auger holes | E2, E3, E9 intercepts, E32–E34 | E40 drill planner, E41 discovery test | Discovery, next target, or drop | 3 What is there |
| J6 Resource | How much is there, how sure, and when do we stop drilling? | Infill drilling | E9, E10, E11, E12, E7 | E42 domains, top-cut, density | Stop rule met | 3 What is there |
| J7 Test work | Can we get the metal out, by which route, at what cost? | Lab tests | Route (E17), gold plant, CIL, E16, E18, E19, E21 | E43 test-work planner, E44 REE leach method | Route with recovery range | 4 How to process it |
| J8 Concept | Is it worth building, and what moves the answer? | Desk | E13, E14, E15, E24, E25, royalty | E23 prices | NPV range, tornado | 5 Is it worth it |
| J9 Decision pack | Build, partner, sell or drop? | Desk | E1, E3, all of the above | None (one export) | The pack | 5 Is it worth it |

The five screen steps in `journey.rs` stay. Each one gets the stages under it, so the screen does
not grow a new structure.

## Stage by stage

Status words in this section:

- **real:** runs on the company's loaded data;
- **fixed:** runs on fixed public data only;
- **demo:** runs on invented data;
- **unwired:** the engine exists but no page calls it.

### J0 · Choose the region and the commodity

**The company asks:** Which commodity, and which part of Malaysia, gives the best chance for the
money?

- **Gold:** orogenic gold along the Bentong–Raub suture and the Central Belt. Sabah and Sarawak
  (for example Mamut and Bau) are scored, but the model does not train on them.
- **Sabah lead:** Nagos, near Semporna. It comes from one gold sample in a 1991 JICA survey, not from
  the model. Its trust is low. Ikhmal chose it on 16 December 2026.
- **REE:** ion-adsorption clay over weathered granite. JMG's potential areas in the NRES business
  model are Pahang 1,000 km², Perak 1,350 km² and Kedah 1,005 km².
- **The company brings:** budget, commodity, the states it will work in, and its appetite for risk.
- **Engines now:** E5 learned gold model over all Malaysia, with spatial hold-out (fixed). E36 REE
  regional score over all Malaysia (fixed, H9). Step 1 picks the best cell in all of Malaysia for
  each commodity.
- **New:** E35 open ground (masks).
- **Answer on screen:** "These five areas, ranked." Each area shows its rank range, its open area
  in km² and what blocks the rest.
- **Gate:** the company picks one to three areas to apply for.
- **How we know:** E5 ranks known gold sites that it did not train on. E36 ranks the JMG
  follow-up areas (Bukit Enggang, Baling, Slim River, Kerling, Kuala Pilah, Muar), which the score
  design must not see. Result (H9): five of the six reach the top score, but so does ground near
  about a third of the peninsula, so none is in the best 20%. The high-score area per state follows
  JMG's state areas (Spearman 0.62, permutation p 0.03). E36 narrows the region, not the spot.
- **Limits:** cells are 0.025° (about 2.8 km). The model uses public layers only, with no JMG
  geochemistry. The REE labels are town-level, so a learned REE model is not possible yet.

### J1 · Secure the ground

**The company asks:** How do we get the right to explore there? How long will it take, and what
must we do first?

- **Both commodities:** land and minerals are state matters. The State Director of Lands and
  Mines (PTG) issues the prospecting licence (up to 2 years), the exploration licence (up to 10
  years) and the mining lease (up to 21 years) under each State Mineral Enactment, after a JMG
  technical recommendation. In Pahang, PMC holds the mineral tenements, so a new company enters
  through a deal with PMC. Sabah has its own regime. Entry into a forest reserve without a permit
  is an offence (National Forestry Act 1984, s.47; people were charged at Sik in 2023).
- **REE in addition:** Atom Malaysia licensing under Act 304 applies where thorium or uranium is
  above the exemption level. Raw REE export has been under a moratorium since 1 January 2024.
  Guidelines dated 1 October 2026 allow exceptions for R&D and processing only. Samples that go
  to a lab abroad need JMG export clearance.
- **The company brings:** the chosen areas, company details and a partner choice.
- **Engines now:** R1 in `permits.rs`, shown on step 1 for the spot's state and commodity.
  `royalty.rs` holds rate rows, but the rates are not public.
- **R1:** the tenure and permit table. This is a rule table, not an engine. Each row covers one
  state, commodity and stage. It gives the licence, the agency, the order of steps, the documents
  and the known blockers. Each row cites its source and its date, and it says "confirm with
  PTG or a lawyer".
- **Answer on screen:** "Apply to this office for this licence. These are the steps. These items
  are unknown."
- **Gate:** a licence or a partner deal is in hand. The deck cannot make this happen; it tracks it.
- **How we know:** every row has a cited source. A row without a source shows "unverified".
- **Limits:** this is not legal advice. No state publishes processing times or fees.

Sources: `research_notes/Malaysia jungle discovery and mining app/malaysia_regulation_permits.md`.

### J2 · Desk study on the licence

**The company asks:** Inside our licence, where should the first field work go?

- **Gold:** geology and structures (for example PALSAR lineaments), old workings, and the scars of
  illegal mining. E31 watch can find those scars, and an alluvial scar is a gold sign. JMG's
  stream-sediment and airborne data for the licence are bought (see `JMG data request.md`).
- **REE:** the granite outline, a regolith-thickness proxy from slope and relief, old tin
  workings with monazite (amang), and thorium and uranium from JMG airborne radiometrics.
- **Engines now:** E5 tenement-scale overlay (real on soil and geophysics; demo shear and no-go
  layers), E31 watch (fixed: Kechau fixture only), E4 datums (real), the field plan grid.
- **New:** no engine. E31 must run on the licence window, so `tools/imagery/fetch.py` must fetch
  any window.
- **Answer on screen:** "Sample here first: a recon plan of N samples, about RM X, and why."
- **Gate:** the company approves the recon plan.
- **How we know:** on the sample district, the desk score puts the hidden deposit in its top
  fraction, or it does not.
- **Done (gold):** the Discovery page ranks the licence on shears, rock and magnetics, and sends
  the first soil to the top 30%. H17: that area holds 90% of the gold ground on 92 sample
  districts (86% without magnetics), with about a third of the samples. Every shoot there sits on
  a mapped shear, so this is an upper bound. Not done: imagery scars (E31), old workings, a sample
  cost, the REE desk study, and a geology map import for a company's own licence.
- **Limits:** canopy and cloud limit imagery. The price of JMG data is unknown.

### J3 · Reconnaissance sampling

**The company asks:** Is there a geochemical or geophysical signal, and where is it strongest?

- **Gold:** stream sediment (BLEG) by catchment first. Then a soil grid with gold and pathfinders
  (As, Sb, W, Bi, Te), rock chips and ground magnetics. HVSR gives the depth to fresh rock.
- **REE:** hand-auger profiles through the weathered granite. JMG's follow-up design is a 1 km²
  grid at 200 m spacing, to 8 m depth, with 3 m as the minimum (Fauzi et al. 2026). Assay total
  REE plus Th and U. HVSR gives the regolith thickness. Run desorption on a few samples early.
- **The company brings:** the soil, stream, rock, geophysics, hvsr, ree_auger and qaqc tables,
  with lab certificates.
- **Engines now:** E3 QA/QC (real), E4 datums (real), E6 HVSR (real), E5 overlay (real),
  E7 where-next for samples (real), E38 soil anomalies (real, H10), E39 stream catchments
  (real, H11), E1 ledger on every change (real), E8 fleet (demo), E32 rig (demo).
- **E38 result (H10):** on the 200 sample districts it finds a signal in 92 of 92 gold districts,
  with the strongest anomaly on the gold in all 92, and false-alarms in 5 of 108 barren ones. With
  no signal the page names no target, so H8's barren districts with a target fell from 108 to 5.
- **E39 result (H11):** the district ground now has branching stream valleys. Stream samples
  flag 28 of 92 gold districts and 42 of 108 barren ones, so they do not tell gold from barren
  ground. A shoot's halo is diluted over each sample's catchment to about the background noise.
  Where a sample is flagged on gold ground, its sub-catchment holds the shoot in 12 of 28, against
  17% for a random pick. The tenement card shows these rates. D8 matches Esri's worked grid.
- **Answer on screen:** "Signal at A and B, with strength and confidence. Nothing at C, so stop
  sampling there."
- **Gate:** one or more targets go forward, or the company drops the licence.
- **How we know:** the sample district plants a dispersion halo and lab noise. The deck reports
  its hit rate and its false-alarm rate.
- **Limits:** detection limits, and data from different labs or methods that cannot be mixed
  without levelling.

### J4 · Targets

**The company asks:** Which target gets the first holes, and is drilling worth it now?

- **Gold:** combine the layers (E5, with weights drawn in each realisation), IP chargeability for
  sulphide-hosted gold, and the structural picture. Rank the targets.
- **REE:** rank blocks by thickness × grade × a leachable proxy. A target is an auger-grid area.
- **Engines now:** E5 (real on company layers), E7 value of information (real).
- **New:** E37 stage gates. E37 gives the cost of the next stage and the chance it pays, so the
  company can compare more surface work with first drilling.
- **E37 result:** the gate sits on the drill plan: the fence's metres times the Processing
  page's drilling cost (US$150/m), and H12's chance of a discovery, 89% (81–94%) on the sample
  districts. Costs are in US$; the deck has no exchange rate yet. The Kreuzer decision tree with
  E7 at each node is not built: step 5 already values more drilling with E7.
- **Answer on screen:** "Drill target A first: four holes, 600 m, about RM X. The chance of a
  significant intercept is Y%."
- **How we know:** the rank of the hidden deposit on the sample district. E5 has no published
  reference yet, and the screen says so.

### J5 · Scout drilling

**The company asks:** Did we hit something that matters?

- **Gold:** RC or diamond holes, designed to cut the structure at a right angle. Each intercept
  gives g/t × m. QA/QC runs on every batch. MWD comes from the rig.
- **REE:** auger or aircore holes to saprock on a grid. Each hole gives a profile: total REE
  oxide (TREO), the thickness of the enriched horizon, and Th and U.
- **Engines now:** E2 desurvey (real), E9 intercepts (real), E3 (real), E32 and E33 rig (demo),
  E34 MWD (synthetic: `/discovery/mwd`, J5.5).
- **New:**
  - E40 drill planner: collar, azimuth, dip and length from the target geometry; for REE, the
    auger grid and depth from E6.
  - E41 discovery test: each intercept against the break-even cut-off and a gram-metre bar. It
    also lists the disclosure items that are still missing for exploration results (JORC Table 1,
    sections 1 and 2, or the Malaysian code).
- **Answer on screen:** "Hole 3 cut 12 m at 3.1 g/t from 45 m, about 9 m true width. That clears
  the bar for a discovery. Next: ten holes at 50 m spacing."
- **Gate:** discovery goes to resource drilling. Otherwise: the next target, or drop.
- **How we know:** the early batches of the Selinsing replay (Proof A), and the sample district.
- **E40 and E41 result (H12):** E40 plans four holes on the next target, one on each of four
  sections 80 m apart, aimed to cut the mapped shear 80 m down (about 560 m). E41 calls a
  discovery when an intercept at the break-even cut-off (0.46 g/t at the Processing defaults)
  reaches 10 gram-metres. On the 200 sample districts the fence finds the gold in 86 of 87
  licences whose first target is right, and in 86 of the 97 with a first target. Lab noise never
  changed a call. The world is kind: every shear is mapped and none is a barren look-alike, so 89%
  is the top of the range. E40 plans only where a structure is mapped; the deck has no structure
  table for a company's own ground yet. The REE auger grid waits for the REE target ranking.

### J6 · Resource drilling

**The company asks:** How much is there, how sure are we, and when do we stop drilling?

- **Gold:** infill holes; domains (oxide, transition, fresh, grade shells); top-cut; variography;
  kriging; classification. VOI picks the next batch and says when to stop.
- **REE:** auger-grid infill; clay tonnage realisations (`ree::clay_realisations`); horizon
  domains (pedolith and saprolite).
- **Engines now:** E9 and E10 (real), E11 block store (in progress in another session), E12
  (real), E7 (real). The VOI hole batch exists only in the twins proof (`twins::voi_batch`).
- **New:** E42 domains, top-cut and density. Bring the twins VOI batch into the app as "the next
  five holes".
- **Answer on screen:** "Inferred 1.2 Moz, with its range. Fifteen more holes here would turn
  about 40% of it into Indicated. That is worth it, or it is not."
- **Gate:** stop drilling when the next batch is worth less than it costs.
- **How we know:** Proof C (twins: VOI against a regular grid), the Selinsing replay, and kriging
  against GSLIB.
- **Limits:** this is not a code-compliant resource. A Competent Person signs that.
- **Next five holes result (H13):** the resource classes page shows the five plan columns with
  the most gold at stake, the share of today's Inferred gold they would turn Indicated, and E7's
  value of the batch against its cost. On 87 sample districts the forecast holds (23% forecast,
  23% after drilling), but the holes make the ounces less accurate: median error 18% against 12%
  with no new holes, and they beat five random holes in 16 of 87. They go to the shoot's edges,
  where a 3 to 6 m vein in 20 m blocks spreads new high grades into poorer blocks. The card says
  so. E42 needs a vein domain, and H13 is its yardstick. E11's save and open is in; S6a needs no
  more of the block store.
- **Vein domain result (H14):** the Exploration page offers a vein domain as a third estimator.
  A 2 m composite at or above 0.46 g/t is vein; the vein's share of each block is kriged from 0/1
  flags on their own variogram, and the vein and the rock around it are kriged apart. The classes
  stay kriging's. On 87 sample districts it beats kriging: median error 7% against 12% with no
  new holes, 14% against 18% after the deck's five holes, and P50 is 1.04 times the truth against
  1.12. It fails its pre-registered mark, because the deck's holes still make its estimate worse.
  The top-cut never applied: no district's vein grades were skewed enough. On this result the
  owner made the vein domain the default; kriging stays as a choice, and H8's fourth run records
  the change. Density by weathering zone (J6.5) reads a density table of core pieces; H18
  found the densities right but no gain in the range of gold, because the grade model puts too
  much ore in oxide and transition rock. H19 estimated each weathering zone apart: it stops the
  false oxide gold but loses real oxide ore and moves the excess into the thin transition zone,
  so it stays a choice and the vein domain stays the default.
- **Angled infill holes result (H15):** H13's harm came from vertical holes. A vertical hole slides
  down the dipping vein, and its long run of rich samples spreads into blocks below the cut-off.
  The deck now aims each infill hole across the model's vein plane at its column's richest block
  (strike + 270, plunge 55, 40 m past it). On 87 sample districts the median error after the
  deck's holes is 7%, the same as with no new holes, against 14% for the same spots drilled
  vertical. The holes no longer do harm, but the spots beat random ones in only 45 of 87, and the
  forecast upgrade ran low (28% forecast, 33% drilled).
- **Test-work planner result (H16):** each sample district now holds a hidden true ore. Fresh
  rock holds 5% to 85% of its gold in sulphides, and one district in four is carbonaceous. On 87
  districts the deck's plant choice is the true best in 36 with no tests, 73 after the planner's
  leaches, and 68 after 3 for each ore type. The leaches gained a mean US$53.8m after cost (90%
  band US$32m to US$77m). The first run's forecast was US$0.43m, 125 times too low: the
  untested sulphide spread (30% ± 15 points) was far narrower than the Pahang range. The
  planner now takes the four Pahang mines' spread (sd 33 points), and the second run's forecast
  is US$17.2m, 3 times too low. It asks for its largest count, 20 samples, in most districts. The
  GRG and PRI tests are not scored.

### J7 · Metallurgical test work

**The company asks:** Can we get the metal out, by which route, at what recovery and cost?

- **Gold:** head assay, gravity (GRG), cyanide bottle rolls and diagnostic leach, plus As, S and
  organic carbon to find refractory or preg-robbing ore. Run them for each domain.
- **REE:** desorption tests with ammonium sulfate over a pH series give the leachable fraction for
  each horizon. Measure Th and U in the liquor and the residue. The product is a mixed REE
  carbonate (MREC).
- **Engines now:** route selection from measured tests (real, `ore_tests`), the gold plant balance
  and CIL (real and typed inputs), E16 comminution (sets the grinding power; not costed), E18 REE front end (real,
  `ree_auger`), E19 SX cascade (real, `sx_distribution`), E21 monazite for amang (typed inputs).
- **New:**
  - E43 test-work planner: which tests, how many samples for each domain, and what each test is
    worth for the route choice and the NPV. Gold is wired (screening): the diagnostic leach, GRG
    and PRI tests, valued on step 5's futures. Step 5's range draws the same ore unknowns, so the
    call widens until the ore is tested. H16 scores it on the sample districts (below).
  - E44 REE leach method: done inside E13, which already screened and ranked in-situ, heap
    and tank leaching. E13 adds JMG's rule (in-situ leaching only on clay above the groundwater).
    Heap and tank costs centre on cited figures (Makuutu DFS, Aclara Penco PEA). REE step 5 costs
    the clay at the first-ranked method's middle cost. In-situ leaching has no public cost.
- **Answer on screen:** "Oxide is free-milling and fresh rock is refractory. Use CIL for oxide and
  flotation for fresh. Run six more bottle rolls on fresh first, because they move the NPV most."
- **How we know:** Proof B (the four Pahang routes), Proof E (SX against CETEM), and the source of
  E18's default REE loss.

### J8 · Concept study

**The company asks:** Is it worth building, and what moves the answer?

- **Both:** mining method (E13); pit shell and schedule (E14, E15: wired, screening); plant (gold plant,
  CIL or the REE chain); prices (E23: a gold price deck in Company rules; no REE deck); royalty for the state (rates needed);
  Malaysian tax (E24); closure cost (E25).
- **New:** Wire E16. (E14, E15 and the E23 gold deck are wired.)
- **Answer on screen:** P10, P50 and P90 NPV, P(NPV > 0), and a tornado of what moves it. The
  screen names the test that would narrow the range most.
- **How we know:** Proof D (the Selinsing 2019 feasibility study and Makuutu).

### J9 · The decision pack

**The company asks:** Build, find a partner, sell, or drop? What do we hand over?

- **The pack holds:**
  - the data room: E1 ledger and the hashed tables;
  - the QA/QC report (E3);
  - exploration results and resource inputs for the Competent Person;
  - the route report and the concept study;
  - the permit path status (R1);
  - the open risks.
- **New:** no engine. Add one export. E1 already chains every import with its file and table
  hashes (S4c).
- **Gate:** the end of discovery.

## New engines and tables

Each new engine meets the standard in PLAN.md before it merges: a published reference, a stated
tolerance, a reference test, fuzzed invariants, provenance, written limits and an independent
recalculation. The references below are candidates. Each one must be read and confirmed before
its tolerance is frozen.

| ID | Name | Computes | Inputs | Reference (candidate) | Limit | Size |
| --- | --- | --- | --- | --- | --- | --- |
| E35 | Open ground | Each cell as open, needs a permit, or no-go, with area in km² | Forest reserve, protected area, catchment, Orang Asli and tenement polygons | Gazetted areas of named reserves; polygon area exact to 0.5% | Polygons are not public in a clean form; WDPA forbids commercial use without permission | M |
| E36 | REE regional score | A knowledge-driven score for ion-adsorption clay, frozen before it sees the test areas | Granite, slope, relief, rainfall, public radiometrics | JMG potential areas (NRES) and the six follow-up areas in Fauzi et al. 2023 and 2026 | Town-level labels only | M |
| E37 | Stage gates | Cost of each stage, chance it pays, value of going on | Stage costs (scenario inputs), base rates, E7 at each node | Kreuzer et al. 2008, *Economic Geology* 103 | Base rates are global, not Malaysian | M |
| E38 | Anomalies | Levelling by rock and regolith domain; robust thresholds | Soil, stream and rock tables | Reimann, Filzmoser and Garrett 2005, *Science of the Total Environment* 346 | Mixed labs and methods | M |
| E39 | Stream catchments | Upstream catchment of each sample; source size from dilution | Stream samples, Copernicus DEM | Hawkes 1976, *Journal of Geochemical Exploration* 6; D8 flow against a reference tool's output | 90 m DEM under canopy | M |
| E40 | Drill planner | Collar, azimuth, dip, length and true width; REE auger grid and depth | Target geometry, E6 depth | Exact geometry; Selinsing hole orientations | Assumes a planar target | S |
| E41 | Discovery test | Intercepts against break-even cut-off and gram-metres; missing disclosure items | E9 intercepts, E24 costs, QA/QC | Break-even cut-off formula; JORC 2012 Table 1 item list | A checklist, not a sign-off | S |
| E42 | Domains, top-cut, density | Indicator grade shells; top-cut by percentile and CV; density by weathering zone from core pieces (H18) | Composites, logs | GSLIB `ik3d` | No implicit (RBF) surfaces | L |
| E43 | Test-work planner | Tests and samples for each domain; VOI of each test on route and NPV | Domains, route, REE front end, E24 | None published; H16 on the sample districts: right choice 73 of 87, value forecast 3 times low | Screening only | M |
| E44 | REE leach method | In-situ, heap or tank leach; JMG's groundwater rule; cited heap and tank costs (in E13) | Site answers, AHP weights | Makuutu DFS 2023, Aclara Penco PEA 2026, JMG 2023 | Screening; in-situ cost assumed | S |
| E45 | Sample district | Simulated licences with hidden truth that answer every field request, at a cost | Seed, deposit model | Pre-registered, like Proofs A–G | See below | L |
| E23 | Price decks | Price paths with ranges | Public price series | LBMA gold; REE oxide prices | REE oxide prices are mostly paid | S |
| R1 | Tenure and permit table | Steps, agencies and blockers for each state, commodity and stage | Research notes, company updates | Cited row by row | Not legal advice | S |

E11 (block store) and E23 already have numbers in PLAN.md. E11 is in progress in another session.

## The proof for a company with no history: the sample district (E45)

A new company has no past to test the deck against. The sample district gives it one.

- **What it is:** a seeded, simulated licence with hidden truth: geology, structures, zero or more
  gold lodes or REE clay blankets, a regolith profile, a dispersion halo in soil and streams, and
  Th and U.
- **What it answers:** every field request the deck makes. A soil sample at (x, y) returns a value
  with lab noise and a detection limit. A hole returns intervals with a nugget effect. A
  desorption test returns a leachable fraction with its error.
- **What it costs:** each request is charged from the stage cost table. So the score is "money
  spent to reach the right decision".
- **The score for each run:**
  - Did the journey find the deposit?
  - How many samples, holes and ringgit did it use?
  - How close are the final resource and NPV to the truth?
  - Across 200–500 districts, about half of them barren: how often was the call right?
  - How does it compare with a fixed-grid playbook?
- **Independence:** the truth generator must not share the estimator's model. `twins.rs` shares its
  prior with the decision, so its result is a best case. E45 makes truth with a different model,
  for example vein sets with a nugget effect rather than a Gaussian field. It writes down what is
  still shared.
- **It replaces the invented demo:** the "sample company" button loads a district. The pages then
  show scored data, not invented data.
- **From twins.rs:** today a twin gives one grade per cell, with no depth, no soil and no noise.
  E45 extends it under the same pre-registration rules.

## Changes to what exists

1. **Start a new company.** `data_reset` loads the demo today. Add "New company", which starts with
   an empty project. Each journey step then says "Not yet" and names the first action.
2. **Stop the demo mixing in.** Remove "the demo data where you have not" from `journey.rs`.
3. **Selinsing moves under "How we know".** Reverse the default views from commit 67ea004: Processing
   and Operations open on the company's project, and Selinsing becomes a proof link.
4. **Rewrite DEMO.md as the new company's click-script,** J0–J9, for gold and REE. Keep the
   harness from branch `ikhmal/demo-script` (902361d). Add a fifth data word, **synthetic**: the
   row runs on the sample district and is scored.
5. **The engine freeze stays, with one door.** An engine may merge only in the commit that turns
   a DEMO.md row from missing or demo to real or synthetic. That commit updates
   `ENGINES_AT_FREEZE`.
6. **Wire unreached engines only when a row needs them:**
   - E14 and E15 pit (J8);
   - E16 comminution (J7, J8);
   - E34 MWD (J5).

   E1 ledger is wired (S4): the change log is the ledger, and each entry holds the hash of its
   table and of any imported file.

   E20 metal stays out, because it comes after discovery.
7. **Operations pages stay as they are.** Royalty audit, lots, closure, watch and claims sit
   outside the journey. They stay as proof and for later, and get no new work.

## Build order

Each slice ends when its DEMO.md rows turn real or synthetic. A shared engine covers both
commodities in the same slice.

| Slice | Stages | Work | Needs | Size |
| --- | --- | --- | --- | --- |
| S1 | All | New company start, no demo mixing, Selinsing under "How we know", DEMO.md rewritten with every J0–J9 row | Nothing new | S–M |
| S2 | All | E45 sample district, gold first, then REE. Done: S2a (gold) scores J4 and J6, S2b (REE) scores the J6 clay range, both on 200 districts (H8). The REE J4 ranking waits for its engine | S1 | L |
| S3 | J0–J1 | E35 open ground, E36 REE score, R1 table. Done: S3a, E36 (H9) and R1 on step 1, and step 1 over all Malaysia. E35 open ground done from OpenStreetMap (ODbL), with each state's mapped share against DOSM; tenements wait for a public map | S2 for proof | M |
| S4 | J3 | E38 anomalies, E39 catchments, E1 on import. Done: S4a, E38 (H10); S4b, E39 (H11); S4c, E1 on every import and change | S2 | M |
| S5 | J4–J5 | E37 stage gates, E40 planner, E41 discovery test, MWD wired. Done: S5a, E40 and E41 on gold (H12); S5b, E37 gate on the drill plan. MWD waits for the REE auger work | S4 | M |
| S6 | J6 | E42 domains; VOI hole batch in the app. Done: S6a, the next five holes (H13); S6b, the vein domain and top-cut (H14); density by weathering zone (H18); the vein domain by weathering zone, a choice that H19 found worse | E11 from the other session | L |
| S7 | J7 | E43 test-work planner, E44 REE leach method, E16 wired. Done: S7a, E43 on gold (screening), H16, E44 (in E13) | S6 | M |
| S8 | J8–J9 | E23 prices, royalty rows, E14 and E15 wired, decision pack export | S7 | M |

After S8, the sample company runs J0–J9 end to end, with a score, for gold and for REE.

**The cut line, if time runs short:** E44, E43 and E39 move later, in that order. S1, S2, E35 and
E41 never move.

## Risks and unknowns

- **Data access.** JMG geochemistry and airborne data are not open. Forest reserve, Orang Asli and
  tenement polygons are not public in a clean form. WDPA forbids commercial use without
  permission. The fallback is that the company uploads what PTG and JMG give it.
- **REE labels are town-level.** So there is no learned REE model, and E36 is knowledge-driven.
- **The sample district can flatter the engines** if its truth shares their model. E45 must say
  what is shared.
- **Law and policy move.** The REE export rules changed in October 2026, and the Kelantan gold
  royalty is disputed. Every R1 row carries a date.
- **No Competent Person is in the loop yet.** The deck prepares the inputs; a person signs.
- **REE oxide prices are mostly paid data.**
- **Size.** This plan adds ten engines and one table. The build order and the cut line keep it
  from growing at random.

## Decisions for Ikhmal

1. Make J0–J9 the product's spine, replacing the PMC storyline in DEMO.md?
2. Gold first in each slice with REE right behind it, or both at once?
3. Build the sample district (S2) before more stage engines?
4. Merge the demo-script harness (`ikhmal/demo-script`) together with the rewritten DEMO.md?
