# Open ground (J0, E35): plan

Status: built 13 December 2026, with Ikhmal's OK. The OSM extract came from the
download.openstreetmap.fr mirror (264 MB, in 32 parallel parts): Geofabrik and the mirror both sent
about 10 KB/s on one connection, and Overpass refuses this machine.

## The problem

Step 1 says "test here" and does not check if the ground is open. A spot in a permanent forest
reserve or a protected area cannot be explored without a permit that is rarely given for mining.
Government policy (November 2026) allows no rare-earth mining in permanent forest reserves,
environmentally sensitive areas or protected areas.

## What public data exists

| Layer | Source | Licence | Use |
| --- | --- | --- | --- |
| Protected areas and forest reserves, as polygons | OpenStreetMap | ODbL: commercial use allowed, with attribution; a database made from it must stay ODbL | The mask |
| Gazetted forest reserve area by state | DOSM `forest_reserve_state` | CC BY 4.0 | How much of each state's reserve area OSM maps |
| WDPA | Protected Planet | No commercial use without an IBAT licence | Not used |
| Official forest reserve maps | Forestry Department Peninsular Malaysia | Not published; requests are refused | Not used (private data, later) |
| Mineral tenements | JMG MyGEMS | Not confirmed to show tenements | Not used; listed as not checked |

The OSM layer is not complete. Nobody has measured how much of Malaysia's reserve area it maps. The
build measures it per state against DOSM, and the screen says it.

## Downloads (each needs an OK)

1. `malaysia-singapore-brunei-latest.osm.pbf`, Geofabrik, 255 MB (dated 13 December 2026). The
   Overpass API refuses this machine, so the build filters this file locally.
2. `forest_reserve_state.csv`, storage.data.gov.my (DOSM), 11 KB.
3. Python packages `osmium` and `shapely`, from PyPI, about 10 MB, into a virtual environment in the
   scratch directory.

## The build

1. `tools/peninsula/open_ground.py` reads the PBF. It keeps `boundary=protected_area`,
   `boundary=national_park`, `leisure=nature_reserve` and `boundary=forest` polygons.
2. For each 0.025° cell of the model grid, it writes the masked share and the name of the largest
   reserve to `crates/app/data/open_ground.csv` (ODbL, attributed in SOURCES.md).
3. It writes the mapped share of each state's gazetted reserve area, OSM against DOSM.

## In the app

1. A cell is no-go when half or more of it is in a mapped reserve.
2. Step 1 picks the best open cell, for gold and for rare earths. If the best cell is no-go, the
   answer names the reserve and gives the next best open cell.
3. Step 1 says: "Open ground: X km² of the cell is outside every mapped reserve. OSM maps Y% of
   this state's gazetted reserves, so confirm with the state Forestry Department."
4. Tenements say "not checked: there is no public tenement map".
5. The decision pack moves J0 from "Not done yet" to a section line with the same words.

## Tests

1. A point inside a large mapped reserve (Taman Negara) is no-go.
2. Step 1's gold and rare-earth spots are open cells.
3. Each state's mapped share is between 0 and 100%, and the screen shows it.
4. DEMO.md row J0.4 changes from missing to real.

Cut each rule and see its test fail.

## Not in this slice

- Tenements, catchments, Orang Asli land and state land. No public map with a usable licence.
- Land cover as a proxy for reserves. Forest cover is not legal status.
