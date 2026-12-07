# The mine deck — from first sample to final product

## What it has to be

In Ikhmal's words: *the same as our subsurface, but we cover from exploration to data manipulation
and proof, to actually extracting, to processing the raw material*, so that nobody mines blind.
The first client is Pahang Mining Corporation (PMC), the sole mineral tenement holder in Pahang.
PMC values land before tender, explores new ground, checks partners' claims and polices illegal
mining. It manages gold, rare earths (REE), iron ore, bauxite, tin, and sand and silica.

So the product is **one live deck that follows ore from the first auger hole to a refined gold bar
or a separated NdPr oxide lot**, and then on to the royalty bill, the lot certificate and the
closure bond. It answers PMC's four questions with numbers it can defend:

1. **Is this ground worth opening?** Value with a range, and whether it is worth sampling first.
2. **Where should we sample next, and when do we stop?** Value of information, not a fixed grid.
3. **How should it be mined and processed, and what does it cost?** A method with its reasons,
   and a flowsheet with its mass balance, reagents, residues and cash.
4. **Is the operator delivering what it promised, and is the state paid correctly?**
   Reconciliation, royalty assessment, lot genealogy and closure liability.

It is **its own independent application**, with its own repository, build, server and release.
It borrows the subsurface deck's ideas and some of its proven code, and it is held to the same
standard. The deck
reproduces the published FORGE positions to 2.6 mm, and its API TR 5C3 ratings match published
tables. The mine deck's engines are held to the same standard: **each one reproduces a published
reference to a stated tolerance, runs on real public data, and says what it does not do.**

## The four centres (December 2026)

The deck is now organised around four centres: **Discovery**, **Data**, **Exploration** and
**Processing**. Each is a working screen that shares one project and one set of realisations
with the others. [CENTRES.md](CENTRES.md) maps every stage and engine (E1–E34) to a centre and
says what each centre lets you do. Stages 8–10 become a fifth, Operations, centre later.

The build is in Rust (see [MILESTONE_1.md](MILESTONE_1.md)); where this plan names TypeScript
files, packages or a Vite stack, read them as the design intent, not the implementation. The
"Modules" table under [The deck](#the-deck) is superseded by the centres.

## The standard every engine meets

This standard is what "workbench caliber" means. An engine is not merged until it has all seven
of these items.

| # | Requirement | How it is shown |
| --- | --- | --- |
| 1 | **A published reference** it reproduces: a textbook worked example, a public dataset with a published answer, or an open-source reference implementation | Named in this plan and in the engine's source record |
| 2 | **A tolerance** stated before the check is run | In the test, and in the README's *Calculations* list once it passes |
| 3 | **A reference test** that runs in CI | A `*.test.ts` file (or a `pytest` file for a Python worker) that loads the reference fixture and asserts the tolerance |
| 4 | **Invariants under fuzzing**: mass conserved, outputs monotonic where physics says so, same seed gives the same result | Properties in the app's own `tools/fuzz/`, run at the tiers in its own `tools/budgets.mjs` |
| 5 | **Provenance on every output**: each value is `reported`, `derived` or `absent` (`known.ts`), plus the engine version and seed | The lens shows it; the audit pack exports it |
| 6 | **Known approximations and limits** written down | One line each in the README, like the subsurface deck's |
| 7 | **An independent recalculation**: someone who did not write the engine re-derives the reference result | Logged with date and name in the source record |

**Screening grade and design grade are different claims, and the product states which one it
makes.** The SX cascade designer and the gold route simulator are screening tools. They reproduce
published batteries and plants, which is enough to rank routes and size a plant to ±30–50%. They
are not detailed engineering design: that is METSIM's, SysCAD's or HSC's job, so the deck exports
stream tables to them. The resource engines are estimation tools. Their output becomes a public
resource only when a Competent Person signs it. This is how the subsurface deck already words
itself: "Not engineering software. The FORGE record supplies…". The limits go in one *Limitations*
section, not into every sentence.

**Every number on screen carries one of five evidence labels.** Each label maps onto `Known<T>`.

| Label | Meaning | `Known` state |
| --- | --- | --- |
| Public record | Read from a cited document, with page and hash | `reported` |
| Back-test | Computed by an engine from public records | `derived` from `reported` |
| Synthetic test | Computed on a simulated deposit or rig whose truth is known | `derived`, tagged `synthetic` |
| Scenario input | An editable assumption set by a user or a prior | `derived`, tagged `scenario`, with the editor's name |
| Needs PMC data | Cannot be computed without data PMC holds | `absent`, with the reason |

## The chain, end to end

Ten stages. Each stage answers one question, runs named engines, and hands one typed object to
the next stage. The engine IDs (E1–E34) are specified in [Engines, one by one](#engines-one-by-one).

| Stage | PMC's question | Inputs | Engines | Hands on | Signs off |
| --- | --- | --- | --- | --- | --- |
| 1 · Evidence | Can we trust the data? | Collars, surveys, intervals, assays, lab certificates, geophysics, imagery, robot runs | E1 custody and lineage, E2 desurvey and compositing, E3 QA/QC, E4 datums | `Drillhole[]`, `Sample[]`, QA/QC verdicts | PMC geologist |
| 2 · Explore | Where should we look, and where is the next sample worth most? | Evidence, public layers, no-go masks | E5 prospectivity, E6 HVSR regolith, E7 VOI, E8 fleet planner | Ranked targets; a sampling batch | PMC geologist approves each batch |
| 3 · Prove | What is in the ground, with what range? | Drillholes, domains | E9 volumetric Monte Carlo, E10 geostatistics, E11 block store, E12 classification | `BlockModel` with N realisations | PMC geologist (Competent Person if published) |
| 4 · Choose | Which mining and processing method, and why? | Block model with geomet columns | E13 screens and ranking | P(each method ranks first), with reasons | PMC geologist and metallurgist |
| 5 · Extract | How much, when, at what cost? | Block model, method | E14 cut-off and pit, E15 schedule | Tonnes and grade by period, per realisation | PMC engineer |
| 6 · Process | How much product, of what quality, with what waste? | Schedule, geomet | E16–E22 comminution, gold, REE, SX, metal, other minerals | Product tonnes and specs; reagent, water and residue balances | Metallurgist |
| 7 · Value | Is it worth it, and to whom? | Products, prices, rules | E23 prices, E24 DCF and royalty, E25 closure liability | P90/P50/P10 NPV, P(NPV>0); go / stop / sample more | PMC management |
| 8 · Operate | Is the mine delivering? | Monthly returns, surveys, imagery | E26 F-factors, E27 volume checks | Reconciled production, with error bars | PMC audit |
| 9 · Collect and trace | Is the royalty right, and where did this lot come from? | Returns, assays, weighbridge, export licences | E28 royalty and risk score, E29 lot genealogy | Assessment, variance, audit queue; bar or lot certificate | PMC finance |
| 10 · Close and watch | Is the land coming back, is the bond enough, and is anyone mining illegally? | Imagery, LiDAR, water data | E30 closure monitoring, E31 watch | Progressive rehabilitation ratio; ranked alerts | PMC and state agencies |

The robot fleet (E32–E34) feeds stages 1 and 2. Its rig data is also a product in its own right:
the first torque-and-depth dataset for tropical regolith.

## One realisation, from geology to cash

**One Monte Carlo path runs from rock to cash.** Realisation *r* of the deposit gives schedule
*r*, then plant result *r*, then NPV *r*. If each stage drew its own uncertainty, a high-grade
geology run could be paired with a low-recovery plant run, and the NPV spread would be wrong. So
every stage takes a `Realisation { index, seed }`, and every artifact it writes records:

- its input artifact IDs and their revision hashes (`review/revision.ts`, canonical JSON,
  FNV-1a-64);
- the engine name and version;
- the seed.

This extends the workbench's rule — same seed, same verdict — from one tile to the whole chain.
`Known<T>` becomes a lineage graph, the same idea as OSDU's `ancestry` field.

- **Determinism test.** The whole chain runs twice, once in the browser worker and once in the
  Python workers. Both runs hash their outputs. The hashes must match for the same seed, apart
  from floating-point tolerance stated per engine.
- **Surrogates.** The slow stages are scheduling and flowsheet Monte Carlo. When they run too many
  times, a fitted surrogate stands in for them. A surrogate is used only after its holdout error
  is recorded. The output then says "surrogate" and gives that error.
- **Events.** Every change is an append-only, hash-chained event. A royalty assessment or a lot
  certificate can be replayed months later, exactly as it was made.

## Mineral FORGE — the reference datasets

The subsurface deck earned its standing on one fully reproduced public well. The mine deck needs
the same: **public datasets with published answers that its engines reproduce.** Some of the
benchmarks below are well known but were not opened during the research. They are marked *confirm
in week 1*. Each confirmed benchmark gets a source record in `docs/`, shaped like subsurface-workbench's
[FORGE_SOURCE_RECORD.md](https://github.com/ikhmalputra/subsurface-workbench/blob/production/docs/FORGE_SOURCE_RECORD.md): sources and licence, what is reported, how it is
imported, and the reproduction script.

| Reference | What it is | What the deck reproduces | Tolerance | Status |
| --- | --- | --- | --- | --- |
| **Selinsing (Monument Mining)** | NI 43-101 technical report (2019 FS: 16.1 Mt @ 1.6 g/t, 836 koz); quarterly production releases; drill releases | (a) Quarterly ounces from tonnes × grade × recovery: Q4 FY2026 gives 9,884 oz against 9,902 oz reported, the gap being a 603 oz adjustment. (b) The FS resource from the report's own hole tables, if they are published. (c) The replay: samples to a stable "go" and a stable route | (a) Exact arithmetic, with the adjustment shown. (b) Tonnes and metal within 5% using the report's own domains and parameters. (c) Pre-registered, see [Proof tests](#proof-tests) | Production numbers sourced; whether the hole tables are in the report: confirm in week 1 |
| **Penjom, Raub, Bukit Ibam** | Public descriptions of each mine's processing route | The route selector picks each mine's real route: gravity + RIL for preg-robbing Penjom; CIL for free-milling Raub; flotation concentrate for Selinsing | All four correct | Sourced in the platform report |
| **MineLib** (Espinoza et al., 2013) | Public library of open-pit instances (block values, precedence) with known optimal ultimate pits and best-known schedule bounds | Ultimate pit value from E14 | Exactly the published optimum on every UPIT instance; schedules within the published gap | Confirm access in week 1 |
| **GSLIB reference data** (`cluster.dat`; Walker Lake) | The standard geostatistics teaching datasets, with reference programs (`gamv`, `kt3d`, `sgsim`) | Experimental variograms, ordinary and simple kriging estimates and variances | 1e-6 relative against `kt3d` run on the same data and model | Confirm access in week 1 |
| **Published ionic-clay study** (Makuutu, Caldeira or Colossus PFS/scoping) | A public study with an annual cash-flow table | The NPV and IRR from the study's own stated inputs, through E24 | NPV within 0.5%; IRR within 0.1 percentage point | Choose the study in week 1 |
| **Published gold study** (Selinsing 2019 FS, if it has a cash-flow table; otherwise another public NI 43-101 gold study) | Annual cash-flow table | NPV, IRR and payback through E24 | As above | Confirm in week 1 |
| **REE SX references** | β(Nd/Pr) = 1.47 (Hydrometallurgy 2019) and 1.5–1.6 (E3S 2021); β(Ce/La) = 3.0 with PC88A; the 24-stage P507 bench battery that split La/Ce from Pr/Nd; Aclara's 340 → 478 mixer-settlers | Fenske stage counts; the stage-wise solver at total reflux; the 24-stage bench split; plant scale to the right order | Fenske exact; solver within ±1 stage of Fenske at total reflux; bench split reproduced with the published β | Sourced |
| **PrOMMiS UKy flowsheet** (US DOE, open source) and the **BDCHE RareEarthSeparations** notebook | Open reference implementations of countercurrent REE SX | Stream compositions from the same inputs | Within 1% relative per element per stream | Licences: confirm in week 1 |
| **REE purification studies** | Minerals 12(5):554: pH 5.4 removed 91.03% Al and 92.53% Fe. Sci. Rep. 2025: MgCO₃ removed 100% Fe, 95% Th and 65% Al, with TREE loss under 3% | Unit split fractions; mass balance closes | Splits reproduce the paper exactly; elements close to 1e-9 | Sourced |
| **Textbook constants** | Faraday (557 Ah/kg Nd at 100%); Bond's equation (Wi 16.5, F80 2,000 µm, P80 75 µm → 15.4 kWh/t); oxalate stoichiometry (1.5 mol per mol REE); SO₂ : CN⁻ = 2.46 g/g | Unit engines | Exact to 3 significant figures | Sourced |
| **EPSG Guidance Note 7-2** | Worked examples for the Hotine Oblique Mercator, used by Malaysia's RSO grids | GDM2000 and the Peninsular and Borneo RSO grids in `crs.ts` | 1 mm on the worked example; 1 µm round trip | Confirm in week 1 |
| **Decision analysis references** | Normal–normal two-action problem with closed-form EVPI and EVSI; Saaty's AHP examples; Hwang and Yoon's TOPSIS example | E7 and E13 | VOI within 3 Monte Carlo standard errors; AHP consistency ratio and TOPSIS closeness to 1e-4 | Textbook |
| **Earth Genome mining detector** | MIT-licensed code and CC BY 4.0 data; 2026 Amazon holdout: sensitivity ~0.92, specificity ~0.998 | Their holdout metrics, before any Malaysian claim | Within 0.01 | Sourced |
| **Public Malaysian claim checks** | Perak: RM111 m REE royalty at 12% on 31,171.67 t. Bukit Ibam: 1.18 Mt holding 0.47 t Au against a stated "1.4 g/t recovery". Pahang: 720.8 kg from seven operations | The royalty engine and the claim checker flag the same items | Exact arithmetic | Sourced |

**The headline proof is a pre-registered replay of a real Pahang mine (Selinsing) and a
reproduced public study.** It is not a claim about PMC's land. The headline proof sentence:
*on public Pahang mine data, the engine reaches the same go decision and the same processing route
the real mine chose, before all the drilling was in; its economics reproduce a published study to
0.5%; and its separation designer reproduces published REE batteries.* PMC's own blind test in
month 2 extends the proof to PMC ground.

## Engines, one by one

Each engine below has six parts:

- what it does;
- its method;
- its reference and tolerance;
- where it lives: `mc` means the app's engine package (`packages/engines`), `py` means a Python
  worker behind `/jobs`;
- the phase in which it lands;
- what it does not do.

### A · Evidence

**E1 Custody ledger and lineage** (`mc/ledger.ts`, server event store, phase 0)
- **Does:** records every sample, from where it was collected to the lab certificate.
- **Method:** each event holds hole ID, interval, position, time, operator or robot, a photo hash
  and the previous event's hash. Derived artifacts link to their inputs as a lineage graph on
  `Known`.
- **Reference:** chain integrity under fuzzing. Altering any event breaks every later hash.
- **Tolerance:** none; integrity is all-or-nothing.
- **Limits:** this is not a blockchain. It is a signed, append-only log, which gives the same
  audit property with less overhead.

**E2 Drillhole desurvey and compositing** (`mc/drillhole.ts`, phase 0)
- **Does:** turns collars, surveys and from–to intervals into 3D samples, then composites them to
  a fixed length or by domain.
- **Method:** minimum curvature, reusing `trajectory.ts`, which already reproduces FORGE to 2.6 mm.
  Compositing is length-weighted and honours domain boundaries.
- **References and tolerances:**
  - the FORGE trajectory tests still pass;
  - a vertical hole is exact;
  - the composite grade equals the length-weighted mean to 1e-12;
  - total metal (grade × length) is conserved under compositing.
- **Limits:** holes with no downhole survey are drawn straight and flagged "collar azimuth and
  dip only".

**E3 QA/QC** (`mc/qaqc.ts`, phase 0)
- **Does:** checks the quality of the lab's results.
- **Method:**
  - certified reference materials (CRMs): Shewhart charts with ±2σ and ±3σ limits, plus a bias
    trend;
  - blanks: a contamination threshold;
  - field and pulp duplicates: the half absolute relative difference (HARD), and precision against
    concentration;
  - a batch passes or fails against rules PMC sets.
- **Reference:** a worked duplicate and CRM example from a published QA/QC guide (to be chosen in
  week 1).
- **Tolerance:** statistics to 1e-9.
- **Limits:** insertion rates and pass rules are PMC policy, stored as data.

**E4 Malaysian datums** (`crs.ts`, phase 0)
- **Does:** adds GDM2000 geographic coordinates, Peninsular RSO, Borneo RSO and the state Cassini
  grids, plus a Kertau 1948 transformation for legacy maps.
- **Reference and tolerance:** the EPSG GN7-2 Hotine Oblique Mercator worked example, to 1 mm;
  round trips to 1 µm.
- **Limits:** grid-based transformations between old and new datums need JUPEM's published
  parameters. Until they are loaded, the deck labels any conversion through Kertau "± metres".

### B · Exploration

**E5 Prospectivity with uncertainty** (`py/prospectivity`, phase 0)
- **Does:** maps where a deposit is likely. Its inputs are:
  - digitised geology contacts;
  - DEM and radar lineaments (PALSAR-2, NISAR, Sentinel-1);
  - drainage;
  - known occurrences (Mindat, MRDS).
- **Method:** weights of evidence, and logistic regression with spatial cross-validation (blocked
  folds). The uncertainty is a bootstrap over training points.
- **Outputs:** probability and its spread per cell.
- **Reference:** a published weights-of-evidence worked example (Bonham-Carter); confirm in week 1.
- **Tolerance:** weights to 1e-6.
- **Limits:** with no public airborne magnetics or geochemistry for Pahang, this is a prospectivity
  hypothesis, and it says so. It never feeds a tonnage.

**E6 HVSR regolith thickness** (`py/hvsr`, phase 0)
- **Does:** estimates clay and saprolite thickness from passive seismic records taken by the scout
  rovers.
- **Method:**
  - H/V spectral ratio;
  - SESAME reliability criteria;
  - thickness H = Vs / (4·f₀), with Vs from calibration holes.
- **Reference:** the SESAME guideline examples, or the open-source `hvsrpy` test data.
- **Tolerance:** f₀ within 1% of the reference.
- **Limits:** thickness is only as good as the Vs calibration. Until stage-0 holes exist, Vs is a
  scenario input.

**E7 Value of information and "where next"** (`mc/voi.ts`, browser worker; phase 0)
- **Does:** tells PMC whether more data is worth buying, and where it is worth most.
- **Method:**
  - **EVPI** from runs already made: the mean of the best action per run, minus the best mean
    action.
  - **EVSI** for a candidate plan, by regressing each action's value on simulated measurements.
  - **The "where next" score** per cell: P(above cut-off) × (1 − P) × tonnes × margin, with a
    spacing rule.
- **References and tolerance:** the normal–normal two-action closed form for EVPI and EVSI, within
  3 Monte Carlo standard errors.
- **Limits:** EVSI by regression depends on the summary statistic chosen. The plan states which
  statistic, and the result carries its regression R².

**E8 Fleet planner** (`mc/fleet.ts`, phase 1)
- **Does:** allocates field work across the robot fleet.
- **Method:**
  - scout tasks: greedy allocation with distance-over-variance bids;
  - rig holes: a batch planner that maximises EVSI ÷ cost, where cost covers tramming time on the
    drone terrain, predicted drilling time and the risk of refusal;
  - every batch passes the permit gate (forest reserve, catchment, Orang Asli flags) and goes to a
    PMC geologist through `review/`.
- **Reference:** a reproduced example from the published distance-over-variance paper
  (Robotics 2025).
- **Limits:** jungle radio links drop out, so robots carry their task queue and safe-stop rules
  locally. The planner never assumes a live link.

### C · Resource

**E9 Volumetric Monte Carlo** (`mc/sampling.ts`, `mc/inplace.ts`, phase 0)
- **Does:** estimates contained metal early, while samples are still few.
- **Method:**
  - tonnes = area × thickness × dry density × the share above cut-off;
  - gold oz = t × g/t ÷ 31.1035;
  - leachable REE = t × TREO × the leachable fraction.
- **Grade:** a Bayesian lognormal:
  - log-mean from a Student-t;
  - log-variance from a scaled inverse χ²;
  - "effective n" when samples cluster.
- **Correlation:** a Gaussian copula ties thickness, grade and density together.
- **Reuse:** the existing seeded sampler in `volumetrics-model.ts` moves to the shared
  `sampling.ts`.
- **References and tolerances:**
  - posterior predictive moments against the closed form, within 3 standard errors;
  - the copula reproduces the target Spearman ρ within 0.01 at 100k draws;
  - the existing volumetrics tests still pass.
- **Limits:** the volumetric method ignores spatial structure. It hands over to E10 once a domain
  has about 30–50 well-spread samples.

**E10 Geostatistics** (`py/geostat`, using GSTools; phase 0 for kriging, phase 1 for simulation)
- **Does:** spatial estimation and simulation:
  - experimental and modelled variograms;
  - ordinary and simple kriging;
  - sequential Gaussian simulation with a normal-score transform;
  - N conditional realisations written to E11.
- **References and tolerances:**
  - variograms and kriging match GSLIB `gamv` and `kt3d` on `cluster.dat` to 1e-6;
  - simulations honour the data exactly at the data locations;
  - the ensemble histogram and variogram stay within ergodic fluctuation bands: the mean variogram
    is within 10% up to the range.
- **Limits:** kriging variance is a "where is the model blind" map, not a risk number.
  `map-model.ts` uses thin-plate splines and never feeds a resource.

**E11 Block store** (`mc/block-model.ts`, server object store, phase 1)
- **Does:** holds the block model, the mining equivalent of the reservoir grid.
- **Layout:** columnar, sub-blocked and chunked. It holds grade, density, domain, the geomet columns
  (leachable fraction, PRI, GRG, Wi, recovery, reagents) and class, for every realisation.
- **Reuse:** the chunked-grid codec from `seismic-store/`, generalised to categorical columns.
- **Tests:**
  - lossless round trip;
  - partial updates of columns and sub-volumes;
  - voxel rendering of 2 million blocks within the 3D long-task budget.
- **Limits:** whether the codec holds many categorical columns needs a spike in phase 0.

**E12 Classification** (`mc/classification.ts`, phase 1)
- **Does:** classifies resources as Inferred, Indicated or Measured, and reserves as Probable or
  Proved, with UNFC codes, all stored as data.
- **Method:** class criteria from data spacing, kriging slope and simulation spread, which PMC's
  geologists set.
- **Reference:** the 2025 UNECE–CRIRSCO bridging note. No mapping is hard-coded until it has been
  read.
- **Limits:** the deck proposes a class. Only a Competent Person classifies for public reporting.

### D · Method and mine plan

**E13 Method screens and ranking** (`mc/method.ts`, phase 0)
- **Does:** chooses a mining and processing method, and shows why.
- **Method:**
  - **Hard screens first, as data rows with sources.** For example: no in-situ leaching of clay
    without a proven confining "false floor" and stable slopes; no REE mining in permanent forest
    reserves.
  - **Then rank the survivors.** AHP turns PMC's workshop judgements into weights, accepted only
    when the consistency ratio is below 0.10. TOPSIS ranks the methods inside every Monte Carlo
    run.
  - **Output:** the probability that each method ranks first, and the reason each excluded method
    was excluded.
- **References and tolerance:** Saaty's AHP examples and Hwang and Yoon's TOPSIS example, to 1e-4.
- **Limits:** weights are PMC policy. The deck shows how sensitive the ranking is to them.

**E14 Cut-off and ultimate pit** (`mc/cutoff.ts`, `py/pit`, phase 1)
- **Does:** finds the economic boundary of the ore and the pit that maximises value.
- **Method:**
  - break-even cut-off grade from price, payability, royalty, recovery and cost (the royalty is a
    visible input: moving gold from 3% to 16% raises an illustrative 0.34 g/t cut-off to 0.39 g/t);
  - Lane's cut-off for a constrained mine;
  - ultimate pit by pseudoflow on block values, per realisation;
  - nested shells by a revenue factor;
  - open pit against underground by the break-even strip ratio.
- **Reference and tolerance:** MineLib UPIT instances, exactly the published optimum.
- **Limits:** pit slopes are precedence approximations. Geotechnical design is outside the deck.

**E15 Schedule** (`py/schedule`, phase 2)
- **Does:** schedules tonnes and grade by period, per realisation, under mining and plant capacity.
- **Method:** the precedence-constrained schedule problem (PCPSP) solved by mixed-integer
  programming or a heuristic, with a fitted surrogate for Monte Carlo.
- **Reference and tolerance:** MineLib schedule instances, within the published optimality gap.
- **Limits:** for small Pahang pits and leach panels, a period-by-period heuristic is expected to
  be enough. The plan proves that on MineLib before relying on it.

### E · Processing

**E16 Comminution** (`mc/plant/comminution.ts`, phase 0)
- **Does:** grinding energy and mill sizing.
- **Method:** Bond's law, W = 10·Wi·(1/√P80 − 1/√F80), with the standard correction factors.
- **Reference and tolerance:** the worked example (15.4 kWh/t), exact.
- **Inputs:** Wi is a block attribute. Buzwagi measured 17.2–18.7 against a design assumption of
  14.5–16.5, so Wi is never a deposit constant.
- **Limits:** no SAG model at screening grade.

**E17 Gold route selector and screening simulator** (`mc/plant/gold.ts`, phase 0)
- **Does:** picks a gold route and estimates its recovery.
- **Selector:** four ore attributes per block:
  - gravity-recoverable gold (GRG);
  - sulphide or refractory character;
  - preg-robbing index (PRI);
  - grade and tonnage.
- **Routes it chooses between:**
  - gravity;
  - CIL or CIP;
  - resin-in-leach (RIL) for preg-robbing ore;
  - flotation to concentrate;
  - heap leach;
  - refractory placeholder.
- **Simulator:**
  - gravity recovery;
  - first-order flotation;
  - leach in a CIL train of N tanks: unleached share = (1 + kτ/N)^(−N), with a PRI penalty;
  - solution losses;
  - cyanide balance and INCO detox demand;
  - cost scaling by the USBM power laws (capex ∝ T^0.745).
- **Reference and tolerances:**
  - the four Pahang mines' real routes, all correct;
  - Selinsing's reported recovery band (85.3–91.1%) reproduced from its reported head grade with
    the fitted grade–recovery curve;
  - the tank-train formula exact against the analytical result.
- **Limits:** this is screening grade. Thresholds such as GRG > 30% are PMC metallurgist inputs.
  Feasibility work exports to METSIM, SysCAD or HSC.

**E18 REE leach, purification and MREC** (`mc/plant/ree-front.ts`, phase 0)
- **Does:** carries every element through the front end of the REE plant.
- **Method:** per-element mass balance through:
  - desorption leach, with the leachable fraction per block;
  - impurity removal at pH 5.0–5.4, using sourced split fractions;
  - precipitation with bicarbonate or oxalate (oxalate at 1.5 mol per mol REE, plus an excess);
  - calcination.
- **Reagents:** ammonia, ammonium sulphate and oxalic acid by stoichiometry and by sourced
  consumption (0.7–0.8 t NH₃ per t REO; about 6 kg (NH₄)₂SO₄ per kg REO).
- **Residues:** thorium and uranium are tracked into the purification sludge, converted to
  activity and flagged against the 1 Bq/g threshold. The flag sits on the sludge, not the MREC.
- **References and tolerances:**
  - the Minerals 12(5):554 and Sci. Rep. 2025 splits, exact;
  - elements close to 1e-9 in every run;
  - activity constants checked against the regulator's method.
- **Limits:** no full aqueous speciation in phase 0. PHREEQC joins in phase 2, where pH set-points
  need it.

**E19 SX cascade designer and solver** (`mc/plant/sx-cascade.ts` in the browser; `py/sx` for
large solves; phases 0–2). This is the strategic engine: China banned the export of REE separation
technology in December 2023, and METSIM's standard SX modules were not built for REE batteries.
- **Cascade objects:** each binary split is an object holding:
  - the light and heavy keys;
  - the feed stage;
  - the O/A ratio and reflux;
  - stage counts for extraction, scrub and strip.
- **Cascade tree:** the objects chain into a tree:
  1. La–Ce | Pr–Nd+;
  2. Pr | Nd;
  3. light | Sm–Eu–Gd | heavy;
  4. Tb | Dy;
  5. Ho–Lu | Y, with naphthenic acid for Y.

  The tree's order is a user choice.
- **Designer (instant, phase 0):** answers update as the user drags O/A, reflux or purity through
  `edit-history.ts`. It runs three methods:
  - Fenske minimum stages, N_min = ln[(x_A/x_B)₁·(x_B/x_A)₂] / ln β;
  - Kremser per section;
  - McCabe–Thiele for a linear isotherm.
- **Solver (phase 1):** a stage-wise equilibrium solve for any number of elements:
  - log D = log K_ex + 3·pH + 3·log[(HA)₂]free;
  - free extractant falls with loading;
  - a proton and saponification balance per stage;
  - successive substitution with a Newton polish.
- **Dynamic mode (phase 2):** the same balances as ODEs, for operating plants.
- **Reagents:** 1.9–3.5 m³ of 9 M HCl and 0.6–1.2 t NaOH per t REO, as ranges.
- **References and tolerances:**
  - Fenske gives 34 stages for Pr/Nd at 99.9%/99.9% with β 1.5, and 36 with β 1.47: exact;
  - at total reflux the solver is within ±1 stage of Fenske;
  - linear-isotherm McCabe–Thiele agrees with Kremser exactly;
  - the 24-stage P507 bench split is reproduced with the published β;
  - stream compositions match the PrOMMiS UKy flowsheet within 1%.
- **Limits:** this is screening grade. Its quality is bounded by the β and K_ex data. The full table
  of adjacent-pair β values (P507/PC88A, D2EHPA and Cyanex 272, La to Lu plus Y) is the most
  important missing dataset. It comes from standard monographs in phase 0, then from shake-out
  tests with a lab partner in phase 2. Every SX result shows the source of its β.

**E20 Oxide to metal to magnet** (`mc/plant/metal.ts`, phase 0)
- **Does:** sizes molten-salt electrolysis.
- **Method:** charge 3F/M = 557 Ah/kg Nd at 100% efficiency. Energy = V × 557 ÷ (η × 1000)
  kWh/kg, calibrated to the cited ~8 kWh/kg at 60–70% efficiency. Nd₂O₃ is 85.7% Nd. The
  magnet step is a mass-and-price link to NdFeB, not a process model.
- **Reference and tolerance:** the Faraday constants, exact.
- **Limits:** cell voltage is a calibrated default, not a modelled one.

**E21 Monazite and xenotime front end** (`mc/plant/ree-hardrock.ts`, phase 2)
- **Does:** models the caustic or acid crack and thorium removal by phosphate at pH 5.5, for tin
  amang.
- **Reference:** the Steenkampskraal caustic-crack result (89% TREO recovery).
- **Limits:** handling licensed radioactive residue is a rule in the jurisdiction pack, not an
  engine.

**E22 Iron ore, bauxite, tin, sand and silica** (`mc/plant/beneficiation.ts`, phases 1–2)
- **Does:** models the simpler plants with grade–recovery curves, using the same mass-balance core:
  - **iron ore:** crush, screen and low-intensity magnetic separation for magnetite; tables and
    jigs for hematite;
  - **bauxite:** wash and screen. Bukit Goh raw ore carries 37.75% fines against a 30% limit for
    sea transport;
  - **tin:** jig and table, then the amang split by magnetic and electrostatic separation;
  - **silica:** scrub, attrition, deslime, spirals and magnetic separation.
- **Reference:** the Kuala Lipis Mozley-table test, which raised Fe by 11.10% and 7.02%.
- **Limits:** these are curves fitted to testwork, not physics. Each mineral's module states which
  test it was fitted to.

### F · Product and money

**E23 Prices and payability** (`mc/market.ts`, phase 0)
- **Does:** values each product.
- **Price decks:** versioned, with regional sets (China domestic, CIF Europe, CIF North America),
  because heavy-REE prices differ several-fold by region. The gold deck is centred on a long-term
  price, not spot.
- **MREC is valued three ways:** at a payability share; by the SEC-filed formula (floor price −
  separation cost) × oxide-equivalent quantity × recovery; and as separated oxides.
- **Product exits for REE:**
  - sell MREC;
  - toll separation;
  - own separation;
  - metal.
- **Correlations:** price is correlated with diesel and reagent cost.
- **Reference and tolerance:** the SEC exhibit formula, reproduced on its own example to the cent.
- **Limits:** toll fees and MREC specifications are unpublished. They show "needs quote" until a
  buyer supplies one.

**E24 DCF, royalty and tax** (`mc/economics.ts`, `mc/royalty.ts`, phase 0)
- **Does:** the annual after-tax DCF for every realisation.
- **Royalty engine** (types as data, extending `deck-config.ts`):
  - flat ad valorem rates;
  - gazetted changes with effective dates;
  - progressive price bands;
  - "higher of invoice or reference price";
  - revenue-sharing splits.
- **Cash lines:**
  - Malaysian corporate tax at 24%;
  - capital and sustaining capital;
  - closure, with the trust fund up front and the cagaran (security deposit) as locked cash;
  - PMC entitlement separate from statutory royalty.
- **Outputs:**
  - P90/P50/P10 NPV and P(NPV>0);
  - IRR range and payback;
  - CVaR of the worst 10%;
  - a tornado chart;
  - go / stop / sample-more against PMC's written thresholds.
- **References and tolerances:**
  - the two published studies, NPV within 0.5% and IRR within 0.1 point;
  - royalty test vectors for each rate type, exact to the sen;
  - Perak's RM111 m at 12% reproduces the implied value per tonne.
- **Limits:** royalty rates by mineral are not public. Each rate row ships with its source and a
  "PMC to confirm" status until PMC's legal team signs it.

**E25 Closure liability** (`mc/closure.ts`, phase 1)
- **Does:** prices closure bottom-up: disturbed hectares by category × unit rate, plus monitoring
  years × annual cost, plus indirect costs.
- **Presets:**
  - WA MRF-style;
  - Nevada SRCE-style;
  - PMC custom.
- **Outputs:**
  - liability against assurance held, per tenement;
  - footprint metrics beside profit: hectares per koz or per t REO, waste, reagents, water and
    residue activity.
- **Reference and tolerance:** a WA MRF worked liability example, exact.
- **Limits:** Malaysia publishes no unit rates. The foreign presets are labelled as foreign.

### G · Operations, royalty, traceability and closure

**E26 Monthly return and F-factors** (`mc/ops/reconcile.ts`, phase 1)
- **Does:** reconciles each operator's production against the resource model.
- **Return formats:** one schema with two levels:
  - minimum: weighbridge tickets and a monthly survey;
  - rich: a fleet-system export plus the F-series.
- **Method:**
  - F1, grade control against the model;
  - F2, mill against grade control, adjusted for stockpiles;
  - F3 = F1 × F2;
  - each mine's own definitions are stored with its numbers.
- **Reference:** the arithmetic in published AusIMM examples, exact. Selinsing's quarters serve as
  live public data.
- **Limits:** no public source shows a government auditing royalties with F-factors. This is the
  deck's own method, and it is presented as one.

**E27 Independent volume checks** (`py/volumes`, phase 1)
- **Does:** checks reported tonnes against measured volume change × density, from drone or stereo
  satellite DEMs.
- **Method:** survey error is propagated, so a mismatch is flagged only beyond the measurement's
  own uncertainty.
- **Reference:** a synthetic DEM pair with a known excavated volume, recovered within the stated
  survey error. Then a real public pit pair (Kuantan bauxite on stereo imagery), if licences allow.
- **Limits:** ground control points decide accuracy. Without them, the error bar says so.

**E28 Royalty assessment and risk score** (`mc/ops/royalty-audit.ts`, phase 1)
- **Does:** computes what each operator owes and which operators to audit.
- **Assessment:** quantity × quality × reference price × rate table, against the operator's
  payment.
- **Risk score per operator from:**
  - persistent F1/F2 drift below 1;
  - volume mismatches;
  - assay disagreement above tolerance (1% by default, Ecuador's rule);
  - late returns.
- **Output:** an audit queue for a small team.
- **Linked documents:** no downstream document passes without a matching upstream record, as
  Indonesia's SIMBARA requires. The chain is tenement → plan → return → haulage permit → JMG
  export licence → royalty.
- **Reference:** the public claim checks (Selinsing passes; Bukit Ibam's stated numbers are
  inconsistent).
- **Limits:** a flag is a query, not an accusation. The wording in the product says so.

**E29 Lot genealogy and mass balance** (`mc/ops/lots.ts`, phase 1)
- **Does:** traces each lot as ISA-95 material lots with genealogy.
- **Gold chain:** pit block → ore parcel → stockpile → mill period → doré pour → sealed shipment →
  refinery receipt → bar → Pahang Gold product. Au in must equal Au out within the assay tolerance.
- **REE chain:** clay block → leach panel → PLS batch → sludge (Th/U) → MREC drum → oxide lots. The
  check is a per-element balance.
- **Bulk chain:** pit → geofenced stockpile → washing plant → port → export licence.
- **Fields:** LBMA- and OECD-compatible fields for gold, and EU-passport-ready fields for REE.
- **Reference:** a balanced synthetic chain closes. An injected 2% leak is flagged at the right
  node.
- **Limits:** a certificate is only as good as the custody events behind it. Weak links are named
  on the certificate.

**E30 Closure monitoring** (`py/closure-monitor`, phase 1)
- **Does:** tracks rehabilitation per closure domain.
- **Signals:**
  - Sentinel-2 NDVI trends;
  - drone LiDAR canopy height;
  - field species plots against a local reference forest;
  - water-quality series with trigger levels.
- **Domains:** each closure domain carries a status from active to accepted, plus its assurance
  instruments and release events.
- **Output:** the progressive rehabilitation ratio, plotted against the closure plan.
- **Reference:** a public NDVI series for Kuantan's 2016 bauxite land and for the Raub site,
  reproduced from Sentinel-2 by a documented script.
- **Limits:** NDVI saturates in the tropics, so the deck never releases a bond on NDVI alone.

**E31 Watch: illegal mining triage** (`py/watch`, phase 0 on public imagery)
- **Does:** ranks possible illegal mining sites.
- **Inputs:** GFW integrated alerts (RADD, GLAD, DIST-ALERT) and Sentinel-1 change.
- **Classifier:** fine-tuned from the Earth Genome mining detector on Malaysian look-alikes (oil
  palm, rubber and durian replanting, quarries, sand and tin workings, landslides).
- **Output:** ranked alerts with before/after images and an evidence pack.
- **Scope:** PMC tenements and state land. The watch feeds Forestry and MySA rather than
  duplicating them.
- **Reference:** the detector's published holdout metrics, reproduced. Then the real Kechau and
  Sungai Yu detections in public imagery.
- **Limits:** no Malaysian accuracy figure is published until field-verified labels exist.

### H · Robot fleet

**E32 Auger rig simulator** (`mc/rig-sim.ts`, adapted from `drilling-sim.ts`; phase 0)
- **Does:** simulates a robot auger rig, second by second, as `drilling-sim.ts` does for an oil
  rig.
- **Method:**
  - torque grows with flight length in contact, crudely 0.5–1 kN·m per metre of 150 mm auger in
    stiff clay;
  - push and pull;
  - corestones and refusal;
  - a seeded "truth" profile hidden until the debrief, exactly as in `drilling-sim.ts`.
- **Uses:** produces synthetic MWD for E34 and synthetic holes for the planner tests.
- **Reference:** the existing `drilling-sim.ts` tests' pattern (truth hidden, seed reproduces).
  The torque model is calibrated on stage-0 contractor holes.
- **Limits:** until stage 0, the torque coefficients are scenario inputs.

**E33 Anchor capacity** (`mc/rig-anchor.ts`, phase 1)
- **Does:** checks the rig's helical anchors as they go in.
- **Method:** Q_ult = K_t × installation torque (Hoyt and Clemence), cross-checked by bearing,
  Q ≈ A·N_c·s_u.
- **Output:** a live capacity check on every anchor.
- **Reference:** the published K_t correlation, with a site K_t fitted from pull tests in stage 1.
- **Limits:** published K_t underestimates capacity at low torque and overestimates it at high
  torque. The site fit replaces it.

**E34 MWD lithology and refusal** (`py/mwd`, phase 1)
- **Does:** classifies material from drilling data:
  - clay;
  - saprolite;
  - corestone;
  - "refusal ahead".
- **Features:** penetration rate, torque, thrust, rpm and vibration, plus hole coordinates.
- **Model:** a random forest first.
- **References:**
  - synthetic holes from E32 (accuracy on a held-out set);
  - then twin holes against contractor logs in stage 1.
- **Limits:** no MWD study for augers in tropical regolith exists. The published 98.45% is for
  blastholes and is not quoted as ours.

## Every mineral, end to end

Every mineral runs the same seven engine types:

1. evidence;
2. resource;
3. method;
4. plan;
5. process;
6. value;
7. operations.

What changes between minerals is the physics inside each engine and the product at the end. Gold
and REE land first, together.

| Mineral | Explore and prove | Process to product | Price and royalty | Operate and trace | Phase |
| --- | --- | --- | --- | --- | --- |
| **Gold** | Orogenic gold in the Bentong–Raub suture belt; E5 targets; pathfinder and auger geochem; E9 → E10 | E16 + E17: gravity, CIL/CIP, RIL, flotation concentrate, heap leach; Miller and Wohlwill refining as a toll step | Long-term deck; royalty scenarios 5 / 10 / 16% until PMC confirms | Doré to bar chain; refinery assay within 1%; cyanide (WAD ≤ 50 mg/L Code limit) as first-class fields | 0 |
| **REE (ionic clay)** | E6 regolith thickness; total REE by pXRF; **leachable fraction by ammonium sulphate desorption**; E9 → E10 | E18 leach → purify → MREC; E19 SX; E20 metal | Regional decks; four exits; royalty scenarios 7.7 / 10 / 15% | Per-element lot balance; Th/U in residues; water triggers for NH₄⁺, SO₄²⁻, REE and pH | 0 |
| **Iron ore** | Ground magnetics (Merapoh found 4 major and 8 possible minor bodies); E9 | E22 magnetic separation or gravity | 62% Fe index; royalty from PMC's table | Stockpile geofences; haulage permits (the Raub trailer case) | 1 |
| **Bauxite** | Auger grids on basalt laterite, 5–10 m; E9 | E22 wash and screen; fines against the 30% transport limit | FOB Kuantan at ~44% Al₂O₃ and ~3% SiO₂ | JMG storage licences; plant inflows (the Gebeng channel) | 2 |
| **Tin** | Alluvial auger to bedrock; E9 | E22 gravity, then the amang split; monazite → E21 | MSC realised price | Amang radiation rules | 2 |
| **Sand and silica** | Bathymetry and vibracore; size and chemistry | E22 scrub → spirals → magnetics | Silica: NIMP 2030 high-purity target; river sand: federal export gate | Federal export gate modelled separately from state royalty | 2 |

## The deck

### Modules

The modules are tiles on a magnetic grid and shell of the same design as the subsurface deck's. Every tile declares the
signals it listens to and emits. A tile with nothing to show says what is missing and which engine
or data would fill it. No tile ever shows an invented number.

| # | Tile | Stage | Built from | Engines |
| --- | --- | --- | --- | --- |
| 1 | Globe and tenements | All | `Globe.tsx`, `gis-layers.ts`, `crs.ts` | E4; masks; jurisdiction pack |
| 2 | Data sources | Evidence | `DataSources.tsx`, `files/`, `normalise/`, `integration/` | Drillhole CSV, lab certificates, OMF, ERML, GeoParquet, COG/STAC |
| 3 | Samples and custody | Evidence | `known.ts` | E1, E3 |
| 4 | Drillholes | Evidence | `trajectory.ts`, `Section3D.tsx`, `Site3D.tsx` | E2 |
| 5 | Geophysics and imagery | Explore | `seismic-store/`, `Attributes.tsx` pattern | E6; radar and LiDAR |
| 6 | Targets | Explore | `volumetrics-model.ts` sampler | E5, E7 |
| 7 | Fleet and rig | Explore | `LiveDrilling.tsx`, `RigView3D.tsx`, `drilling-sim.ts` | E8, E32–E34 |
| 8 | Block model | Prove | `earth-model.ts` pattern; WebGPU voxels | E10, E11 |
| 9 | Resource | Prove | `volumetrics-model.ts` (P90/P10, tornado), `review/` | E9, E12 |
| 10 | Method and pit | Choose, extract | `Designer.tsx`, `design-builder.ts` | E13, E14 |
| 11 | Schedule | Extract | `TimeRail.tsx`, `timeline.ts` | E15 |
| 12 | Flowsheet | Process | `Nodal*.tsx` network UX, `WhatIfBar.tsx` | E16–E18, E20–E22 |
| 13 | SX designer | Process | `edit-history.ts` sliders | E19 |
| 14 | Product and market | Value | — | E23 |
| 15 | Economics and decision | Value | `monteCarlo`, `tornado` | E24, E7 |
| 16 | Closure and environment | Close | `integrity-model.ts`, `Barriers.tsx` patterns | E25, E30 |
| 17 | Operations and reconciliation | Operate | `LiveFromStore.tsx` | E26, E27 |
| 18 | Royalty, lots and audit | Collect, trace | `review/` threads and status | E28, E29 |
| 19 | Watch | Close and watch | Globe layers | E31 |
| 20 | Review and gates | All | `Review.tsx`, `review/` | Gates: explore → scope → PFS → FS → licence → operate → close |

### Signals

The six signals of the subsurface deck keep their meaning and colour:

- **Place** (violet) is the tenement or site.
- **Object** (orange) is the selected block, interval, sample or unit.
- **Depth** (cyan) is the downhole position.
- **Time** (lime) is the schedule period, or the mine's history.
- **View** (white) is the camera and the slices.
- **What-if** (magenta) is an edit not yet applied.

Only three signals are new, each with one colour that means nothing else:

| Signal | Meaning | Colour |
| --- | --- | --- |
| **Realisation** | Which version of the deposit, and its seed | coral |
| **Stream** | A flow in the flowsheet: tonnes, grade, elements | teal |
| **Lot** | A material lot and its genealogy | gold |

### Scenarios that define done

1. **Block to bar.** Click a block in 3D. The flowsheet lights the stream it feeds, the economics
   tile shows its contribution to NPV, the royalty tile shows what the state collects from it,
   and the lot tile shows which doré pour it reached.
2. **Drag the unknown that matters.** Drag the leachable fraction. The NPV distribution, the
   tornado, the best REE product exit and the "where next" map all move, live. Nothing commits
   until it is applied.
3. **Scrub realisations.** Step the realisation. The block model, the pit shell, the schedule and
   the NPV point move together. The lens reads the seed.
4. **Design a separation.** Drag β, O/A or the target purity in the SX designer. Stage counts,
   reagent use, capex and NPV update, and the McCabe–Thiele diagram redraws.
5. **Run the mine life.** Scrub the time rail from first ore to closure. The pit deepens, the
   waste grows, rehabilitation follows, royalty accumulates, and closure liability tracks the
   bond held.
6. **Approve a batch, watch it drill.** A geologist approves a sampling batch. The permit gate
   clears it, the rig plan appears on the globe, and a (simulated or real) hole streams MWD into
   the rig tile.
7. **A monthly return arrives.** F-factors compute, the volume check draws its error bars, the
   operator's risk score updates, and a query enters the audit queue if it should.
8. **Pour to certificate.** A doré pour's refinery assay is reconciled within 1%, and the bar
   certificate shows every link with its evidence.
9. **Fly to another state.** The deck re-binds to the new jurisdiction pack: royalty types,
   datums, masks and language. Tiles without data say what is missing.
10. **Replay Selinsing.** Step through the public drill releases in order. The decision curve,
    the route and the VOI tell the story the real mine lived.

## Data model and standards

### Core objects

| Object | Key fields | Standard it maps to |
| --- | --- | --- |
| Tenement | id, jurisdiction, licence type, holder, polygon, validity, OMS expiry, conditions | ERML `MiningFeatureOccurrence`; Landfolio-style cadastre |
| Collar, Survey, Interval | hole id, x/y/z with CRS, azimuth and dip, from–to, lithology, oxidation state, organic carbon | OMF; Leapfrog CSV |
| Sample, Assay, Certificate | sample id, interval, method, element, value, unit, detection limit, lab, certificate hash | ERML `EarthResourceMaterial` |
| QA/QC item | type (CRM, blank, duplicate), expected value, batch, verdict | — |
| Domain | id, geometry, estimation rules | — |
| BlockModel | id, version, grid, sub-blocks, columns, realisation set, lineage | OMF v2; Seequent Evo Block Model API |
| Plan, Period | method, pit shell or panel, tonnes and grade by period, realisation | — |
| Flowsheet, Unit, Stream | unit graph, parameters with sources, per-element flows | METSIM/SysCAD stream tables (export) |
| Product, PriceDeck | spec, payability, region, date | — |
| Case | inputs, seed, engine versions, outputs, decision, sign-off | OSDU-style record envelope |
| Return | tenement, month, mined, milled, grades, stockpiles, F-factors, definitions | ERML `MiningActivity`, `Production` |
| Lot | id, parents, mass, assays, location, custody events | ISA-95 material lot; LBMA/OECD fields |
| RoyaltyAssessment | return, rate rows used, reference price, amount, variance | — |
| ClosureDomain | type, area, status, cost, assurance, monitoring series | — |
| RobotRun, Hole | robot, plan, track, MWD stream, samples, refusal | OPC UA (later) |

### The standards

- **Regulator exchange:** EarthResourceML (ERML) and ERML-Lite 2.0.
- **Catalogue:** an OSDU-shaped record envelope (kind, id, ACL, legal tags, ancestry, data),
  without running an OSDU server. Mining has no deployed OSDU yet, and the repo already speaks the
  envelope (`osdu.ts`, `review/osdu-store.ts`).
- **3D models:** OMF v2 read and write, OMF v1, and the Evo Block Model API.
- **Plant data:** OPC UA with the ISA-95 companion specification.
- **Reporting:** CRIRSCO classes and UNFC codes, as data.

### Jurisdiction packs

**A jurisdiction pack is versioned data, not code.** It holds:

- the statute and licence types;
- the authority and the state vehicle;
- royalty rows by mineral, with effective dates and sources;
- export flags;
- no-go categories;
- the classification code;
- datums, units and locales.

Every pack ships with **golden tests**: a set of cases whose royalty, masks and gates are known.
A pack cannot be released until its golden tests pass and its legal reviewer has signed it in
`review/`. Pahang v0 ships in phase 0, built from the rules in the POC report. Pahang v1 ships in
month 2, signed by PMC legal.

## Architecture

### An independent application

**The mine deck is its own product, in its own repository.** It does not import from
subsurface-workbench at build or run time, and a change in one never breaks the other. It has its
own release cycle, hosting, tenants and licensing. Being separate matters for three reasons:

- PMC and later state clients get a product of their own, which they can host on-premises;
- the two products can be sold, priced and contracted separately;
- the mining platform can grow (server, Python workers, robot fleet software) without weighing on
  the subsurface deck.

**What it takes from the workbench is a one-time port, not a dependency.** The proven,
domain-neutral pieces are copied in at a recorded workbench commit, with their tests, and from then
on belong to the mine deck:

| Ported piece | From (workbench) | Why |
| --- | --- | --- |
| Provenance | `known.ts` | `reported` / `derived` / `absent` on every value |
| What-if history | `edit-history.ts` | Apply, discard, undo, redo |
| Review and sign-off | `review/` (revision hash, status, threads) | Geologist and legal gates |
| Signal bus | `state.ts`, generalised event types | Tiles react to each other |
| Jobs contract | `storage/jobs.ts` | Python workers behind `/jobs` |
| Coordinates and maps | `crs.ts`, `gis.ts`, `gis-layers.ts` | Then extended with GDM2000 and RSO |
| Config | `deck-config.ts` | Then extended with jurisdiction packs |
| Desurvey | `trajectory.ts` | Minimum curvature, already checked to 2.6 mm |
| Seeded sampling | the sampler in `volumetrics-model.ts` | Then extended with lognormal, PERT and copula |
| Rig simulator pattern | `drilling-sim.ts` | Basis for E32 |
| Chunked grid codec | `seismic-store/` | Basis for the block store |
| Deck shell | tiles, grid, rails, lens, ⌘K, theme tokens | Same feel, its own code |

Each ported file keeps a header naming its origin commit. The workbench's tests for that file come
across with it and must pass before the file is changed. After the port the two code bases diverge
freely. Fixes that matter to both are carried across by hand and noted in each changelog.

### Repository layout

- **`apps/mine-deck`:** a Vite single-page app; the deck itself.
- **`packages/engines`** (`mc` in the engine list):
  - `drillhole`, `qaqc`, `ledger`, `inplace`, `voi`, `method`, `cutoff`;
  - `block-model`, `classification`;
  - `plant/*` (comminution, gold, ree-front, sx-cascade, metal, beneficiation);
  - `market`, `economics`, `royalty`, `closure`;
  - `ops/*` (reconcile, royalty-audit, lots);
  - `rig-sim`, `rig-anchor`, `fleet`;
  - the adapters `erml`, `omf` and `evo`.
- **`packages/platform`:** the ported domain-neutral pieces above (provenance, history, review,
  signals, jobs, CRS, GIS, config, sampling).
- **`server/`:** the API, event store and job service.
- **`workers/`:** the Python workers behind the `/jobs` contract. Job types:
  - `prospectivity`, `hvsr`, `geostat-estimate`, `geostat-realisations`;
  - `pit`, `schedule`;
  - `sx-solve`, `flowsheet-mc`;
  - `volumes`, `closure-monitor`, `watch`, `mwd-train`;
  - `omf-export`.

  Every job writes its seed, its engine version and the hashes of its inputs.
- **`fleet/`:** robot-side software (ROS 2 nodes, MWD logger, safe-stop rules, event sync).
- **`fixtures/`** and **`docs/`:** the reference datasets with their source records, and the plans.
- **`tools/`:** its own budgets, fuzzing, stress and throttle tools, modelled on the workbench's.

The browser `compute/` worker keeps the instant work: volumetric Monte Carlo, VOI on cached runs,
the Fenske, Kremser and McCabe–Thiele sliders, and the DCF.

### Server

- **Database:** Postgres with PostGIS. It holds an append-only, hash-chained event store and
  projections.
- **Object store:** block-model chunks, imagery tiles and OMF files.
- **Job service:** implements `/jobs`.
- **Tenancy:** each tenant is a separate data partition with its own keys and jurisdiction pack.
- **Hosting:** a Malaysian cloud region or PMC's own premises. Residency is set by state IT policy
  and the contract, because Malaysia's PDPA generally does not apply to government agencies.
- **Field devices:** robots and tablets write events locally and sync. Derived models are always
  computed on the server. A what-if made offline replays as edit-history steps on sync.

### Budgets

The app's own `tools/budgets.mjs` sets:

- initial JS for the page;
- worker size;
- a 2-million-block voxel view inside the 3D long-task budget (200 ms);
- an SX designer slider response under 16 ms for a 100-stage cascade;
- a 10,000-run chain Monte Carlo (volumetric → DCF) under 2 s in the worker.

Its own stress and throttle tools run against it.

## Robot fleet programme

The fleet has three roles:

- **Drone:** LiDAR terrain under canopy, access planning and stockpile surveys.
- **Scout rovers (many, cheap):** HVSR, gamma, magnetics and shallow auger.
- **Sampling rigs (few):** 10–30 m holes chosen by E8 and approved by a geologist.

The hard problem is torque, not weight. Anchoring the rig with helical anchors solves hold-down.
Pull-back is the hidden design load.

| Target | Mass | Power | Torque | Push / pull | Method | Anchors |
| --- | --- | --- | --- | --- | --- | --- |
| 10 m | 1.0–1.5 t | 15–30 kW, battery-electric | 3–4 kN·m | 40 / 60 kN | Solid-stem auger + dual-tube push | 2 × 250 mm helical |
| 20 m | 2–3 t | 35–50 kW | 5–8 kN·m | 80 / 100 kN | Hollow-stem auger or push–auger hybrid | 2–4 helical |
| 30 m | 3–5 t | 60–100 kW, diesel-hydraulic or hybrid | 10–16 kN·m | 120 / 200 kN | Hollow-stem (CME-55 class) or mini-sonic | 4 helical or mass |

| Stage | Months | Work | Exit test |
| --- | --- | --- | --- |
| 0 · Calibrate | 0–3 | Contractor auger, aircore or sonic holes to 10–30 m at 5–10 sites chosen from scout and HVSR data; a clip-on MWD kit (pressure transducers, depth encoder, IMU) on the contractor rig | Torque-vs-depth curves per material; full profiles to 30 m; E32 calibrated |
| 1 · Rig in the loop | 3–9 | Buy a 1.5–2.5 t remote-walking mini crawler; electro-hydraulic valves on CAN; MWD logger; helical anchor kit with bridge beam; e-stops; geofence; remote supervision | Anchor pull tests give a site K_t; twin holes against the contractor agree on depth and lithology |
| 2 · Automate | 9–18 | Rod and liner carousel; liner capping and QR tagging; onboard pXRF cradle; autonomous tramming; formal safety case | 1,000-cycle rod-handling test; e-stop latency; correct behaviour on loss of comms |
| 3 · 30 m and fleet | 18–36 | 3–5 t hollow-stem or mini-sonic robotic rig with an OEM partner; fleet dispatch; modular off-track transport | Depth, recovery and depth-registration error against contractor holes; refusal-detection accuracy |

**Safety:**

- design to ISO 17757 (autonomy) and ISO 15817 (remote control);
- a safety PLC separate from the autonomy computer;
- dual-channel e-stops;
- torque-limit and over-pull interlocks;
- an exclusion zone around the rotating string;
- person and wildlife detection before tramming;
- DOSH consulted before stage 1 fieldwork;
- **the permit gate blocks every field plan that lacks a permit record.**

**Sample handling:**

- each 1–1.5 m liner is capped, tagged, photographed and spot-scanned by pXRF every 0.25–0.5 m;
- duplicates, blanks and CRMs go in at the rates PMC sets;
- every step is an E1 event.

**Partners:**

- plantation robotics groups (Meraque, EarthSense with SD Guthrie) for test tracks and
  ruggedisation;
- local site-investigation contractors for stage 0;
- a drill OEM for stage 3.

## Phases

Each phase ends with something working, screenshotted at 1440×1000 in both decks, and every engine
it adds meets [the standard](#the-standard-every-engine-meets).

### Phase 0 · The PMC demonstration (7 December 2026 – about 8 January 2027)

**What PMC sees: every stage of the chain running on real public data, for gold and REE, with one
area worked end to end.** The area is the Lipis corridor, about 4.00–4.45°N, 101.45–102.05°E. It
holds Selinsing, Penjom, the Sungai Wang REE pilot, and the Kechau and Sungai Yu illegal-mining
hotspots.

**Real data in the demo.** Operations modules run on public operations data:

- Selinsing's quarterly production;
- Perak's and Pahang's published royalty totals;
- real Kechau detections;
- the Sentinel-2 series over Kuantan's bauxite land.

**REE inputs.** Grade and leachable fraction are scenario inputs, because no public Pahang REE
grades exist. The processing chain behind them is real and checked.

**Tiles still to come.** Tiles whose engine lands later show what they will hold and the phase
they land in. They show no numbers.

| Week | Dates | Evidence and resource | Process and value | Operations and watch | Deck and platform | Robot | Done when |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 7–13 Dec | Confirm the reference datasets (Selinsing hole tables, MineLib, GSLIB, published studies) and write their source records; extract Selinsing and Penjom data with page refs; **freeze the pre-registration** (priors, thresholds, price decks, engine versions, hashed) | E16 Bond; E18 element balance; E20 Faraday; E23 price decks; E24 DCF reproduces the first published study | Return and claim-check schema; pull the public figures | New repository; port the workbench pieces at a recorded commit, with their tests; `apps/mine-deck` shell; `packages/engines`; E4 datums; Pahang pack v0; area pack (layers with licences and hashes) | Drone flight plan on permitted land; scout bring-up; E32 from `drilling-sim.ts` | Reference tests for E4, E16, E18, E20 and E24 pass in CI |
| 2 | 14–20 Dec | E2 desurvey and compositing; E3 QA/QC; E9 Bayesian lognormal and copula; E10 kriging against GSLIB | E17 route selector picks all four Pahang routes; E19 designer (Fenske, Kremser, McCabe–Thiele) | E26 on Selinsing quarters; E28 claim checks | Tiles 1, 3, 4, 9, 12, 13, 15; new signals; lineage on `Known`; event store prototype | Scout transect: HVSR, gamma, magnetics; E6 on it | Replay curve runs; SX designer reproduces Fenske and the 24-stage bench split |
| 3 | 21–27 Dec | E5 prospectivity over the corridor; E7 VOI and "where next"; synthetic twins (gold and REE, 200–500 each) | E19 stage-wise solver (first version) against PrOMMiS; four REE exits; Th flag; E13 screens and ranking | E31 watch on Kechau and Sungai Yu; E30 NDVI series | Tiles 6, 10, 14, 16, 17, 18, 19; scenarios 1, 2, 4 and 10 | E32 synthetic holes in tile 7; optional clip-on MWD on a contractor hole | All six proof tests produce results; **PMC geologist previews the priors and labels** |
| 4 | 28 Dec – 3 Jan | Freeze; re-run everything from the seed; independent recalculation of each engine | Second published study reproduced | Audit pack | Screenshots in both decks; budgets; README *Calculations*, *Known approximations*, *Limitations*; dry runs | Field day: stations and simulated holes appear in the deck | Demo script rehearsed twice; month-2 to month-6 proposal ready |

**The cut line is decided now, so the demo is not rushed later.** If week 3 slips, these items
move to month 2 in this order:

1. E19's stage-wise solver (the designer stays);
2. the second published study;
3. E30;
4. E5 (the targets tile then shows the known-deposit layer only).

These never move:

- the pre-registration;
- the Selinsing replay;
- the route check;
- the DCF reproduction;
- the SX designer;
- the evidence labels.

#### Proof tests

All proof tests are pre-registered: priors, thresholds, price decks and engine versions are frozen
and hashed before any data is loaded.

| Test | Mineral | Data | Measures | Pass mark |
| --- | --- | --- | --- | --- |
| A · Selinsing replay | Gold | NI 43-101 report and drill releases in release order | Samples to a stable "go" and a stable route, compared with the real outcome (built; flotation concentrate) and the drilling actually done | Settles on "go" and on flotation before the last batch; reported with the batch it settled at |
| B · Four-mine routes | Gold | Public descriptions of Selinsing, Penjom, Raub and Bukit Ibam | Route selector against reality | 4 of 4 |
| C · Synthetic twins | Gold, REE | 200–500 simulated deposits each, about half uneconomic | Samples to the correct decision, VOI plan against a regular grid; wrong-decision rate | Reported with its confidence band, whatever it is |
| D · Published study | Gold, REE | Two public studies with cash-flow tables | E24 from their stated inputs | NPV within 0.5%; IRR within 0.1 point |
| E · SX batteries | REE | Published β values; the 24-stage bench; Aclara's scale | Stage counts and split | Fenske exact; bench split reproduced; plant scale within a factor of 1.5 |
| F · Claim checks | Gold, REE, bauxite | Public figures (Selinsing, Bukit Ibam, Perak, Pahang output) | Flags the right items | Selinsing passes; Bukit Ibam flagged; Pahang output flagged as needing year and scope |
| G · Rig simulator | Robot | E32 synthetic holes | Refusal detection and lithology accuracy of E34 | Reported on a held-out set |

#### Demo storyline (about 45 minutes)

1. **The chain** (5 min). The globe flies to Lipis. Masks remove forest reserves, catchments and
   Krau. The tenement layer shows what is open.
2. **Gold, from hole to bar** (12 min). The Selinsing replay runs batch by batch, and the
   decision settles. The route selector explains flotation, then shows Penjom's RIL and Raub's
   CIL. The DCF moves with each royalty scenario. A reproduced published study shows the
   economics are right. The quarterly ounce check comes next, then a doré-to-bar chain.
3. **REE, from clay to oxide** (12 min). A Sungai Wang-style block runs through leach,
   purification and MREC. The SX designer runs live as β and O/A are dragged. Next come the four
   exits under regional prices and the thorium flag on the sludge. The tornado shows the leachable
   fraction first, so the first money goes to desorption tests.
4. **Where next** (5 min). The VOI map and the synthetic-twin result: the samples saved, with
   their confidence band.
5. **After the mine opens** (6 min). The F-factor and claim checks on public figures. The watch
   ranks real Kechau detections. The NDVI series shows Kuantan's bauxite land.
6. **The fleet** (3 min). The scout transect and HVSR thickness, then a simulated rig hole
   streaming MWD.
7. **What we ask of PMC** (2 min). The data list and the blind test for month 2.

### Phase 1 · The PMC project (January – June 2027)

| Month | Goal | Main work | Acceptance test |
| --- | --- | --- | --- |
| 1 (Jan) | Agree | Demo follow-up; data-sharing and hosting agreement; scope sign-off | PMC agrees scope, data access and hosting |
| 2 (Feb) | Onboard | Malaysian hosting or on-premises; PMC tenements, official forest and catchment polygons, drill and assay data, royalty schedule; Pahang pack v1 signed by PMC legal; AHP weighting workshop; **blind back-test on one PMC tenement whose answer PMC's geologists hold back**; robot stage 0 | Blind test result recorded and signed by both sides; pack v1 golden tests pass |
| 3 (Mar) | First VOI-guided programme | One gold block and one REE block: VOI plan against PMC's usual plan on paper, then in the field; custody through the app; buy the stage-1 crawler; iron-ore module (E22, magnetics, 62% Fe pricing); E10 simulations; E11 block store | 100% of samples carry custody records; plan comparison recorded |
| 4 (Apr) | Re-decide on real results | Fire assay and gold testwork (PRI, GRG, Wi); total REE plus ammonium-sulphate leach; geostatistical realisations where samples allow; E14 pits; first operator monthly return through E26 | Decision per block recorded with its EVSI, cost and seed |
| 5 (May) | Full chain on PMC cases | Value one tender block; claim-check one partner (production against royalty against pit growth, E27 and E28); Pahang Gold lot pilot (E29); one bauxite or iron-ore haulage chain; E25 and E30 on a legacy site; robot rig in the loop at 10–15 m | PMC uses one valuation and one audit output in an internal decision |
| 6 (Jun) | Validate and hand over | Validation report: samples, cost and weeks against PMC's baseline; rig holes against contractor twins; watch and reconciliation precision on verified cases; training; commercial terms | Measured savings with ranges, signed by both sides |

### Phase 2 · Platform v1 (July – December 2027)

- **Platform:**
  - production for PMC;
  - OPC UA and historian ingest with one pilot operator;
  - ERML and OMF export;
  - the Evo Block Model API adapter;
  - E15 schedules with surrogates.
- **Processing:**
  - sand and silica, bauxite and tin modules (E22, E21);
  - PHREEQC in E18;
  - **first β shake-out tests with a lab partner**, to calibrate E19 on Malaysian feed.
- **Robot:** stage 2 begins, with rod and liner automation.
- **Markets:** a Perak pilot on an MB Inc jurisdiction pack.
- **Done when:**
  - PMC runs monthly returns through the deck;
  - E19 is calibrated on measured isotherms;
  - the Perak pack passes its golden tests.

### Phase 3 · Many tenants (January – June 2028)

- **Platform:**
  - multi-tenant hardening;
  - the risk-based audit queue;
  - EU-passport-ready REE lots and LBMA-compatible gold records;
  - E19's dynamic mode for operating plants;
  - gold plant twin recalibration from operator data.
- **Robot:** two rigs, one operator; formal safety case.
- **Markets:** Kelantan and Terengganu.
- **Done when:**
  - two states run on their own packs and partitions;
  - one operating plant's model tracks its data within the stated error.

### Phase 4 · ASEAN-ready (July – December 2028)

- **Platform:**
  - exports aligned with the ASEAN Minerals Information System;
  - Indonesian and Philippine locales and royalty types (price bands, revenue splits);
  - an in-country hosting option.
- **Downstream:** REE metal and magnet links with partners; closure-release workflows.
- **Robot:** stage 3 begins, the 30 m rig with an OEM partner.
- **Markets:** the first ASEAN engagement, either an Indonesian state company (PT Timah, Antam)
  or a donor-funded project in the Philippines or Laos.

## After Pahang

State is the main configuration unit, because every Malaysian state runs its minerals through its
own land office and state company, and the federal government ruled out a single REE regulator in
2025. The order:

1. Perak (MB Inc; RM111 m of REE royalty);
2. Kelantan (PMBK; gold royalty dispute; Lynas MREC MoU);
3. Terengganu;
4. Sabah (new regime);
5. Kedah;
6. Sarawak (its own ordinance; no raw-only extraction);
7. Indonesia, sold to state companies and enforcers, not ministries;
8. the Philippines;
9. Laos.

Each new jurisdiction costs one pack, its golden tests and a legal sign-off, not code.

## Workstreams and people

| Workstream | Owns | Skills |
| --- | --- | --- |
| W1 Evidence | E1–E4, adapters, area packs, source records | Data engineering, GIS |
| W2 Geology | E5, E6, E9–E12 | Geostatistics; PMC geologists as reviewers |
| W3 Process | E16–E22 | Metallurgy and hydrometallurgy; an REE SX adviser (lab or university partner) |
| W4 Value | E7, E13–E15, E23–E25 | Decision analysis, mine planning, economics |
| W5 State ledger | E26–E31 | Royalty and audit, remote sensing |
| W6 Deck | Tiles, signals, scenarios, budgets | Front-end engineers who built the subsurface deck |
| W7 Server | Event store, jobs, tenancy, hosting | Backend, security |
| W8 Robotics | E32–E34, rigs, scouts, drone, safety | Hardware, controls, field |
| W9 Verification | Independent recalculation of every engine; the proof tests | Someone who did not build the engine |

The team has software developers and robotics engineers. The plan needs three outside people:

- a geostatistician (part-time);
- a metallurgist with REE SX experience (adviser, then lab partner);
- PMC's geologists as reviewers at every gate.

## Checks

- **Tests.** Every engine has a reference test (`*.test.ts` or `pytest`) asserting its tolerance
  against the reference datasets. Each fixture is pinned with a hash.
- **Property fuzzing.** Fuzzing covers:
  - mass conservation in every flowsheet;
  - monotonicity, so that a higher grade never lowers metal and a higher royalty never lowers the
    cut-off;
  - same seed, same verdict;
  - lineage completeness.
- **Determinism.** The chain runs in the browser and in Python with identical hashes.
- **Budgets.** Sizes and runtimes are checked against the app's own `tools/budgets.mjs`. The stress and throttle
  tools run against the mine deck.
- **Renders.** Static-render tests cover every tile's empty, partial and full states.
- **Screenshots.** Each phase is screenshotted by hand at 1440×1000 in both decks.
- **No browser end-to-end suite**, by the same decision as the subsurface deck.
- **README.** It gets a *Calculations* list (what was independently recalculated, when, and to
  what tolerance), *Known approximations* and *Limitations*, in the same voice as the subsurface
  deck's.

## Risks

| Risk | L | I | Mitigation |
| --- | --- | --- | --- |
| A reference dataset is not as public as expected (e.g. Selinsing hole tables) | M | M | Confirmed in week 1; MineLib, GSLIB and published studies stand on their own |
| Geologists read results as overclaiming | M | H | Evidence labels on every number; pre-registration; PMC geologists sign at the gates; the month-2 blind test |
| SX results read as design-grade | M | H | Screening-grade wording in the product; export to METSIM/SysCAD; isotherm calibration in phase 2 |
| β and K_ex data missing | H | M | Monograph data first; lab shake-out tests in phase 2; every result shows its β source |
| Royalty rows wrong | M | H | Rows as sourced data; golden tests; PMC legal sign-off before use |
| PMC data arrives late | M | H | Month-2 data access is an explicit go/no-go; the public-data deck keeps running |
| Scope against team size | H | H | The cut line above; engines land in the order of the chain; nothing is half built across many tiles |
| Political and community backlash (REE, Orang Asli, cyanide, enforcement) | M | H | Forest, Orang Asli and cyanide layers shown prominently; equal space for damage and profit; tip-off framing for enforcement |
| Rig fails at depth (corestones, sticky clay, pull-back) | H | M | Stage-0 calibration; refusal logged as data; sonic route through an OEM |
| Rig safety incident | L | H | ISO 17757 and ISO 15817 design; independent safety PLC; DOSH before field |
| Field entry without a permit | L | H | Permit gate on every plan |
| Price swings (gold, NdPr, Dy/Tb by region) | H | M | Long-term decks; regional sets; P(NPV>0) across decks |
| Federal centralisation of REE | L | H | A national tenant is just another pack |
| An incumbent bundles plant or royalty | M | M | Own the state-side join and REE separation design; interoperate with Evo, METSIM and SysCAD |

## What to ask PMC for

1. Tenement polygons, with licence types, holders and OMS expiries.
2. Official forest-reserve, catchment and Orang Asli boundaries.
3. Any drillhole, assay and QA/QC data on one gold block and one REE block, starting with
   Sungai Wang if possible.
4. The current royalty schedule by mineral, and PMC's entitlement terms under the production
   agreements.
5. One operator's monthly returns, and the matching royalty payments.
6. Any metallurgical testwork (gold PRI, GRG, Wi; REE leach tests).
7. Rehabilitation trust fund and cagaran amounts per tenement.
8. A PMC geologist to hold back the answer on one tenement for the month-2 blind test.
9. Hosting preference: a Malaysian cloud region or on-premises.

## Decisions taken in this plan (say if any is wrong)

1. The mine deck is its own independent application, in its own repository, with no build or
   run-time dependency on subsurface-workbench. Proven workbench pieces are ported once, at a
   recorded commit and with their tests, and then belong to the mine deck.
2. Every engine meets the seven-point standard before it merges. Screening-grade and design-grade
   claims are kept apart in the product's wording.
3. The demo runs on real public data at every stage. Tiles still to come say what they will hold
   and show no numbers. No mock-ups with invented figures.
4. Gold and REE land together in phase 0. Iron ore follows in month 3, then bauxite, tin, sand and
   silica in phase 2.
5. Pre-registration of the Selinsing replay and the synthetic twins is frozen in week 1, before
   any data is loaded.
6. The REE separation designer is built in-house and validated against PrOMMiS and published
   batteries. It is not bought or wrapped.
7. Only three new signals (realisation, stream, lot). Blocks, intervals, periods and scenarios use
   the existing Object, Depth, Time and What-if signals.
8. Python workers do the heavy maths behind the existing `/jobs` contract. Instant work stays in
   the browser worker.
9. The robot programme buys, instruments and automates before it builds. The 30 m rig is built with
   an OEM partner.
10. Rules are versioned data in jurisdiction packs with golden tests and a legal sign-off.
