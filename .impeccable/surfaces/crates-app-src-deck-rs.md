---
version: 1
slug: "crates-app-src-deck-rs"
primary_target: "crates/app/src/deck.rs"
related_targets: []
---

# Spatial deck (the /step/{n} canvas)

Mode: operate. Audience: a new mining company's executive, alone or with a presenter. Job: take one decision per step (where to test, trust the data, what is there, how to mine, process and value) and know the next action. Proof: engine answers from journey::steps, the corridor model on public data, demo tenement labelled as demo. Constraints: Rust + maud, plain JS, one renderer (stage.js), WCAG 2.2 AA chrome.

## Direction contract

THESIS: The ground is the screen; the journey is a row of core trays. Refuses the geoscience viewer's tree-left, properties-right shell and the page-per-centre dashboard.
OWN-WORLD: Core shed under strip lights. Charcoal #2d2c2a ground and sky, tray grey #8a8478 hairlines, dry-core #d8d2c4 text and label cards, oxidised rust #c7623a only for the target, the primary action and the current tray, fresh-core blue #3b6e8f for water and links. Barlow Semi Condensed text, Barlow Condensed bold for step numbers and depths. Square 2-3 px corners, 1 px tray-grey borders, no glass.
STORY: The visitor sees where to test, how sure the model is in words and numbers, and the one next action; then opens any other tray or explores the ground.
FIRST VIEWPORT: Full-bleed 3-D corridor in charcoal; title block top left with a dashed "Demo data" tag; lens switch top right; the tray rail of five steps bottom left; the answer card as a pale label card with a rust head beside the test cell, never over it; legend and "How we know" bottom right; camera buttons bottom right. Primary action sits in the answer card footer.
FORM: Core Shed, position 1 on the re-rolled grounded list (taken as the pick card). seed:e8175f4b53112bcb
SIGNATURE: The current tray fills with core segments in proportion to the answer's confidence (low a third, fair two thirds, good full); waiting trays show a dashed slot; pending things dashed, done things solid.
FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance
