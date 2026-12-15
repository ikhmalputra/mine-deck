# Step 1: name the ground that holds up, not one cell (plan)

Status: built on 16 December 2026. Ikhmal chose the Pahang area (north-west of Kuala Lipis) as the lead.

## What the build found

- **The areas hold with the suture moved 15 km.** The same two areas lead in at least 11 of the 12
  settings at 10 km and at 15 km. The Pahang area keeps 60 of 63 cells. The Negeri Sembilan area
  keeps 20 of 44.
- **The sizes are about 480 km² and 330 km².** The Pahang area runs into Kelantan. The Negeri
  Sembilan area runs into Melaka.
- **The Pahang area is about 55 km from Kuala Lipis town.** Four listed gold sites are 14 to 34 km
  from the area. Its road access is not checked.
- **The reserve check is open for Pahang.** No mapped reserve touches the area, but OpenStreetMap
  maps only 8% of Pahang's forest reserves. Confirm with the state Forestry Department.
- **The largest area leads.** That rule gives Ikhmal's choice. A test fails if new data changes it.
- **Not built:** the area outlines on the 3-D deck (`deck.rs`) and in Discovery. Discovery has a
  second pin, "Or here".

The plan below is as approved.

## Why

Step 1 now says "Test the ground at 2.487°N 102.312°E", one 2.8 km cell, "in the best 1%". The
evidence behind E5 is weak: 8 of 20 hidden sites in its best 20%, a chance of about 12% with the sites moved to random ground,
and 6 to 10 when the suture line moves by its error. One cell claims more than that.

## What was measured (8 December 2026, release build, debug code not kept)

- **The cell holds up when the known sites are resampled.** It is in the top 1% in 92% of the 40
  bootstrap refits that E5 already runs.
- **It does not hold up when the suture moves.** Moved 10 km west or east, its rank falls to the
  top 1.2% or 1.9%. The best cell then jumps about 250 km, to 4.56°N 101.61°E or 4.29°N 101.79°E.
- **Two areas hold up under every check.** Take the cells that are in the top 5% with the suture
  where it is and moved both ways, in the top 5% in at least half the refits, and at least 10 km
  from a known site. Then join touching cells into areas:

| Area | Centre | Cells | About |
| --- | --- | --- | --- |
| North of Kuala Lipis, Pahang | 4.60°N 101.78°E | 63 | 490 km² |
| Negeri Sembilan (holds today's cell) | 2.48°N 102.32°E | 44 | 340 km² |
| Next: south of it | 2.26°N 102.28°E | 21 | 160 km² |
| Next: Kelantan | 5.23°N 101.66°E | 10 | 80 km² |

- **The two lead areas survive a change of the cut-offs.** With the top 3%, 5% or 7%, and 40%, 50%,
  60% or 80% of the refits (12 settings), the same two areas lead in 11. Their order swaps with the
  setting, and their sizes change. So the model cannot say which of the two is better.

The suture was moved 10 km. `SOURCES.md` gives the trace as good to 10 to 15 km, so the build
first checks the two areas at 15 km too.

The cut-offs were chosen after this look. The 12-setting check is the guard against that, and it
becomes a test (below).

## The change

1. **Engine (`learn::bootstrap`).** Also return, for each cell, how many refits put it in a given
   top share. One new count array. An engine test checks it on a planted problem.
2. **Model (`peninsula::load`).** Keep the ranks of the two suture-moved fits (two extra fits;
   the held-out runs with the moved suture stay as they are). Build `areas`: the joined cells as
   above, each with its size in km², its best cell, and its nearest site. Peninsula only.
3. **Step 1 (`journey::where_to_test`).** The answer names the two lead areas, their size and
   where they are. These checks show that the model keeps choosing this ground. They do not show
   that gold is there: a model that learned the wrong thing is just as steady. So the text says
   "the model keeps choosing this ground" and never "gold is likely here". It says plainly that the model cannot choose between them, and that access and
   open ground (J1) should decide. Trust stays "low", with the same reason.
4. **Start cell.** The field plan (`field.rs`) and the step 2 import stay on one cell: the best
   cell of the lead area. So the sample grid, the GPX file and the import frame do not change.
5. **Map.** The deck and the Discovery map outline the areas. `deck.rs` belongs to the spatial
   deck session, so that part goes to it with the area data, or waits until its phase lands.
6. **No area.** If no cell passes every check, step 1 falls back to today's single cell and says
   that no ground holds up.

## Tests

- The two lead areas are the same under the 12 cut-off settings, in 11 of them at least (this guards
  the after-the-look choice).
- Step 1's answer names both areas and their size, and does not say gold is likely there.
- The start cell lies inside the lead area, and the field plan still covers it.
- The fall-back path gives today's single cell.
- Cut tests on each rule: the suture check, the refit share, the 10 km rule, and the joining.

## Decision for Ikhmal

Which area leads by default? Both hold up equally.

- **Negeri Sembilan** holds today's cell, so the field plan and the screens stay where they are.
  It is 92 km from the nearest listed site.
- **North of Kuala Lipis** is the larger area and sits in the known Central Belt, near roads and
  past mining. The field plan and the screens would move there.

## Size

M. Files: `crates/engines/src/learn.rs`, `crates/app/src/peninsula.rs`, `crates/app/src/journey.rs`,
step 1 text tests in `journey.rs` and `place.rs`, and `docs/JOURNEY.md` J0. The map outline is a
small follow-up in `deck.rs` and `discovery.rs`.
