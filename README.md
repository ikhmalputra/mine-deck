# mine-deck

One live deck that follows ore from the first auger hole to a refined gold bar or a separated
rare earth oxide lot, then on to the royalty bill, the lot certificate and the closure bond.
Built so that mining decisions are made on evidence: what is in the ground, with what range;
whether it is worth sampling more, and where; how it should be mined and processed; what it is
worth; and whether an operating mine delivers what it promised.

First client: Pahang Mining Corporation. Minerals: gold and rare earths first, then iron ore,
bauxite, tin, and sand and silica. Designed for every Malaysian state and for ASEAN.

mine-deck is an independent application, written in Rust. It shares ideas with
subsurface-workbench, but no code, and has no build or run-time dependency on it.

## Run it

```sh
cargo run -p mine-deck-app --release   # then open http://127.0.0.1:7878
cargo test                             # unit, property and reference tests
cargo run -p mine-deck-cli -- check    # every engine against its published reference
```

The deck home (`/`) shows step 1, the score map and the three goals. Four centres each open on a live view: **Discovery** (the tenement in 3-D, the
evidence layers merging into a prospectivity map and the 200 weight draws behind it; targets and
where to sample next), **Data** (every assay in 3-D replayed batch by batch with the lab's
controls; view, fix, derive, join, QA/QC, import and export, with a tamper-evident change log),
**Exploration** (for your holes, the deposit in 3-D, plan and
section, intercepts, block model, P90/P50/P10 ounces, hole planner) and **Processing** (the gold
plant and the rare-earth SX plant running live; route selection, mass balance, power and
reagents, cash flow and NPV range).
Every live view is drawn by one small WebGL renderer written for the app (`stage.js`: sun and
sky lighting, shadows, haze, forested hills and valleys around every site, a benched pit, an x-ray
pass for the orebody), with the
same HUD: caption, KPI tiles, legend, timeline and a slide-in Adjust drawer.
See [`docs/CENTRES.md`](docs/CENTRES.md). It starts as a new company with no data. A sample
district, simulated with a hidden answer and scored (H8), is one click away. Real mines (Selinsing and others) are proof
under "How we know". The path it follows is [`docs/JOURNEY.md`](docs/JOURNEY.md).

## Status

Milestone 1 (platform core and first engines) is in [`docs/MILESTONE_1.md`](docs/MILESTONE_1.md).

- `crates/platform`: provenance (`Known<T>`), revision hashes, seeded realisations.
- `crates/engines`: E1 custody ledger, E2 desurvey and compositing, E16 comminution, E20 oxide
  to metal, E24 DCF and royalty.
- `crates/engines` also holds E3 QA/QC, E4 Malaysian datums (Cassini–Soldner, Pahang Grid),
  E5 prospectivity and the E7 screening rule, E9 volumetric Monte Carlo, E10 variogram fitting
  and 3-D anisotropic two-pass ordinary block kriging with cross-validation, E17 gold plant
  balance and route selection (back-tested on the four Pahang gold mines, with robustness,
  tipping points and diagnostic-leach caps) and CIL kinetics tank by tank, E18 REE front end from auger data to NPV with a
  tornado, and E19 SX design (Fenske, McCabe–Thiele and a 15-element stage-by-stage cascade
  with organic loading, and a dynamic simulation of the battery that settles on it), E14 pit
  shells by floating cone and E15 schedule (screening; they set the feed and waste on step 5).
- `crates/engines` holds E28 royalty audit, E29 lot genealogy, E30 closure monitoring from
  public Sentinel-2 imagery and E31 watch, each with its limits in
  [`docs/CENTRES.md`](docs/CENTRES.md).
- `crates/engines` holds E46 intake check: before an import changes a table, it refuses a file the
  deck cannot use and names each row fault ([`docs/E46 intake check plan.md`](docs/E46%20intake%20check%20plan.md)).
- `cargo run -p mine-deck-cli -- check` runs the reference checks.
- `crates/cli`: the `mine-deck` command.
- `crates/app`: the deck's pages, served in the browser by one Rust program. It also holds the
  E43 test-work planner (screening): which lab test pays, on how many samples, on the route tab
  and step 4.

- [`docs/DEMO.md`](docs/DEMO.md): the PMC demo, step by step, with the screen and test behind each step. `cargo test`
  runs it, and no new engine lands while a gap is open.
- [`docs/PLAN.md`](docs/PLAN.md): the end-to-end plan. It covers the engine standard, the
  reference datasets each engine must reproduce, engines E1–E34 (E35 to E46 are in `docs/JOURNEY.md` and the plan files), the deck, the architecture,
  the robot fleet, and the phases from the PMC demonstration to a 24-month roadmap.
- [`reports/`](reports): five research reports behind the plan.
- [`research_notes/`](research_notes): the source notes for each report.

The reports and notes were written in subsurface-workbench between 6 and 7 December 2026. They
moved here with their commit history. Links in them to subsurface-workbench files point at that
repository on GitHub.
