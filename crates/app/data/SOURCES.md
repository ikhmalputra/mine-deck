# Malaysia data: sources

`malaysia.csv` (one row per 0.025° land cell of Peninsular Malaysia, Sabah and
Sarawak) and `malaysia_sites.csv` (known gold sites) are built by
`tools/peninsula/build.py` from the downloads of `tools/peninsula/fetch.sh`.
Nothing in them is invented.

| Layer | Source | Licence |
| --- | --- | --- |
| Gold sites | USGS, *Compilation of Geospatial Data (GIS) for the Mineral Industries of Select Countries in the Indo-Pacific* (2024), doi:10.5066/P13YRCDU; USGS Mineral Resources Data System (MRDS) | Public domain |
| Bau gold sites, Sarawak (test only) | Besra, *Bau Project Feasibility Study* (2013), positions read from its gridded maps; see `research_notes/Southeast Asia open prospectivity data/sabah_sarawak.md` | Company report; only the positions are used, with the source named |
| Bukit Mantri gold site, Sabah (test only) | JICA report 10986800, 1991 survey, part 2 for the assays (<https://openjicareport.jica.go.jp/pdf/10986800_02.pdf>) and part 3 for the positions (<https://openjicareport.jica.go.jp/pdf/10986800_03.pdf>); see `research_notes/Southeast Asia open prospectivity data/sabah_sarawak.md` | Public report; only positions and assays are used, with the source named. Step 1's Nagos lead uses the same report |
| Elevation, slope, relief | Copernicus DEM GLO-90, © DLR e.V. 2010–2014 and © Airbus Defence and Space GmbH 2014–2018, provided under COPERNICUS by the European Union and ESA | Copernicus DEM licence (free, with attribution) |
| Magnetic anomaly | EMAG2v3 sea-level grid, NOAA NCEI | Public domain |
| Geology, distance to granite | Chorlton, L.B. (2007), *Generalized Geology of the World*, GSC Open File 5529, through the Macrostrat API | CC-BY 4.0 |
| Malaysian ground | Natural Earth 1:10m admin-0 countries | Public domain |
| Bentong–Raub suture (`suture.csv`) | Traced by hand from Figure 1 of Makoundi et al. (2023), *Minerals* 13(2):221; good to about 10 to 15 km | CC BY 4.0 |
| Thai gold points (`tools/thailand/thai_gold.geojson`; counted for the E5 card, not in the model) | Department of Mineral Resources, Thailand, mineral occurrence points (dataset `minocc` on data.dmr.go.th), gold only, read on 2026-12-08; counted by `tools/thailand/count_groups.py` | CC BY |
| State borders and neighbouring land on the map | Natural Earth 1:10m admin-1 states and provinces (`malaysia_states.json`, built by `tools/peninsula/states.py`; thinned, for orientation only, not a legal boundary) | Public domain |

Choices made in the build:

- Sites are gold records on Malaysian ground (the Natural Earth outline).
  Refineries are left out,
  and MRDS's Penjom, placed 140 km from the mine, is replaced by the 2024
  record.
- Labels are cleaned as `DROP`, `RENAME` and `ADD` in `build.py` list, with
  the evidence in `reports/Gold and REE prospectivity models.md`: five Mersing
  land parcels of one licence deal, the Jelebu tin field, the Mengapur copper
  skarn and a Lubuk Mandi point 93 km from the mine are dropped; Selinsing is
  added at its stated location, and Mamut (Sabah) at its MRDS plant record
  (MRDS lists it copper first, and its other record sits 150 km away). Records within 6 km count as one centre, and
  a precisely located record (USGS flag E) wins over a rough one (flag A).
- Cells are Malaysian land where more than half the 90 m pixels are above
  sea level.
- The model trains on the peninsula only. Sabah and Sarawak are scored, and
  their sites are a test: their gold is of other kinds (see
  `reports/Southeast Asia open prospectivity data.md`).
- `ns_grain` is the north–south grain of the ground, from the same DEM (`ns_grain` in `build.py`).
- The magnetic grid has no value over much of the Central Belt, so the model
  leaves magnetics out (the column is kept, empty where EMAG2 is empty).

## Imagery for E30 and E31 (`imagery/`, `../../engines/fixtures/imagery/`)

| What | Source | Licence |
| --- | --- | --- |
| Surface reflectance, 2018–2026, four 6 km windows | Copernicus Sentinel-2 L2A, AWS open-data COGs listed by Earth Search. Contains modified Copernicus Sentinel data 2018–2026 | Copernicus Sentinel licence (free, with attribution) |
| Radar change, 2018 and 2026, the same four windows | Copernicus Sentinel-1A RTC (VH, track 172), Microsoft Planetary Computer collection `sentinel-1-rtc`. Contains modified Copernicus Sentinel data 2018 and 2026. Pass dates in `radar_passes.csv` | CC BY 4.0 |
| NDVI cross-check | NASA MODIS MOD13Q1, ORNL DAAC subset service | Free and open |
| Window centres | USGS 2024 (Raub); OpenStreetMap place and river points (Bukit Goh, Kechau, Sungai Yu) | ODbL for the OpenStreetMap points |

Rebuilt by `tools/imagery/fetch.py`. Read on 2026-12-07. The radar is rebuilt by
`tools/imagery/radar.py`. Read on 2026-12-16.

## selinsing_holes.csv, selinsing_hits.csv, selinsing_planned.csv

Typed from the tables in three Monument Mining news releases, read on 7 December 2026:
3 December 2025, 18 February 2026 and 29 May 2026 (links in `src/holes.rs`).

- `holes`: the 39 completed holes in the 18 February list. Positions are map grid metres (MRSO);
  `mine_east` and `mine_north` are the company's local grid from the same rows.
- `hits`: gold intervals, without the "including" sub-intervals. 16 holes with hits have no
  position in the readable tables (the May lists are pictures).
- `planned`: the 118 planned collars of 3 December. Their depths add up to the 17,477 m the
  company states. Their azimuth is on the local grid.
- Known fault in the source: 12 holes (MBRDD618 to 631) have map positions 5 km away, with east
  and north swapped. The app places them from the local grid and says so.
- MBRRC578: the two positions differ by 134 m. The app keeps the printed map position and says so.

## selinsing_ground.json

Cut from Copernicus DEM GLO-90 (tile N04 E101; licence and credit as in the table above) by
`tools/selinsing/terrain.py`: heights every 50 m, 2.5 km by 3.4 km, in MRSO map metres. Where
holes start at 95 m or higher, it agrees with their surveyed heights within about 6 m (median).
It was measured in 2011 to 2015, so later pits are not in it.

## selinsing_picture.png

Contains modified Copernicus Sentinel data 2026. Cut by `tools/selinsing/picture.py` from the
true-colour file of Sentinel-2C scene S2C_47NRE_20260407 (7 April 2026, open copy on AWS; free to
use with that credit). One pixel for each 10 m of the same ground as `selinsing_ground.json`.
Checked by marking the drill holes on it: those that start below 95 m fall inside the pit.

## open_ground.csv and open_ground_states.csv

`open_ground.csv` contains information from OpenStreetMap, © OpenStreetMap contributors, made
available under the Open Database License (ODbL 1.0, https://opendatacommons.org/licenses/odbl/).
This file is a derived database and is itself available under the ODbL. It was built by
`tools/peninsula/open_ground.py` from the Malaysia extract of download.openstreetmap.fr, dated
13 December 2026. For each model cell, it holds the share inside a mapped forest reserve or protected
area, and the name of the largest one. 295 areas were found, 175 of them forest reserves.

`open_ground_states.csv` compares the mapped forest reserve area of each state with the gazetted
area of DOSM's "Area of Permanent Forest Reserves by State" (2024, CC BY 4.0, Department of
Statistics Malaysia, open.dosm.gov.my). OpenStreetMap maps 97% of Negeri Sembilan's reserve area,
but only 8% of Pahang's and about 0% of Sarawak's. A cell outside every mapped reserve can still be
in a reserve. WDPA was not used: its terms forbid commercial use.
