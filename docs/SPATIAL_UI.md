# The spatial deck: one canvas for the whole journey

Status: plan, 8 Dec 2026. Waiting for Ikhmal's OK before any code changes.

Research behind it: [reports/Spatial UI for the mine deck.md](../reports/Spatial%20UI%20for%20the%20mine%20deck.md)
(notes in `research_notes/Spatial UI for the mine deck/`). Product facts: [PRODUCT.md](../PRODUCT.md).

## What changes

The six pages (Deck, Discovery, Data, Exploration, Processing, Engines) go. One full-screen
scene carries the five-step journey. The ground stays on screen; the story moves over it.

The screen opens as a guided story (the "martini glass": a guided stem, then free exploration).
A presenter can play it in a meeting, or the client can play it alone. After step 5, or at any
time, the user explores the same scene freely.

## Visual direction: Core Shed (chosen 8 Dec 2026)

Picked from two rolled hands on the impeccable decision page. Sketch:
`.impeccable/mocks/decision/r1/model-pick.html` (local working file, not committed).

- **World:** the core shed. Trays of drill core under strip lights, depths in marker pen.
- **Palette:** shed charcoal `#2d2c2a`, tray grey `#8a8478`, dry core `#d8d2c4`,
  oxidised rust `#c7623a` (the accent: target, primary action, current step), fresh-core blue `#3b6e8f`.
- **Type:** Barlow Semi Condensed for text, Barlow Condensed bold for step numbers and depths.
  Self-host the fonts (the server already serves assets). Do not fetch from Google.
- **Signature move:** the journey rail is a row of five core trays. The current tray fills with
  core-coloured segments as its answer firms up. Future trays sit empty; a waiting tray shows a
  dashed slot. The answer card reads like the tray's label card.
- **Raises kept from the other hands:** planned or pending things are dashed, done things solid;
  inferred values in grey beside measured ones; a table row and its place on the ground link both
  ways; destructive data actions sit apart.

## Screen layout

The sketch decides the composition. The research decides the behaviour. Where they differ, the
sketch wins on position and the research wins on behaviour.

| Region | Where | What |
|---|---|---|
| Scene | Whole viewport | The ground in 3-D, one lens at a time |
| Title block | Top left | Mine Deck, project name, a persistent "Demo data" label |
| Lens switch | Top right | One lens at a time; the step picks the default |
| Answer card | Floats beside the step's target, never over it | Decision, confidence (words and numbers), next action, "How we know" |
| Tray rail | Bottom left | Five steps: done, current, ready, waiting on you (names the missing input), preview |
| Legend | Bottom right, above the drawer tab | Legend for the active lens, with the uncertainty key |
| Inspector | Right | Closed until you select something; Esc closes |
| Evidence drawer | Bottom, slides up | How we know (engine proof, Selinsing as proof), Data tables and edits, QA/QC, Change log |
| Camera buttons | Bottom right | Orbit, zoom, "Fit this step", north, scale (WCAG 2.5.7) |

At most three panels are open at once: answer card, inspector and drawer.

## The five steps

| Step | Lens | Scene | Answer card ends with |
|---|---|---|---|
| 1 Where to test | Chance of ore | Corridor prospectivity from 200 draws, washed out where unsure; draw replay on request | "Plan the sampling" |
| 2 Your data | Data check | Collars and samples by QA/QC result; failed batches lit | "Re-assay these batches" or "Load your samples" |
| 3 What is in the ground | Ounces and confidence | Holes, block model, one slice plane, cut-off slider; ounces as a 50-dot dotplot | "Drill here to narrow the range" (E7 value of information) |
| 4 How to mine it | Pit and period | Pit shell, periods coloured, schedule strip | "Go to processing" or "tighten the pit" |
| 5 Process and value | Value | Route, recovery, plant; NPV dotplot, "n in 10 chance NPV is above zero" | Go, no-go, or "gather this data first" |

Steps 3 to 5 open in a labelled preview on demo data while step 2 waits for the client.
Every step has a camera, lens and selection, applied the same way from either direction.

## Build on what exists

- **Keep the engines and the project store unchanged.** `crates/engines`, `store.rs`, `project.rs`.
- **Keep `stage.js` as the one renderer** (research recommendation). Add ID-buffer picking,
  render on demand, a DPR cap of 2 and context-loss handling if they are missing.
- **Reuse `journey.rs`.** `journey::steps()` already gives each step its answer, confidence,
  next action and source. It becomes the answer card's data.
- **Reuse the scene JSON endpoints** (`/discovery/scene.json`, `/data/scene.json`,
  `/exploration/scene.json`, `/processing/gold.json`, `/processing/sx.json`). Each becomes a lens.
- **Reuse the data operations** (`/data/op`, `/data/import`, `/data/export`). They move into the drawer.
- One page shell, one URL per step: `/step/{n}`, with camera, lens and selection in the query.
  Push history on step change; replace on camera drift.

## Phases (each lands as its own commit on a branch, checks green)

1. **Shell and step 1.** New `/step/{n}` route with the canvas, title block, tray rail, answer
   card, lens switch and legend. Step 1 on the corridor scene. `window.__scene` exposes camera,
   step, lens and selection for tests.
2. **Steps 2 to 5** as lenses on the same scene, from the existing JSON endpoints.
3. **Evidence drawer:** How we know, data tables with edits, QA/QC, change log, engine checks.
4. **Delete the old pages:** `home.rs`, the page markup in `discovery.rs`, `data.rs`,
   `exploration.rs`, `processing.rs`, `ree_page.rs`, `route_page.rs`, `replay_page.rs`,
   `claims_page.rs`, the old CSS in `layout.rs`, and their routes. Keep every function the
   engines or `journey.rs` still call. `/` redirects to `/step/1`.
5. **Access and proof:** keyboard path, reduced motion, the parallel table, the live region.
   Browser tests that press keys and check `window.__scene`. Then the impeccable finish review
   and DESIGN.md.

## Checks

- `cargo test` and `cargo run -p mine-deck-cli -- check` stay green after every phase.
- Existing app tests on the journey (10 in `journey.rs`) and routes (12 in `main.rs`) are
  updated, not deleted. A route test proves each old URL redirects to its step.
- Every phase is opened and looked at in the browser at 1440 x 900. There is no mobile layout (decided 8 Dec 2026).

## Open questions

- The P90 and P10 direction differs between industries. Confirm which convention PMC uses.
- The research found no direct test of 3-D uncertainty displays or decision-first cards with
  executives. Plan a short test of the five answer cards with two or three non-experts.
