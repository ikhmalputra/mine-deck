# The demo script: a new company from "where is it?" to the end of discovery

This is the click-script for the demonstration. It follows the stages J0–J9 in
[JOURNEY.md](JOURNEY.md), one row for each thing the company sees. The H rows are "How we know":
the engines on real mines and published references.

Use it as the target for screen work:

- Build only what a row needs.
- Change a screen only to close a gap or to fix a row.
- Add a new engine only in the commit that closes the row that needs it. That commit also adds the
  engine's name to `ENGINES_AT_FREEZE`.

`cargo test` runs the script (`crates/app/src/demo_script.rs`). Each row with a URL must load, show
the words in "Must show", and carry the data the row says:

- **real:** a new company's project, or public data. The page has no sample or demo label.
- **synthetic:** the sample district (E45). Its data is simulated, and H8 scores the deck on it.
  The page shows the sample banner and no demo label.
- **demo:** invented data in the sample. The page says "Demo, invented". This is a gap.
- **missing:** no page does this yet. The URL is —. This is a gap.

The test serves a new company's empty project for real rows, and the sample district for synthetic
and demo rows. When you close a gap, change its row. The test then checks the new page.

| Step | Beat | URL | Must show | Data |
| --- | --- | --- | --- | --- |
| J0.1 | The gold model over all of Malaysia | `/discovery` | `All Malaysia` | real |
| J0.2 | The two areas to test first for gold, and the cell to start in | `/` | `Test one of two areas first` | real |
| J0.3 | The one spot to test first for rare earths | `/?c=ree` | `for rare-earth clay` | real |
| J0.4 | Step 1 picks open ground, outside every mapped forest reserve | `/?c=gold` | `outside every mapped forest reserve` | real |
| J0.5 | A rare-earth score over all of Malaysia | `/engines/ree-score` | `The score over all of Malaysia` | real |
| J0.6 | A Sabah gold lead from a 1991 survey, not from the model | `/` | `Sabah: check Nagos` | real |
| J1.1 | The permit path for the chosen state and commodity | `/` | `The permit path in` | real |
| J2.1 | The sample list for the first spot | `/field-plan.csv?c=gold` | `au_ppb` | real |
| J2.2 | The desk study inside the licence | `/discovery?place=tenement` | `Sample here first` | synthetic |
| J3.1 | The first batch checked: QA/QC and what is loaded | `/` | `Your data` | synthetic |
| J3.2 | Soil anomalies levelled and thresholded | `/discovery?place=tenement` | `Threshold: gold above the median` | synthetic |
| J3.3 | Stream samples traced to their catchments | `/discovery?place=tenement` | `Stream catchments (E39)` | synthetic |
| J3.4 | HVSR gives the depth to fresh rock | `/discovery?place=tenement` | `passive seismic` | synthetic |
| J3.5 | Every import chained in the E1 ledger with the hash of its file and table | `/data?tab=log` | `tables match the log` | synthetic |
| J4.1 | Targets ranked, and where to sample next | `/discovery?place=tenement` | `Ranked targets` | synthetic |
| J4.2 | The stage gate: the next stage's cost and its chance to pay | `/discovery?place=tenement` | `Stage gate (E37)` | synthetic |
| J5.1 | A new company's Exploration says what to load first | `/exploration` | `No drill holes yet` | real |
| J5.2 | The first holes and their intercepts | `/exploration` | `Significant intercepts` | synthetic |
| J5.3 | The drill planner for the next target | `/discovery?place=tenement` | `Drill plan for T` | synthetic |
| J5.4 | The discovery test on the first intercepts | `/exploration` | `That reaches the 10 g·m bar: a discovery` | synthetic |
| J5.5 | A rig hole streams MWD | `/discovery/mwd` | `Why it stopped` | synthetic |
| J6.1 | The deposit with its range | `/exploration` | `How wide the range is` | synthetic |
| J6.2 | Resource classes from the kriging | `/exploration/classes` | `Resource classes` | synthetic |
| J6.3 | The next five holes, and when to stop | `/exploration/classes` | `The next five holes` | synthetic |
| J6.4 | A vein domain and a top-cut | `/exploration?est=vein` | `Vein domain (E42)` | synthetic |
| J6.5 | Density by weathering zone | `/exploration` | `Density by weathering zone` | synthetic |
| J7.1 | A new company's Processing says what to test first | `/processing` | `No test work yet` | real |
| J7.2 | The gold plant on the company's holes | `/processing` | `The gold plant, running` | synthetic |
| J7.3 | A clay block through leach, purification and MREC | `/processing?tab=ree` | `MREC` | synthetic |
| J7.4 | The test-work planner | `/processing?tab=route` | `Test work plan` | synthetic |
| J7.5 | The rare-earth leach method | `/exploration/method` | `JMG allows in-situ leaching only above it` | synthetic |
| J8.1 | What moves the rare-earth NPV | `/processing?tab=ree` | `What moves the NPV` | synthetic |
| J8.2 | The pit shell and the schedule | `/processing` | `Pit shell and schedule` | synthetic |
| J8.3 | Price decks with ranges | `/processing` | `price deck` | synthetic |
| J9.1 | The decision pack | `/pack` | `The board's choice` | synthetic |
| H1 | The Selinsing replay settles batch by batch | `/exploration/replay` | `Selinsing` | real |
| H2 | The real holes at Selinsing | `/exploration?proof=selinsing` | `Buffalo Reef` | real |
| H3 | The route selector on four Pahang mines | `/processing?tab=route` | `Penjom` | real |
| H4 | Selinsing's route, last quarter and reproduced study | `/processing?proof=selinsing` | `Table 22.3` | real |
| H5 | The quarterly ounce check | `/operations?proof=selinsing` | `9,902 oz` | real |
| H6 | The SX designer against published batteries | `/engines/sx` | `CETEM` | real |
| H7 | Claim checks on public figures | `/engines/claims` | `Bukit Ibam` | real |
| H8 | The sample district scores the first target, the gold range and the clay range | `/engines/district` | `Two hundred simulated licences` | real |
| H9 | The rare-earth score against JMG's follow-up sites and state areas | `/engines/ree-score` | `JMG's own areas` | real |
| H10 | E38 tells a gold signal in soil from noise on the 200 sample districts | `/engines/soil-signal` | `Soil anomalies: signal or noise` | real |
| H11 | E39 stream samples on the 200 sample districts: signal, follow-up and false alarms | `/engines/stream-catchments` | `Stream catchments: do streams lead to the gold` | real |
| H12 | E40 scout fence and E41 discovery test on the 200 sample districts | `/engines/scout` | `Scout drilling: do four holes find the gold` | real |
| H13 | The next five holes against five at random on the 200 sample districts | `/engines/infill` | `The next five holes: do they teach the most` | real |
| H14 | The vein domain against kriging on the 200 sample districts | `/engines/vein` | `The vein domain: does it make the ounces more accurate` | real |
| H15 | Infill holes angled across the vein against vertical ones on the 200 sample districts | `/engines/angled-holes` | `Infill holes across the vein` | real |
| H16 | The test-work planner's leaches against none and a fixed rule on the 200 sample districts | `/engines/test-work` | `Lab tests: does the planner pick the right ones` | real |
| H17 | The desk study's area against the hidden gold on the 200 sample districts | `/engines/desk-study` | `The desk study: does the map point at the gold` | real |
| H18 | Density by weathering zone against one density on the 200 sample districts | `/engines/density` | `Density by weathering zone: does the range hold the gold` | real |
| H19 | The vein domain by weathering zone against the plain vein domain on H18's districts | `/engines/zoned` | `The vein domain by weathering zone: does the oxide gold come right` | real |
