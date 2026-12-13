# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

- A new mining company that enters mining with no data of its own. Its executive wants to know where the gold or rare earth is, how sure we are, and whether it is worth it.
- The mine-deck team and Pahang Mining Corporation (PMC), who present the deck to that client in a meeting.
- The same screen serves both: it opens as a guided story anyone can play, then the user drops into free exploration on the same scene.

## Product Purpose

mine-deck takes a new company from "where should we test?" to the end of discovery, on evidence. The journey has five steps:

1. Where to test: public data says which ground to sample first.
2. Your data: the client samples it and loads the results; the deck checks them.
3. What is in the ground and how sure: drillholes, block model, ounces as P90/P50/P10.
4. How to mine it: pit and schedule.
5. How to process it and what it is worth: route, recovery, costs and an NPV range.

Each step gives an answer, how far to trust it, and the next action. Success: the client makes a sampling, drilling or investment decision from the screen and can say why.

## Positioning

Every engine reproduces a published reference to a stated tolerance, runs on real public data, and says what it does not do. Weak results are shown as weak. Screening grade and design grade are different claims, and the deck says which one it makes.

## Operating Context

- Used in client meetings on a laptop or a projected screen, and by the client alone afterwards on a desktop or laptop.
- Desktop only. There is no mobile or phone layout, and none is planned (decided 8 Dec 2026).
- One Rust program (axum + maud) serves the whole app at http://127.0.0.1:7878.
- Malaysia and Southeast Asia, including Sabah and Sarawak. Gold and rare earths first; iron ore, bauxite, tin, sand and silica later.
- Operating mines (for example Selinsing) are proof that the engines work. They sit under "How we know", never as the default view.

## Capabilities and Constraints

- Engines E1 to E34 in `crates/engines`; reference checks via `cargo run -p mine-deck-cli -- check`.
- Shared project tables and one set of Monte Carlo realisations: a change in one step moves the others.
- Data operations (view, fix, derive, join, QA/QC, import, export) with a tamper-evident change log must stay reachable.
- No npm build step today: plain JS files served by the Rust server.
- Decided 8 Dec 2026: the old pages (Deck, Discovery, Data, Exploration, Processing, Engines) are replaced by one full-screen spatial canvas that carries the whole journey. Engine proof and data tables move into drawers on that canvas.
- Open: keep the hand-written WebGL renderer (`stage.js`) or move to another base. The spatial UI research decides it.

## Brand Commitments

- Name: Mine Deck.
- Every invented number is labelled as demo data on every screen until real data is loaded.
- Plain English. Lead with the decision and its confidence; put tables and engine detail behind the answer.

## Evidence on Hand

- Peninsular Malaysia prospectivity learned from 20 public gold sites on the peninsula (USGS, MRDS), Copernicus 90 m terrain and world geology (`crates/app/data/SOURCES.md`).
- An invented demo tenement (Lipis corridor) with collars, surveys, assays, QA/QC and a block model.
- Selinsing 2019 feasibility replay (Proof D) and the reports in `reports/`.
- No real client data, testimonials or customers exist yet. Do not invent them.

## Product Principles

1. The journey is the product: each view answers the client's current step.
2. Answer first, confidence second, next action third, evidence on demand.
3. Show uncertainty honestly; never show a single number where a range exists.
4. One place, one scene: the ground stays on screen while the story moves over it.
5. Every claim traces to an engine and its published reference.

## Accessibility & Inclusion

WCAG 2.2 AA for all HTML chrome. Every 3-D view has a keyboard path and a text or table equivalent. Camera flights respect reduced motion.
