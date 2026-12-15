# The spatial deck: one canvas for the whole journey

Status: phase 1 built (`/step/{n}`). Phases 2 to 5 are replaced by the 15 Dec 2026 design decision: the pages stay and use the C or A look (`docs/design-review-2026-12-14/README.md`). `/` is the deck home, not a redirect.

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

Ikhmal picked option A on 8 Dec 2026: the ground fills the screen, and the answer is one strip.
Phase 1 put a small tile of ground in a dark void with six panels round it. That read as a dashboard
with a picture in it. Option A replaces it.

| Region | Where | What |
|---|---|---|
| Scene | Whole viewport, edge to edge | All of Malaysia in 3-D. Fine ground near the target, coarse ground elsewhere, in one mesh |
| Opening shot | Scene | The camera starts on all of Malaysia, then flies to the target. Reduced motion cuts straight to the target |
| Title block | Top left | Mine Deck, the place, a "Demo data" label when one applies |
| Lens and legend | Top right, one panel | The lens switch, the ramp for that lens and the grey key |
| Camera buttons | Right edge, under the legend | Zoom in, zoom out, "Fit this step", "All Malaysia" |
| Answer strip | Bottom, full width, above the rail | Step number, the short answer, the confidence word, "Why", and the next step |
| Why drawer | Right, closed at first | The full answer, the confidence reason, the next action, the source, "How we know". Esc closes |
| Tray rail | Bottom, full width | Five steps: done, current, waiting on you, preview |

The target always sits in the open ground above the strip, until you move the camera.
At most two panels cover the ground at once: the answer strip and the Why drawer.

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
