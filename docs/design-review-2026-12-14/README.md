# Design research, 14 December 2026: where the deck stands, and the bar to reach

Status: signed off (15 December 2026). C for map and 3-D pages, A for data pages; 15 mock-ups approved. Built on dev by d24d1c2 (15 Dec 2026). Sentinel-1 radar on the watch card is shown as not built.

## The target

- **Who:** the owner and the staff of a new mining company in Malaysia, on a laptop at a desk
  (1440 x 900, desktop only), and the people they must convince: a board, a regulator, an investor.
- **The decision:** where to test, what is there, and whether the land is being mined or logged
  illegally. Each answer must stand on fact, not feeling.
- **The owner's words:** "beginner level", "high school", "old school", "everything is blurry,
  not clear". They want infographics, 3-D and charts rather than plain text.
- **The three goals, in order:** data governance; discovery and exploration; environment
  (Sentinel-1 radar for illegal mining and logging).

## What was captured

Seven screens at 1440 x 900, in this folder, from the sample district on commit b891e61:
`1-home`, `2-data`, `3-discovery`, `4-exploration`, `5-watch`, `6-proof` (H19), `7-engines`.
Measured on nine pages with a script in the browser: theme, words, visuals, text sizes and
text colours.

| Page | Theme | Words | Charts, maps, pictures | Text sizes in use |
| --- | --- | --- | --- | --- |
| Deck home `/` | light | 1,093 | 0 | 8 |
| Data `/data` | dark | 185 | 1 (3-D) | 9 |
| Discovery `/discovery` | light | 1,360 | 4 | 14 (9 to 25 px) |
| Exploration `/exploration` | light | 1,483 | 5 | 13 |
| Watch `/operations/watch` | dark | 217 | 2 | 10 |
| Proof H19 `/engines/zoned` | dark | 716 | 0 | 5 |
| Engines `/engines` | dark | 1,673 | 0 | 7 |
| Processing `/processing` | dark | 370 | 5 | 11 |
| Decision pack `/pack` | dark | 1,844 | 0 | 8 |

## The grade (baseline; no previous grade)

Scores are 1 to 10 on the design-review anchors (3–4 weak, 5–6 adequate, 7–8 strong).

| Criterion | Now | Evidence | What holds it back |
| --- | --- | --- | --- |
| Usability | 5 | Every step says its answer, its trust and the next action (home, Discovery) | The answer is a paragraph; a reader must read to find it |
| Visual hierarchy | 4 | Discovery and Exploration have one subject, the map and the 3-D model | Home, proofs, Engines and the pack are walls of text with no subject |
| Data-ink and charts | 5 | The ounce-by-cut-off bars and the "better than guessing" curve are honest and labelled | Few charts; most numbers sit inside sentences; legends are boxed lists |
| Map generalisation | 4 | Discovery: the score raster is blotchy at this zoom, on a bright blue sea with a heavy grid | The colour ramp runs plum, red, orange, yellow, green, grey: a rainbow |
| 3-D and HUD | 5 | Exploration: controls at the edges, legend and chart in corner panels | Opaque white panels cover the scene; Data's 3-D uses cartoon trees |
| Craft (type, colour, polish) | 3 | 14 text sizes on Discovery, half-pixel sizes, 15 text colours on Processing | Two themes across the product, system font, pill buttons, no favicon |
| Responsiveness at 1440 | 5 | Map and 3-D pages fill the screen | Home and proofs use a 920 px column and leave a third of the screen empty |
| Engineering trust | 7 | Units, sources, trust badges, synthetic banners, frozen hashes (home, proofs, Exploration) | The trust is in words; nothing shows it at a glance |
| Brief: evidence shown, not told | 2 | 19 proofs, all as text and tables; home has no visual at all | The strongest asset is the least visible |
| Brief: three goals in balance | 3 | Environment is one page, Sentinel-2 only, trust "low", no measured accuracy | No Sentinel-1; no proof for the environment goal |
| Brief: crisp, not blurry | 4 | The 3-D renders at the screen's pixel density (stage.js) | Stretched score raster; soft 10 m imagery with no zoom; light grey body text |

**Overall: 4.3, grade D.** Not graded: motion, keyboard and screen-reader access (no axe run),
completeness against the plan.

## Top fixes, by gain for the effort

1. **One theme and one type scale.** Pick light or dark for the whole product. Use one sans and one
   mono, five or six sizes, tabular figures for every number, and colours from a small token set.
   Craft 3 to 6, and every page looks like one product.
2. **A chart for every claim.** Each answer shows its number, its range and its tested trust as a
   figure, with the text below it. Start with the deck home and the proof pages. The brief's first
   line 2 to 6, hierarchy 4 to 6.
3. **A quiet map.** A muted grey basemap, a perceptual one-hue ramp for the gold score, smooth
   rendering of the raster, and a light grid. Generalisation 4 to 7.
4. **One 3-D style.** The same lighting, ground and materials in Data, Exploration and Processing,
   with translucent chrome that does not cover the subject.
5. **The environment goal.** Sentinel-1 radar with a measured accuracy, shown as a before-and-after
   split view and a confidence ladder. This is new work, not a restyle.

## The bar to reach: what the best products do

From a study of public material on ten products. The study could not see live screens of most of
them; points it could not confirm are left out.

- **Global Forest Watch:** its RADD alerts use **Sentinel-1 radar at 10 m**, which sees through
  cloud. Confidence has three tiers, and the top tier needs two independent systems (radar and
  optical) to agree. Source: Wageningen University, RADD alert page; Global Nature Watch,
  "integrated deforestation alerts".
- **Planet Explorer:** before-and-after as a split slider, with the scene date on each side.
- **Seequent Central (Leapfrog):** a project history as a graph of revisions; each node has who,
  when, why and a stage, and old scenes can be opened. The governance pattern to borrow.
- **Our World in Data:** every chart carries its source, and a "learn more" overlay holds the
  method. The controls sit in the same place on every chart.
- **Linear:** the whole colour system comes from a few variables in a perceptual colour space,
  surfaces are separated by an elevation scale, and labels and icons align on both axes.
  Type: Inter Display for headings, Inter for text.
- **Vercel Geist:** a small fixed type scale with named roles, mono labels for IDs and numbers,
  and tabular figures wherever numbers are shown.
- **Mapbox map design guide:** contrast, hierarchy, density and legibility; a muted base so the
  data carries the colour; halos on labels over data.
- **Bloomberg Terminal and Kepler.gl:** a dark, quiet ground where colour carries meaning only,
  and very high density without decoration.

### Principles to check on every screen

1. Every number is in tabular figures, at one of five or six sizes.
2. One sans for text, one mono for IDs, hashes, coordinates and units. Nothing else.
3. Every claim shows its value, its range and its tested trust together.
4. Colour carries meaning only: one accent, three status colours, and neutrals.
5. Surfaces are set by elevation, with 1 px hairlines. No cards inside cards.
6. Every colour comes from a token file. Light and dark are one switch.
7. A 4 px grid. The main task fits 1440 x 900 without scrolling.
8. Every chart and map layer has a footer with its source, its date and a link to the proof that
   sets its trust.
9. The basemap is muted. Only the data is saturated.
10. Each environment alert names its sensor, its date and its confidence tier, with a split view.
11. Each number can be traced to its revision in two clicks.
12. Motion only shows a change of state, and takes under 200 ms.

### What reads as amateur, and where the deck does it

| Amateur sign | In the deck |
| --- | --- |
| Rainbow colour ramp on a bright default basemap | Discovery's gold score on a bright blue sea |
| Many text sizes and colours | 14 sizes on Discovery; 15 text colours on Processing |
| A bare number with no range | The range is in a sentence, not beside the number |
| Cards inside cards, big padding | The home's step cards; the proof cards |
| Default-looking controls | Pill buttons in Exploration and Discovery |
| No source or date on a figure | Most charts have a caption, but not one fixed footer |
| Alerts with no sensor or confidence | The watch page names its sensor but has no tested accuracy |
| Spinners instead of stable layouts | Data's "Building the scene" covers the 3-D on load |
| Two visual languages | Light pages and dark pages |

## The direction board

The board is a private design canvas: https://claude.ai/artifact/BR5ze7tNFVM81JYBiZB4tC.
The owner comments on it there. Copies of its six screens are in `board/`, at 1440 x 900.

Each direction is shown on the same two screens: the deck home and the H19 proof page.

| Direction | Look | Borrowed from | Cost to build |
| --- | --- | --- | --- |
| A · Instrument | Dark and dense. Inter for text, JetBrains Mono for numbers. Colour only for meaning. | Bloomberg Terminal, Kepler.gl, Linear | Lowest: a restyle of today's pages |
| B · Field report | Light and editorial. Serif headlines. Each chart is a numbered figure with its source. | Our World in Data, the Financial Times | Low: every page is rewritten as answers |
| C · Spatial | The map or the 3-D model fills the screen. Translucent panels sit at the edges. | Global Forest Watch, Planet, Seequent | Highest: every page needs a real map or 3-D scene |

Every number on the board comes from the sample district or from H19's `result.json`. The
pictures are real too: the E5 gold score for Peninsular Malaysia, the Sentinel-2 views of Sungai
Kechau in 2018 and 2026, and the sample district's block model (429 blocks at or above 0.5 g/t).

All three directions show the three goals on the home page: governance (the lab's 60 batches and
its control chart), discovery and exploration (the map and the ounce range), and environment
(the before-and-after view). Sentinel-1 is shown as not built, because it is not.

### The choice

The owner chose a mix (15 December 2026): C where the page needs a map or 3-D, A where it is
only data. Both use one token set: one dark ground, Inter and JetBrains Mono, the same status
colours. So the product keeps one theme.

| Look | Pages |
| --- | --- |
| C · Spatial | Deck home, Discovery, Exploration, Data (the 3-D lab stream), the watch |
| A · Instrument | Engines, every proof page, the decision pack, Data's table tabs |

### The mock-ups

Eight screens, on the same canvas below the three directions. One set of colours on every page. All numbers are real deck output.

| Screen | Look | What it shows |
| --- | --- | --- |
| [Deck home](chosen/home.png) | C | The map full screen; the three goals as panels |
| [Discovery](chosen/discovery.png) | C | Score map with the 8 leads; the gain curve against guessing; what the model learned |
| [Exploration](chosen/exploration.png) | C | Ore blocks in 3-D with the next hole; ounce range, grade–tonnage, classes, intercepts |
| [Data](chosen/data.png) | C | Every assay down the holes, coloured by its lab check; standards, blanks, the change-log chain |
| [Watch](chosen/watch.png) | C | 2018 and 2026 side by side; places to visit; how sure, by tier; Sentinel-1 shown as not built |
| [Engines](chosen/engines.png) | A | All 12 pre-registered tests with their verdicts; 61 of 61 reference checks; trust mix |
| [H19 proof](chosen/proof.png) | A | One test, its chart, its frozen rules |
| [Decision pack](chosen/pack.png) | A | The call against the go bar; value by price; what to buy next; the weakest step; rules; permits |

Left out: the "Vein domain by zone" choice on Exploration, because H19 showed it is worse.

Seven more screens cover the layouts the first eight did not:

| Screen | Look | What it shows |
| --- | --- | --- |
| [Gold plant](chosen/plant.png) | C | The 3-D plant running; where the gold goes (a flow chart that balances); reagents; the what-if against the saved call |
| [Field plan](chosen/field.png) | C | Rig 1's route over the licence; the day plan; anchor torque; the rig that stops short |
| [Rare earths](chosen/ree.png) | A | Where the rare earths go, 1,515 t to 561 t; SX stages; the call (stop); thorium against the line |
| [Operations](chosen/ops.png) | A | Tonnes against surveys; F-factors with ranges; closure money against the security |
| [Lots and royalty](chosen/lots.png) | A | Bar 0917 traced through 8 lots, one without a document; royalty paid against due; whom to audit |
| [H8 proof](chosen/h8.png) | A | Every rate with its 95% interval; the three faults the test caught |
| [Data tables](chosen/tables.png) | A | The 15 tables; the assay grid with its grade histogram; the logged changes |

Every other page reuses one of these 15 layouts: the other 12 proof pages take the H8 and H19 layout, and the sub-pages take their centre's.

Next: sign-off, then the build.
