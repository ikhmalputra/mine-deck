# The PMC demo script

This is the click-script for the Phase 0 demonstration. It follows the demo storyline in
[PLAN.md](PLAN.md#demo-storyline-about-45-minutes), one row for each thing PMC sees.

Use it as the target for screen work:

- Build only what a row needs.
- Change a screen only to close a gap or to fix a row.
- Close the gaps before you add a new engine. A test stops a new engine module while any gap stays.

`cargo test` runs the script (`crates/app/src/demo_script.rs`). Each row with a URL must load, show
the words in "Must show", and carry the data the row says:

- **real:** public data only. The page has no demo label.
- **demo:** the page shows invented data. This is a gap.
- **missing:** no page does this yet. The URL is —. This is a gap.

When you close a gap, change its row. The test then checks the new page.

| Step | Beat | URL | Must show | Data |
| --- | --- | --- | --- | --- |
| 1.1 | The gold model over all of Malaysia | `/discovery` | `All Malaysia` | real |
| 1.2 | Masks take out forest reserves, catchments and Krau | — | `forest reserves` | missing |
| 1.3 | The tenement layer shows what is open | — | `tenement layer` | missing |
| 2.1 | The Selinsing replay settles batch by batch | `/exploration/replay` | `Selinsing` | real |
| 2.2 | The real holes at Selinsing | `/exploration` | `Buffalo Reef` | real |
| 2.3 | The route selector: flotation, then Penjom's RIL and Raub's CIL | `/processing?tab=route` | `Penjom` | real |
| 2.4 | Selinsing's route, last quarter and reproduced study | `/processing` | `Table 22.3` | real |
| 2.5 | The DCF moves with each royalty scenario | `/processing?practice=1` | `Royalty` | demo |
| 2.6 | The quarterly ounce check | `/operations` | `9,902 oz` | real |
| 2.7 | A doré pour walked back to the ground | `/operations/lots` | `Pick a lot` | demo |
| 3.1 | A clay block through leach, purification and MREC | `/processing?tab=ree` | `MREC` | demo |
| 3.2 | The SX designer as β and O/A are dragged | `/processing?tab=ree` | `McCabe` | demo |
| 3.3 | The thorium flag on the sludge | `/processing?tab=ree` | `Thorium` | demo |
| 3.4 | The tornado puts the leachable fraction first | `/processing?tab=ree` | `What moves the NPV` | demo |
| 3.5 | The SX designer against published batteries | `/engines/sx` | `CETEM` | real |
| 4.1 | The VOI map: where to sample next | `/discovery?place=tenement` | `Demo tenement` | demo |
| 4.2 | The synthetic-twin result: samples saved | — | `twins` | missing |
| 5.1 | F-factors on the operator's returns | `/operations?practice=1` | `F3` | demo |
| 5.2 | Claim checks on public figures | `/engines/claims` | `Bukit Ibam` | real |
| 5.3 | The watch ranks real Kechau detections | `/operations/watch` | `Sungai Kechau` | real |
| 5.4 | The NDVI series over Kuantan's bauxite land | `/operations/closure` | `Bukit Goh` | demo |
| 6.1 | The scout transect and HVSR thickness | `/discovery?place=tenement` | `passive seismic` | demo |
| 6.2 | A simulated rig hole streams MWD | — | `MWD` | missing |
| 7.1 | The data list and the blind test for PMC | — | `blind test` | missing |
