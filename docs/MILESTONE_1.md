# Milestone 1 · The Rust foundation and the self-contained engines

**Goal:** a Rust workspace that builds and tests on the local machine, with the platform core every later
engine needs, and the phase 0 engines whose references need no external dataset. It covers the
"Deck and platform" column of week 1 in [PLAN.md](PLAN.md#phase-0--the-pmc-demonstration-7-december-2026--about-8-january-2027),
in Rust instead of TypeScript.

**Done when:** `cargo test` and `mine-deck check` pass on the local machine, and every engine below reproduces
its reference to its stated tolerance.

## What is in it

| Piece | Where | Reference and tolerance | Status |
| --- | --- | --- | --- |
| Provenance (`Known<T>`, five evidence labels) | `crates/platform/src/known.rs` | Each state maps to its label | Done |
| Revision hashes (canonical JSON, FNV-1a-64) | `crates/platform/src/revision.rs` | FNV published vectors; key order does not change the hash | Done |
| Realisation and seeded streams (SplitMix64) | `crates/platform/src/realisation.rs` | SplitMix64 reference output; same seed, same stream | Done |
| E1 custody ledger | `crates/engines/src/ledger.rs` | SHA-256 chain; 200 fuzzed tampers each caught at the tampered entry | Done |
| E2 desurvey and compositing | `crates/engines/src/drillhole.rs` | Vertical and straight holes exact; quarter-circle build exact to 1e-9 m at end and midpoint; metal conserved to 1e-12 | Done |
| E16 comminution | `crates/engines/src/comminution.rs` | Bond worked example 15.4 kWh/t, 3 s.f. | Done |
| E20 oxide to metal, reagent ratios | `crates/engines/src/metal.rs` | 557 Ah/kg Nd; Nd₂O₃ 85.7% Nd; SO₂ : CN⁻ 2.46; oxalate 1.5 mol/mol; 3 s.f. | Done |
| E24 DCF | `crates/engines/src/economics.rs` | Annuity NPV and quadratic IRR to 1e-9; tax with losses carried forward; P90/P50/P10, P(NPV>0), CVaR | Done; published study waits for week 1 |
| E24 royalty | `crates/engines/src/royalty.rs` | Flat, price-band, higher-of and dated rows exact to the sen; Perak RM111 m at 12% → RM925 m | Done |
| Reference runner | `crates/engines/src/reference.rs`, `mine-deck check` | Same list in `cargo test` and on the command line | Done |

## What it leaves for the next milestone

- **E4 Malaysian datums.** Needs the EPSG GN7-2 Hotine Oblique Mercator worked example opened
  and copied with its page reference first. No reference value is written from memory.
- **E18 REE front end.** Needs the split fractions from Minerals 12(5):554 and Sci. Rep. 2025.
- **E24 against a published study.** Needs the study chosen (week 1).
- **E3 QA/QC.** Needs the published worked example chosen.
- **The deck itself.** See the stack below.

## How the plan maps onto Rust

| Plan | Rust |
| --- | --- |
| `packages/platform` | `crates/platform` |
| `packages/engines` (`mc`) | `crates/engines`, one module per engine |
| `*.test.ts` reference tests | unit tests per module, plus `crates/engines/tests/reference.rs` |
| Browser `compute/` worker | the same engine crate compiled to WebAssembly (proposed, milestone 2) |
| `server/` | a Rust server crate (axum, Postgres/PostGIS) (proposed) |
| `workers/` (Python) | stay Python where the plan names a library (GSTools, PHREEQC); Rust otherwise |
| `tools/fuzz/` | property tests in each crate (seeded with `SplitMix64` today) |

## Independence

Everything here was written fresh for mine-deck. No code or history comes from
subsurface-workbench. The plan's port table (Architecture, "An independent application") lists
TypeScript files to copy; in Rust those pieces are rewritten, so the port is of ideas only.
